//! Explorer windows that other programs open, taken over: the window is read (its folder and the selected item), closed, and the
//! same place is opened in CosmicFiles. An option, off by default.
//!
//! WHY (issue 37: download managers such as IDM and Mister Download Manager opened File Explorer for "Open containing folder"
//! although CosmicFiles is the default file manager). Such a program starts `explorer.exe /select,"<file>"` by name, so nothing
//! that decides the default is asked; the only thing CosmicFiles can do is notice the window that appears.
//!
//! HOW. A WinEvent hook (out of context, no code in Explorer) reports every window shown; a top-level `CabinetWClass` window not
//! seen before is looked at a moment later (its view has to be there), through the shell's list of its windows. A window whose
//! folder is no file-system folder (This PC, Control Panel) is left alone, and so is every window shown while CosmicFiles itself
//! is opening Explorer ([`quiet_for`]).

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, EVENT_OBJECT_SHOW, GA_ROOT, GetAncestor, GetMessageW, IsWindow, KillTimer, MSG, OBJID_WINDOW, PostMessageW, SW_HIDE, SW_SHOW, SetTimer,
    ShowWindow, TranslateMessage, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_CLOSE, WM_TIMER,
};

/// Where an Explorer window was: its folder, and the item selected in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caught {
    pub folder: PathBuf,
    pub selected: Option<PathBuf>,
}

static ON: AtomicBool = AtomicBool::new(false);
static STARTED: AtomicBool = AtomicBool::new(false);
/// Until when (milliseconds since 1970) a new Explorer window is left alone: CosmicFiles is opening one itself.
static QUIET_UNTIL: AtomicU64 = AtomicU64::new(0);
static HANDLER: Mutex<Option<Box<dyn Fn(Caught) + Send>>> = Mutex::new(None);

/// How long after it appears a window is read (Explorer fills its view after showing the frame).
const SETTLE: Duration = Duration::from_millis(600);
/// How long a window that is not ready yet is tried again.
const GIVE_UP: Duration = Duration::from_secs(4);

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn quiet_file() -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    crate::single_instance::names_for(&crate::single_instance::instance_name()).0.hash(&mut h);
    std::env::temp_dir().join(format!("cosmicfiles-explorer-quiet-{:016x}.txt", h.finish()))
}

fn read_quiet_in(path: &std::path::Path) -> u64 {
    std::fs::read_to_string(path).ok().and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(0)
}

fn note_quiet_in(path: &std::path::Path, deadline: u64) {
    let next = read_quiet_in(path).max(deadline);
    let _ = std::fs::write(path, next.to_string());
}

fn is_quiet(now: u64) -> bool {
    if now < QUIET_UNTIL.load(Ordering::Relaxed) {
        return true;
    }
    let shared = read_quiet_in(&quiet_file());
    if now < shared {
        QUIET_UNTIL.fetch_max(shared, Ordering::Relaxed);
        return true;
    }
    false
}

/// Leaves the Explorer windows that appear in the next `d` alone: CosmicFiles is opening Explorer itself (a place it hands back,
/// "Open in File Explorer").
pub fn quiet_for(d: Duration) {
    let deadline = now_ms().saturating_add(d.as_millis() as u64);
    QUIET_UNTIL.fetch_max(deadline, Ordering::Relaxed);
    note_quiet_in(&quiet_file(), deadline);
}

fn is_non_explorer_aumid(id: Option<&str>) -> bool {
    id.map(str::trim).filter(|s| !s.is_empty()).is_some_and(|s| !s.eq_ignore_ascii_case("Microsoft.Windows.Explorer"))
}

fn window_app_id(h: HWND) -> Option<String> {
    use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
    use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
    use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
    unsafe {
        let store = SHGetPropertyStoreForWindow::<IPropertyStore>(h).ok()?;
        let v = store.GetValue(&PKEY_AppUserModel_ID).ok()?;
        let p = PropVariantToStringAlloc(&v).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.filter(|s| !s.is_empty())
    }
}

fn is_non_explorer_app(h: HWND) -> bool {
    is_non_explorer_aumid(window_app_id(h).as_deref())
}

/// Switches the taking over on or off. The first switch on starts the watching thread; `found` is called (on that thread) for
/// every window taken over, after it was closed.
pub fn set(on: bool, found: impl Fn(Caught) + Send + 'static) {
    ON.store(on, Ordering::Relaxed);
    if !on {
        return;
    }
    if let Ok(mut h) = HANDLER.lock() {
        *h = Some(Box::new(found));
    }
    if STARTED.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::Builder::new().name("explorer-catch".into()).spawn(run).ok();
}

thread_local! {
    /// Windows seen (shown at least once), and those waiting to be read: (window, first seen).
    static SEEN: std::cell::RefCell<HashSet<isize>> = std::cell::RefCell::new(HashSet::new());
    static WAITING: std::cell::RefCell<Vec<(isize, Instant)>> = const { std::cell::RefCell::new(Vec::new()) };
}

unsafe extern "system" fn on_show(_: HWINEVENTHOOK, _: u32, hwnd: HWND, id_object: i32, id_child: i32, _: u32, _: u32) {
    if id_object != OBJID_WINDOW.0 || id_child != 0 || hwnd.is_invalid() || !ON.load(Ordering::Relaxed) {
        return;
    }
    // top-level Explorer frames only
    if unsafe { GetAncestor(hwnd, GA_ROOT) } != hwnd || crate::look::target::class_of(hwnd) != "CabinetWClass" {
        return;
    }
    let key = hwnd.0 as isize;
    if !SEEN.with(|s| s.borrow_mut().insert(key)) {
        return;
    }
    if is_quiet(now_ms()) {
        return;
    }
    if is_non_explorer_app(hwnd) {
        return;
    }
    if matches!(crate::look::target::explorer_place_now(key), crate::look::target::ExplorerPlace::Elsewhere) {
        return;
    }
    // Hidden at once, while it is read (issue 781: it was seen for about 750 ms before it closed; hidden here, about 18 ms). The
    // shell's list of windows still reads a hidden window. One that turns out not to be ours is shown again (`look_at_waiting`).
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
    WAITING.with(|w| w.borrow_mut().push((key, Instant::now())));
}

/// Shows again a window that was hidden while it was read and is not taken over.
fn give_back(key: isize) {
    unsafe {
        let _ = ShowWindow(HWND(key as *mut _), SW_SHOW);
    }
}

fn run() {
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let hook = unsafe {
        SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_SHOW, None, Some(on_show), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS)
    };
    if hook.is_invalid() {
        log::warn!("explorer catch: the window hook could not be set");
        return;
    }
    // a look at the waiting windows twenty times a second so non-folder windows come back immediately
    let timer = unsafe { SetTimer(None, 0, 50, None) };
    let mut msg = MSG::default();
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
        if msg.message == WM_TIMER {
            look_at_waiting();
            continue;
        }
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    let _ = unsafe { KillTimer(None, timer) };
}

fn look_at_waiting() {
    if WAITING.with(|w| w.borrow().is_empty()) {
        return;
    }
    let due: Vec<(isize, Instant)> = WAITING.with(|w| w.borrow().clone());
    for (key, first) in due {
        if !ON.load(Ordering::Relaxed) {
            // switched off meanwhile: every window still waiting is shown again
            for (k, _) in WAITING.with(|w| std::mem::take(&mut *w.borrow_mut())) {
                give_back(k);
            }
            return;
        }
        let hwnd = HWND(key as *mut _);
        use crate::look::target::ExplorerPlace;
        let done = if !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
            true
        } else if is_non_explorer_app(hwnd) {
            give_back(key);
            true
        } else {
            match crate::look::target::explorer_place_now(key) {
                ExplorerPlace::Folder(c) => {
                    if c.selected.is_some() || first.elapsed() >= SETTLE {
                        let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
                        log::info!("explorer catch: took over {:?}", c.folder);
                        if let Ok(h) = HANDLER.lock()
                            && let Some(f) = h.as_ref()
                        {
                            f(c);
                        }
                        true
                    } else {
                        false
                    }
                }
                // no file-system folder (This PC, Control Panel): left alone, and seen again at once
                ExplorerPlace::Elsewhere => {
                    give_back(key);
                    true
                }
                // not ready yet: tried again for a while, then left alone (and shown)
                ExplorerPlace::NotReady => {
                    let over = first.elapsed() >= GIVE_UP;
                    if over {
                        give_back(key);
                    }
                    over
                }
            }
        };
        if done {
            WAITING.with(|w| w.borrow_mut().retain(|(k, _)| *k != key));
        }
    }
}

/// The command line that shows a caught place in CosmicFiles: the selected item in its folder, or the folder.
pub fn args_for(c: &Caught) -> Vec<std::ffi::OsString> {
    match &c.selected {
        Some(item) if item.parent() == Some(c.folder.as_path()) => {
            let mut a = std::ffi::OsString::from("/select,");
            a.push(item.as_os_str());
            vec![a]
        }
        _ => vec![c.folder.clone().into_os_string()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_selected_item_of_the_folder_is_selected_and_anything_else_opens_the_folder() {
        let c = |f: &str, s: Option<&str>| Caught { folder: PathBuf::from(f), selected: s.map(PathBuf::from) };
        assert_eq!(args_for(&c(r"C:\Downloads", Some(r"C:\Downloads\a.zip"))), vec![std::ffi::OsString::from(r"/select,C:\Downloads\a.zip")]);
        assert_eq!(args_for(&c(r"C:\Downloads", None)), vec![std::ffi::OsString::from(r"C:\Downloads")]);
        // (a selection outside the folder, as a search's would be: the folder)
        assert_eq!(args_for(&c(r"C:\Downloads", Some(r"D:\x\a.zip"))), vec![std::ffi::OsString::from(r"C:\Downloads")]);
    }

    #[test]
    fn non_explorer_aumid_identifies_control_panel_only() {
        assert!(!is_non_explorer_aumid(None));
        assert!(!is_non_explorer_aumid(Some("")));
        assert!(!is_non_explorer_aumid(Some("   ")));
        assert!(!is_non_explorer_aumid(Some("Microsoft.Windows.Explorer")));
        assert!(!is_non_explorer_aumid(Some("microsoft.windows.explorer")));
        assert!(is_non_explorer_aumid(Some("Microsoft.Windows.ControlPanel")));
        assert!(is_non_explorer_aumid(Some("Microsoft.Windows.SomeOtherApplet")));
    }

    #[test]
    fn quiet_file_persists_and_never_shortens_deadline() {
        let p = std::env::temp_dir().join(format!("rf-quiet-test-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&p);
        assert_eq!(read_quiet_in(&p), 0);
        note_quiet_in(&p, 5_000);
        assert_eq!(read_quiet_in(&p), 5_000);
        note_quiet_in(&p, 3_000);
        assert_eq!(read_quiet_in(&p), 5_000);
        note_quiet_in(&p, 9_000);
        assert_eq!(read_quiet_in(&p), 9_000);
        let _ = std::fs::remove_file(&p);
    }
}
