//! Sharp, square-cornered UI icons overriding `gpui_kit::assets::AllAssets`.
//! Keeps GPUI layout intact while replacing rounded Lucide icons with sharp geometric line icons
//! matching the hero design, and sharpens remaining fallback Lucide SVGs.

use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString};

/// Asset source that serves hand-crafted sharp SVGs for primary UI icons and sharpens
/// stroke caps/joins and `<rect>` corner radii on all remaining Lucide icons.
#[derive(Clone, Copy, Debug, Default)]
pub struct SharpAssets;

impl AssetSource for SharpAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path.is_empty() {
            return Ok(None);
        }
        if let Some(svg) = sharp_override(path) {
            return Ok(Some(Cow::Borrowed(svg)));
        }
        match gpui_kit::assets::AllAssets.load(path)? {
            Some(bytes) => Ok(Some(sharpen_lucide_svg(bytes))),
            None => Ok(None),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        gpui_kit::assets::AllAssets.list(path)
    }
}

macro_rules! sharp_svg {
    ($body:expr) => {
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="square" stroke-linejoin="miter">"#,
            $body,
            "</svg>"
        )
        .as_bytes()
    };
}

/// Hand-crafted sharp-cornered SVG icons matched to the CosmicFiles sharp geometric style.
const SHARP_OVERRIDES: &[(&str, &[u8])] = &[
    // --- Toolbar & window / navigation ---
    ("icons/panel-left.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><line x1="9" y1="4" x2="9" y2="20"/>"#)),
    ("icons/panel-left-close.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><line x1="9" y1="4" x2="9" y2="20"/><polyline points="16,9 13,12 16,15"/>"#)),
    ("icons/panel-left-open.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><line x1="9" y1="4" x2="9" y2="20"/><polyline points="13,9 16,12 13,15"/>"#)),
    ("icons/panel-right.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><line x1="15" y1="4" x2="15" y2="20"/>"#)),
    ("icons/panel-right-close.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><line x1="15" y1="4" x2="15" y2="20"/><polyline points="8,9 11,12 8,15"/>"#)),
    ("icons/panel-top.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><line x1="3" y1="9" x2="21" y2="9"/>"#)),
    ("icons/panel-bottom.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><line x1="3" y1="15" x2="21" y2="15"/>"#)),
    ("icons/layout-panel-left.svg", sharp_svg!(r#"<rect x="3" y="4" width="7" height="16"/><rect x="13" y="4" width="8" height="7"/><rect x="13" y="13" width="8" height="7"/>"#)),
    ("icons/layout-grid.svg", sharp_svg!(r#"<rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/><rect x="14" y="14" width="7" height="7"/>"#)),
    ("icons/layout-list.svg", sharp_svg!(r#"<rect x="3" y="4" width="5" height="5"/><rect x="3" y="15" width="5" height="5"/><line x1="11" y1="6.5" x2="21" y2="6.5"/><line x1="11" y1="17.5" x2="21" y2="17.5"/>"#)),
    ("icons/columns-2.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><line x1="12" y1="4" x2="12" y2="20"/>"#)),
    ("icons/columns-3.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><line x1="9" y1="4" x2="9" y2="20"/><line x1="15" y1="4" x2="15" y2="20"/>"#)),
    ("icons/rows-2.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><line x1="3" y1="12" x2="21" y2="12"/>"#)),
    ("icons/rows-3.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><line x1="3" y1="9.5" x2="21" y2="9.5"/><line x1="3" y1="14.5" x2="21" y2="14.5"/>"#)),
    ("icons/app-window.svg", sharp_svg!(r#"<rect x="2" y="4" width="20" height="16"/><line x1="2" y1="9" x2="22" y2="9"/><rect x="5" y="6" width="1.5" height="1.5" fill="currentColor" stroke="none"/><rect x="8.5" y="6" width="1.5" height="1.5" fill="currentColor" stroke="none"/>"#)),
    ("icons/window-minimize.svg", sharp_svg!(r#"<line x1="5" y1="12" x2="19" y2="12"/>"#)),
    ("icons/window-maximize.svg", sharp_svg!(r#"<rect x="5" y="5" width="14" height="14"/>"#)),
    ("icons/window-restore.svg", sharp_svg!(r#"<rect x="4" y="8" width="12" height="12"/><polyline points="8,8 8,4 20,4 20,16 16,16"/>"#)),
    ("icons/window-close.svg", sharp_svg!(r#"<line x1="5" y1="5" x2="19" y2="19"/><line x1="19" y1="5" x2="5" y2="19"/>"#)),
    ("icons/arrow-left.svg", sharp_svg!(r#"<line x1="19" y1="12" x2="5" y2="12"/><polyline points="11,6 5,12 11,18"/>"#)),
    ("icons/arrow-right.svg", sharp_svg!(r#"<line x1="5" y1="12" x2="19" y2="12"/><polyline points="13,6 19,12 13,18"/>"#)),
    ("icons/arrow-up.svg", sharp_svg!(r#"<line x1="12" y1="19" x2="12" y2="5"/><polyline points="6,11 12,5 18,11"/>"#)),
    ("icons/arrow-down.svg", sharp_svg!(r#"<line x1="12" y1="5" x2="12" y2="19"/><polyline points="6,13 12,19 18,13"/>"#)),
    ("icons/arrow-up-right.svg", sharp_svg!(r#"<line x1="6" y1="18" x2="18" y2="6"/><polyline points="9,6 18,6 18,15"/>"#)),
    ("icons/arrow-down-up.svg", sharp_svg!(r#"<polyline points="4,8 8,4 12,8"/><line x1="8" y1="4" x2="8" y2="20"/><polyline points="12,16 16,20 20,16"/><line x1="16" y1="4" x2="16" y2="20"/>"#)),
    ("icons/arrow-up-down.svg", sharp_svg!(r#"<polyline points="4,8 8,4 12,8"/><line x1="8" y1="4" x2="8" y2="20"/><polyline points="12,16 16,20 20,16"/><line x1="16" y1="4" x2="16" y2="20"/>"#)),
    ("icons/arrow-left-right.svg", sharp_svg!(r#"<polyline points="8,4 4,8 8,12"/><line x1="4" y1="8" x2="20" y2="8"/><polyline points="16,12 20,16 16,20"/><line x1="4" y1="16" x2="20" y2="16"/>"#)),
    ("icons/arrow-down-to-line.svg", sharp_svg!(r#"<line x1="12" y1="3" x2="12" y2="16"/><polyline points="7,11 12,16 17,11"/><line x1="4" y1="20" x2="20" y2="20"/>"#)),
    ("icons/arrow-up-to-line.svg", sharp_svg!(r#"<line x1="4" y1="4" x2="20" y2="4"/><line x1="12" y1="8" x2="12" y2="21"/><polyline points="7,13 12,8 17,13"/>"#)),
    ("icons/chevron-left.svg", sharp_svg!(r#"<polyline points="15,6 9,12 15,18"/>"#)),
    ("icons/chevron-right.svg", sharp_svg!(r#"<polyline points="9,6 15,12 9,18"/>"#)),
    ("icons/chevron-up.svg", sharp_svg!(r#"<polyline points="6,15 12,9 18,15"/>"#)),
    ("icons/chevron-down.svg", sharp_svg!(r#"<polyline points="6,9 12,15 18,9"/>"#)),
    ("icons/rotate-cw.svg", sharp_svg!(r#"<path d="M20 4V10H14"/><path d="M20 10A8 8 0 1 0 18.8 15.8"/>"#)),
    ("icons/rotate-ccw.svg", sharp_svg!(r#"<path d="M4 4V10H10"/><path d="M4 10A8 8 0 1 1 5.2 15.8"/>"#)),
    ("icons/refresh-cw.svg", sharp_svg!(r#"<path d="M20 4V9H15"/><path d="M4 20V15H9"/><path d="M20 9A8 8 0 0 0 6.3 6.3L4 9"/><path d="M4 15A8 8 0 0 0 17.7 17.7L20 15"/>"#)),
    ("icons/plus.svg", sharp_svg!(r#"<line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/>"#)),
    ("icons/minus.svg", sharp_svg!(r#"<line x1="5" y1="12" x2="19" y2="12"/>"#)),
    ("icons/x.svg", sharp_svg!(r#"<line x1="6" y1="6" x2="18" y2="18"/><line x1="18" y1="6" x2="6" y2="18"/>"#)),
    ("icons/check.svg", sharp_svg!(r#"<polyline points="5,13 10,18 19,7"/>"#)),
    ("icons/search.svg", sharp_svg!(r#"<circle cx="10.5" cy="10.5" r="6.5"/><line x1="15.5" y1="15.5" x2="20" y2="20"/>"#)),
    ("icons/search-slash.svg", sharp_svg!(r#"<circle cx="10.5" cy="10.5" r="6.5"/><line x1="15.5" y1="15.5" x2="20" y2="20"/><line x1="8" y1="13" x2="13" y2="8"/>"#)),
    ("icons/search-x.svg", sharp_svg!(r#"<circle cx="10.5" cy="10.5" r="6.5"/><line x1="15.5" y1="15.5" x2="20" y2="20"/><line x1="8.5" y1="8.5" x2="12.5" y2="12.5"/><line x1="12.5" y1="8.5" x2="8.5" y2="12.5"/>"#)),
    ("icons/zoom-in.svg", sharp_svg!(r#"<circle cx="10.5" cy="10.5" r="6.5"/><line x1="15.5" y1="15.5" x2="20" y2="20"/><line x1="10.5" y1="8" x2="10.5" y2="13"/><line x1="8" y1="10.5" x2="13" y2="10.5"/>"#)),
    ("icons/zoom-out.svg", sharp_svg!(r#"<circle cx="10.5" cy="10.5" r="6.5"/><line x1="15.5" y1="15.5" x2="20" y2="20"/><line x1="8" y1="10.5" x2="13" y2="10.5"/>"#)),
    ("icons/sliders-horizontal.svg", sharp_svg!(r#"<line x1="3" y1="6" x2="6" y2="6"/><rect x="6" y="4" width="4" height="4"/><line x1="10" y1="6" x2="21" y2="6"/><line x1="3" y1="12" x2="14" y2="12"/><rect x="14" y="10" width="4" height="4"/><line x1="18" y1="12" x2="21" y2="12"/><line x1="3" y1="18" x2="8" y2="18"/><rect x="8" y="16" width="4" height="4"/><line x1="12" y1="18" x2="21" y2="18"/>"#)),
    ("icons/square-chevron-right.svg", sharp_svg!(r#"<rect x="3" y="3" width="18" height="18"/><polyline points="10,8 14,12 10,16"/>"#)),
    ("icons/square-terminal.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><polyline points="7,9 11,12 7,15"/><line x1="13" y1="15" x2="17" y2="15"/>"#)),

    // --- Home, Quick access, Sidebar, Drives, Network, System ---
    ("icons/house.svg", sharp_svg!(r#"<polygon points="4,10.5 12,3.5 20,10.5 20,20 15,20 15,13.5 9,13.5 9,20 4,20"/>"#)),
    ("icons/monitor.svg", sharp_svg!(r#"<rect x="2" y="4" width="20" height="13"/><line x1="12" y1="17" x2="12" y2="20"/><line x1="7" y1="20" x2="17" y2="20"/>"#)),
    ("icons/download.svg", sharp_svg!(r#"<line x1="12" y1="3" x2="12" y2="16"/><polyline points="7,11 12,16 17,11"/><line x1="4" y1="20" x2="20" y2="20"/>"#)),
    ("icons/upload.svg", sharp_svg!(r#"<line x1="12" y1="16" x2="12" y2="3"/><polyline points="7,8 12,3 17,8"/><line x1="4" y1="20" x2="20" y2="20"/>"#)),
    ("icons/file-text.svg", sharp_svg!(r#"<polygon points="5,3 15,3 19,7 19,21 5,21"/><polyline points="14,3 14,8 19,8"/><line x1="8" y1="12" x2="16" y2="12"/><line x1="8" y1="16" x2="16" y2="16"/>"#)),
    ("icons/image.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><polyline points="4,17 9,11 13,15 16,12 20,17"/><rect x="14.5" y="7" width="3" height="3" fill="currentColor" stroke="none"/>"#)),
    ("icons/images.svg", sharp_svg!(r#"<rect x="6" y="3" width="15" height="14"/><polyline points="7,14 11,9 15,13 17,10.5 20,14"/><rect x="16" y="6" width="2.5" height="2.5" fill="currentColor" stroke="none"/><polyline points="3,7 3,20 17,20"/>"#)),
    ("icons/music.svg", sharp_svg!(r#"<polyline points="8,17 8,5 19,3 19,15"/><rect x="4" y="16" width="4" height="4"/><rect x="15" y="14" width="4" height="4"/>"#)),
    ("icons/video.svg", sharp_svg!(r#"<rect x="2" y="6" width="13" height="12"/><polygon points="15,10 22,6.5 22,17.5 15,14"/>"#)),
    ("icons/file-video-camera.svg", sharp_svg!(r#"<rect x="2" y="6" width="13" height="12"/><polygon points="15,10 22,6.5 22,17.5 15,14"/>"#)),
    ("icons/hard-drive.svg", sharp_svg!(r#"<rect x="2" y="6" width="20" height="12"/><line x1="2" y1="13" x2="22" y2="13"/><rect x="16" y="15" width="3" height="1.8" fill="currentColor" stroke="none"/>"#)),
    ("icons/chart-pie.svg", sharp_svg!(r#"<rect x="4" y="4" width="16" height="16"/><polyline points="12,4 12,12 20,12"/>"#)),
    ("icons/cloud.svg", sharp_svg!(r#"<path d="M6 19H18.5A4 4 0 0 0 18.5 11A5.5 5.5 0 0 0 8 9A4.5 4.5 0 0 0 6 19Z"/>"#)),
    ("icons/cloud-download.svg", sharp_svg!(r#"<path d="M6 16H18.5A4 4 0 0 0 18.5 8A5.5 5.5 0 0 0 8 6A4.5 4.5 0 0 0 6 16"/><line x1="12" y1="12" x2="12" y2="21"/><polyline points="9,18 12,21 15,18"/>"#)),
    ("icons/network.svg", sharp_svg!(r#"<rect x="9.5" y="3" width="5" height="5"/><rect x="3" y="16" width="5" height="5"/><rect x="16" y="16" width="5" height="5"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="5.5" y1="12" x2="18.5" y2="12"/><line x1="5.5" y1="12" x2="5.5" y2="16"/><line x1="18.5" y1="12" x2="18.5" y2="16"/>"#)),
    ("icons/trash.svg", sharp_svg!(r#"<line x1="4" y1="6" x2="20" y2="6"/><polyline points="9,6 9,3 15,3 15,6"/><rect x="6" y="6" width="12" height="15"/><line x1="10" y1="10" x2="10" y2="17"/><line x1="14" y1="10" x2="14" y2="17"/>"#)),
    ("icons/trash-off.svg", sharp_svg!(r#"<line x1="4" y1="6" x2="20" y2="6"/><polyline points="9,6 9,3 15,3 15,6"/><rect x="6" y="6" width="12" height="15"/><line x1="3" y1="3" x2="21" y2="21"/>"#)),
    ("icons/settings.svg", sharp_svg!(r#"<rect x="4" y="4" width="16" height="16"/><rect x="9" y="9" width="6" height="6"/>"#)),

    // --- Folders & files ---
    ("icons/folder.svg", sharp_svg!(r#"<polygon points="3,5 10,5 12,8 21,8 21,19 3,19"/>"#)),
    ("icons/folder-open.svg", sharp_svg!(r#"<polyline points="3,19 3,5 10,5 12,8 20,8 20,11"/><polygon points="5,11 22,11 19,19 3,19"/>"#)),
    ("icons/folder-plus.svg", sharp_svg!(r#"<polygon points="3,5 10,5 12,8 21,8 21,19 3,19"/><line x1="12" y1="11" x2="12" y2="16"/><line x1="9.5" y1="13.5" x2="14.5" y2="13.5"/>"#)),
    ("icons/folder-x.svg", sharp_svg!(r#"<polygon points="3,5 10,5 12,8 21,8 21,19 3,19"/><line x1="10" y1="11.5" x2="14" y2="15.5"/><line x1="14" y1="11.5" x2="10" y2="15.5"/>"#)),
    ("icons/folder-search.svg", sharp_svg!(r#"<polyline points="12,19 3,19 3,5 10,5 12,8 21,8 21,12"/><circle cx="17" cy="16.5" r="3"/><line x1="19.5" y1="19" x2="21.5" y2="21"/>"#)),
    ("icons/folder-tree.svg", sharp_svg!(r#"<polyline points="3,4 3,17 9,17"/><line x1="3" y1="8" x2="9" y2="8"/><rect x="9" y="5" width="12" height="6"/><rect x="9" y="14" width="12" height="6"/>"#)),
    ("icons/folder-cog.svg", sharp_svg!(r#"<polyline points="12,19 3,19 3,5 10,5 12,8 21,8 21,12"/><rect x="14.5" y="14.5" width="6" height="6"/><rect x="16.5" y="16.5" width="2" height="2"/>"#)),
    ("icons/folder-down.svg", sharp_svg!(r#"<polygon points="3,5 10,5 12,8 21,8 21,19 3,19"/><line x1="12" y1="11" x2="12" y2="16.5"/><polyline points="9.5,14 12,16.5 14.5,14"/>"#)),
    ("icons/folder-up.svg", sharp_svg!(r#"<polygon points="3,5 10,5 12,8 21,8 21,19 3,19"/><line x1="12" y1="16.5" x2="12" y2="11"/><polyline points="9.5,13.5 12,11 14.5,13.5"/>"#)),
    ("icons/folder-input.svg", sharp_svg!(r#"<polyline points="3,10 3,5 10,5 12,8 21,8 21,19 3,19 3,16"/><line x1="2" y1="13" x2="12" y2="13"/><polyline points="9,10 12,13 9,16"/>"#)),
    ("icons/folder-output.svg", sharp_svg!(r#"<polyline points="3,10 3,5 10,5 12,8 21,8 21,19 3,19 3,16"/><line x1="12" y1="13" x2="2" y2="13"/><polyline points="5,10 2,13 5,16"/>"#)),
    ("icons/folder-sync.svg", sharp_svg!(r#"<polyline points="12,19 3,19 3,5 10,5 12,8 21,8 21,12"/><rect x="14" y="14" width="7" height="6"/><line x1="14" y1="17" x2="21" y2="17"/>"#)),
    ("icons/file.svg", sharp_svg!(r#"<polygon points="5,3 15,3 19,7 19,21 5,21"/><polyline points="14,3 14,8 19,8"/>"#)),
    ("icons/files.svg", sharp_svg!(r#"<polygon points="8,2 16,2 20,6 20,18 8,18"/><polyline points="15,2 15,7 20,7"/><polyline points="5,6 5,21 17,21"/>"#)),
    ("icons/file-archive.svg", sharp_svg!(r#"<polygon points="5,3 15,3 19,7 19,21 5,21"/><polyline points="14,3 14,8 19,8"/><line x1="10" y1="8" x2="10" y2="18"/><line x1="8.5" y1="10" x2="11.5" y2="10"/><line x1="8.5" y1="13" x2="11.5" y2="13"/><rect x="8.5" y="16" width="3" height="3"/>"#)),
    ("icons/file-code.svg", sharp_svg!(r#"<polygon points="5,3 15,3 19,7 19,21 5,21"/><polyline points="14,3 14,8 19,8"/><polyline points="10,13 8,15 10,17"/><polyline points="14,13 16,15 14,17"/>"#)),
    ("icons/file-image.svg", sharp_svg!(r#"<polygon points="5,3 15,3 19,7 19,21 5,21"/><polyline points="14,3 14,8 19,8"/><polyline points="7,18 10,14 13,17 15,15 17,18"/>"#)),
    ("icons/file-music.svg", sharp_svg!(r#"<polygon points="5,3 15,3 19,7 19,21 5,21"/><polyline points="14,3 14,8 19,8"/><polyline points="12,17 12,11 16,10"/><rect x="9" y="15.5" width="3" height="2.5"/>"#)),
    ("icons/file-spreadsheet.svg", sharp_svg!(r#"<polygon points="5,3 15,3 19,7 19,21 5,21"/><polyline points="14,3 14,8 19,8"/><rect x="8" y="12" width="8" height="6"/><line x1="12" y1="12" x2="12" y2="18"/><line x1="8" y1="15" x2="16" y2="15"/>"#)),
    ("icons/file-plus.svg", sharp_svg!(r#"<polygon points="5,3 15,3 19,7 19,21 5,21"/><polyline points="14,3 14,8 19,8"/><line x1="12" y1="12" x2="12" y2="18"/><line x1="9" y1="15" x2="15" y2="15"/>"#)),
    ("icons/file-search.svg", sharp_svg!(r#"<polyline points="12,21 5,21 5,3 15,3 19,7 19,12"/><polyline points="14,3 14,8 19,8"/><circle cx="16.5" cy="16.5" r="3"/><line x1="19" y1="19" x2="21.5" y2="21.5"/>"#)),
    ("icons/file-check.svg", sharp_svg!(r#"<polygon points="5,3 15,3 19,7 19,21 5,21"/><polyline points="14,3 14,8 19,8"/><polyline points="9,15 11,17 15,13"/>"#)),
    ("icons/file-diff.svg", sharp_svg!(r#"<polygon points="5,3 15,3 19,7 19,21 5,21"/><polyline points="14,3 14,8 19,8"/><line x1="12" y1="11" x2="12" y2="15"/><line x1="10" y1="13" x2="14" y2="13"/><line x1="10" y1="18" x2="14" y2="18"/>"#)),
    ("icons/file-down.svg", sharp_svg!(r#"<polygon points="5,3 15,3 19,7 19,21 5,21"/><polyline points="14,3 14,8 19,8"/><line x1="12" y1="12" x2="12" y2="18"/><polyline points="9.5,15.5 12,18 14.5,15.5"/>"#)),
    ("icons/file-pen.svg", sharp_svg!(r#"<polygon points="5,3 15,3 19,7 19,21 5,21"/><polyline points="14,3 14,8 19,8"/><line x1="9" y1="17" x2="15" y2="11"/>"#)),
    ("icons/file-type.svg", sharp_svg!(r#"<polygon points="5,3 15,3 19,7 19,21 5,21"/><polyline points="14,3 14,8 19,8"/><line x1="9" y1="13" x2="15" y2="13"/><line x1="12" y1="13" x2="12" y2="18"/>"#)),

    // --- Lists, actions, clipboard, squares ---
    ("icons/list.svg", sharp_svg!(r#"<line x1="8" y1="6" x2="21" y2="6"/><line x1="8" y1="12" x2="21" y2="12"/><line x1="8" y1="18" x2="21" y2="18"/><rect x="3" y="5" width="2" height="2" fill="currentColor" stroke="none"/><rect x="3" y="11" width="2" height="2" fill="currentColor" stroke="none"/><rect x="3" y="17" width="2" height="2" fill="currentColor" stroke="none"/>"#)),
    ("icons/list-checks.svg", sharp_svg!(r#"<polyline points="3,7 5,9 8,5"/><line x1="11" y1="7" x2="21" y2="7"/><polyline points="3,17 5,19 8,15"/><line x1="11" y1="17" x2="21" y2="17"/><line x1="11" y1="12" x2="21" y2="12"/>"#)),
    ("icons/list-filter.svg", sharp_svg!(r#"<line x1="3" y1="6" x2="21" y2="6"/><line x1="6" y1="12" x2="18" y2="12"/><line x1="10" y1="18" x2="14" y2="18"/>"#)),
    ("icons/list-tree.svg", sharp_svg!(r#"<line x1="8" y1="6" x2="21" y2="6"/><line x1="13" y1="12" x2="21" y2="12"/><line x1="13" y1="18" x2="21" y2="18"/><polyline points="4,6 4,18 9,18"/><line x1="4" y1="12" x2="9" y2="12"/>"#)),
    ("icons/list-plus.svg", sharp_svg!(r#"<line x1="3" y1="6" x2="19" y2="6"/><line x1="3" y1="12" x2="14" y2="12"/><line x1="3" y1="18" x2="14" y2="18"/><line x1="18" y1="12" x2="18" y2="18"/><line x1="15" y1="15" x2="21" y2="15"/>"#)),
    ("icons/list-x.svg", sharp_svg!(r#"<line x1="3" y1="6" x2="19" y2="6"/><line x1="3" y1="12" x2="13" y2="12"/><line x1="3" y1="18" x2="13" y2="18"/><line x1="16" y1="13" x2="21" y2="18"/><line x1="21" y1="13" x2="16" y2="18"/>"#)),
    ("icons/copy.svg", sharp_svg!(r#"<rect x="8" y="8" width="13" height="13"/><polyline points="4,16 3,16 3,3 16,3 16,4"/>"#)),
    ("icons/clipboard-copy.svg", sharp_svg!(r#"<rect x="8" y="2" width="8" height="4"/><polyline points="16,4 19,4 19,21 5,21 5,4 8,4"/><line x1="9" y1="11" x2="15" y2="11"/><line x1="9" y1="15" x2="15" y2="15"/>"#)),
    ("icons/clipboard-paste.svg", sharp_svg!(r#"<rect x="8" y="2" width="8" height="4"/><polyline points="16,4 19,4 19,10"/><polyline points="5,4 8,4"/><polyline points="12,20 5,20 5,4"/><rect x="11" y="10" width="9" height="11"/>"#)),
    ("icons/scissors.svg", sharp_svg!(r#"<rect x="3" y="4" width="5" height="5"/><rect x="3" y="15" width="5" height="5"/><line x1="8" y1="8" x2="20" y2="19"/><line x1="8" y1="16" x2="20" y2="5"/>"#)),
    ("icons/pencil.svg", sharp_svg!(r#"<polygon points="4,20 4,16 16,4 20,8 8,20"/><line x1="14" y1="6" x2="18" y2="10"/>"#)),
    ("icons/save.svg", sharp_svg!(r#"<polygon points="4,3 17,3 20,6 20,21 4,21"/><rect x="7" y="13" width="10" height="8"/><rect x="8" y="3" width="7" height="5"/>"#)),
    ("icons/printer.svg", sharp_svg!(r#"<rect x="6" y="3" width="12" height="5"/><rect x="3" y="8" width="18" height="9"/><rect x="6" y="14" width="12" height="7"/>"#)),
    ("icons/square.svg", sharp_svg!(r#"<rect x="3" y="3" width="18" height="18"/>"#)),
    ("icons/square-plus.svg", sharp_svg!(r#"<rect x="3" y="3" width="18" height="18"/><line x1="12" y1="8" x2="12" y2="16"/><line x1="8" y1="12" x2="16" y2="12"/>"#)),
    ("icons/square-check.svg", sharp_svg!(r#"<rect x="3" y="3" width="18" height="18"/><polyline points="8,12.5 11,15.5 16,9.5"/>"#)),
    ("icons/square-menu.svg", sharp_svg!(r#"<rect x="3" y="3" width="18" height="18"/><line x1="7" y1="8" x2="17" y2="8"/><line x1="7" y1="12" x2="17" y2="12"/><line x1="7" y1="16" x2="17" y2="16"/>"#)),
    ("icons/square-arrow-out-up-right.svg", sharp_svg!(r#"<polyline points="20,13 20,20 4,20 4,4 11,4"/><polyline points="15,4 20,4 20,9"/><line x1="11" y1="13" x2="20" y2="4"/>"#)),
    ("icons/square-split-horizontal.svg", sharp_svg!(r#"<rect x="3" y="4" width="18" height="16"/><line x1="12" y1="4" x2="12" y2="20"/>"#)),
    ("icons/external-link.svg", sharp_svg!(r#"<polyline points="18,13 18,20 4,20 4,6 11,6"/><polyline points="15,4 20,4 20,9"/><line x1="10" y1="14" x2="20" y2="4"/>"#)),

    // --- Common status, media, & utility icons ---
    ("icons/eye.svg", sharp_svg!(r#"<polygon points="2,12 7,6 17,6 22,12 17,18 7,18"/><rect x="10" y="10" width="4" height="4"/>"#)),
    ("icons/eye-off.svg", sharp_svg!(r#"<polygon points="2,12 7,6 17,6 22,12 17,18 7,18"/><line x1="4" y1="4" x2="20" y2="20"/>"#)),
    ("icons/star.svg", sharp_svg!(r#"<polygon points="12,3 14.9,8.8 21,9.7 16.5,14.1 17.6,20.2 12,17.3 6.4,20.2 7.5,14.1 3,9.7 9.1,8.8"/>"#)),
    ("icons/pin.svg", sharp_svg!(r#"<polygon points="8,4 16,4 15,10 18,13 6,13 9,10"/><line x1="12" y1="13" x2="12" y2="21"/>"#)),
    ("icons/pin-off.svg", sharp_svg!(r#"<polygon points="8,4 16,4 15,10 18,13 6,13 9,10"/><line x1="12" y1="13" x2="12" y2="21"/><line x1="4" y1="4" x2="20" y2="20"/>"#)),
    ("icons/tag.svg", sharp_svg!(r#"<polygon points="3,3 12,3 21,12 12,21 3,12"/><rect x="7" y="7" width="2.5" height="2.5" fill="currentColor" stroke="none"/>"#)),
    ("icons/clock.svg", sharp_svg!(r#"<rect x="3" y="3" width="18" height="18"/><polyline points="12,7 12,12 16,14"/>"#)),
    ("icons/lock.svg", sharp_svg!(r#"<rect x="4" y="11" width="16" height="10"/><polyline points="8,11 8,5 16,5 16,11"/>"#)),
    ("icons/archive.svg", sharp_svg!(r#"<rect x="2" y="4" width="20" height="4"/><rect x="4" y="8" width="16" height="12"/><line x1="10" y1="12" x2="14" y2="12"/>"#)),
    ("icons/package.svg", sharp_svg!(r#"<polygon points="12,2 21,7 21,17 12,22 3,17 3,7"/><polyline points="3,7 12,12 21,7"/><line x1="12" y1="12" x2="12" y2="22"/>"#)),
    ("icons/bookmark.svg", sharp_svg!(r#"<polygon points="6,3 18,3 18,21 12,16.5 6,21"/>"#)),
    ("icons/usb.svg", sharp_svg!(r#"<rect x="6" y="8" width="12" height="10"/><rect x="8" y="3" width="8" height="5"/><line x1="12" y1="18" x2="12" y2="22"/>"#)),
    ("icons/server.svg", sharp_svg!(r#"<rect x="3" y="3" width="18" height="8"/><rect x="3" y="13" width="18" height="8"/><rect x="6" y="6" width="2" height="2" fill="currentColor" stroke="none"/><rect x="6" y="16" width="2" height="2" fill="currentColor" stroke="none"/>"#)),
    ("icons/bell.svg", sharp_svg!(r#"<polygon points="6,16 6,9 9,4 15,4 18,9 18,16 20,18 4,18"/><line x1="10" y1="21" x2="14" y2="21"/>"#)),
    ("icons/info.svg", sharp_svg!(r#"<rect x="3" y="3" width="18" height="18"/><line x1="12" y1="11" x2="12" y2="16"/><rect x="11" y="7" width="2" height="2" fill="currentColor" stroke="none"/>"#)),
    ("icons/shield-check.svg", sharp_svg!(r#"<polygon points="12,3 20,6 20,13 12,21 4,13 4,6"/><polyline points="9,12 11,14 15,10"/>"#)),
    ("icons/shield-alert.svg", sharp_svg!(r#"<polygon points="12,3 20,6 20,13 12,21 4,13 4,6"/><line x1="12" y1="8" x2="12" y2="13"/><rect x="11" y="15" width="2" height="2" fill="currentColor" stroke="none"/>"#)),
    ("icons/triangle-alert.svg", sharp_svg!(r#"<polygon points="12,3 22,20 2,20"/><line x1="12" y1="9" x2="12" y2="14"/><rect x="11" y="16" width="2" height="2" fill="currentColor" stroke="none"/>"#)),
    ("icons/circle-alert.svg", sharp_svg!(r#"<rect x="3" y="3" width="18" height="18"/><line x1="12" y1="8" x2="12" y2="13"/><rect x="11" y="15" width="2" height="2" fill="currentColor" stroke="none"/>"#)),
    ("icons/circle-check.svg", sharp_svg!(r#"<rect x="3" y="3" width="18" height="18"/><polyline points="8,12.5 11,15.5 16,9.5"/>"#)),
    ("icons/circle-plus.svg", sharp_svg!(r#"<rect x="3" y="3" width="18" height="18"/><line x1="12" y1="8" x2="12" y2="16"/><line x1="8" y1="12" x2="16" y2="12"/>"#)),
    ("icons/circle-x.svg", sharp_svg!(r#"<rect x="3" y="3" width="18" height="18"/><line x1="9" y1="9" x2="15" y2="15"/><line x1="15" y1="9" x2="9" y2="15"/>"#)),
    ("icons/play.svg", sharp_svg!(r#"<polygon points="6,4 20,12 6,20"/>"#)),
    ("icons/pause.svg", sharp_svg!(r#"<rect x="6" y="4" width="4" height="16"/><rect x="14" y="4" width="4" height="16"/>"#)),
    ("icons/volume-2.svg", sharp_svg!(r#"<polygon points="3,9 8,9 13,4 13,20 8,15 3,15"/><polyline points="17,8 19,10 19,14 17,16"/><polyline points="20,5 22,7 22,17 20,19"/>"#)),
    ("icons/volume-x.svg", sharp_svg!(r#"<polygon points="3,9 8,9 13,4 13,20 8,15 3,15"/><line x1="17" y1="9" x2="22" y2="15"/><line x1="22" y1="9" x2="17" y2="15"/>"#)),
];

fn sharp_override(path: &str) -> Option<&'static [u8]> {
    SHARP_OVERRIDES.iter().find(|(p, _)| *p == path).map(|(_, svg)| *svg)
}

/// Converts any Lucide SVG not explicitly overridden into a sharper line icon by
/// replacing round stroke caps/joins and removing `rx`/`ry` radii on `<rect>` elements.
fn sharpen_lucide_svg(bytes: Cow<'static, [u8]>) -> Cow<'static, [u8]> {
    let Ok(s) = std::str::from_utf8(&bytes) else {
        return bytes;
    };
    let s = s
        .replace(r#"stroke-linecap="round""#, r#"stroke-linecap="square""#)
        .replace(r#"stroke-linejoin="round""#, r#"stroke-linejoin="miter""#)
        .replace(r#"stroke-width="2""#, r#"stroke-width="1.8""#);
    let out = strip_rect_radii(&s);
    Cow::Owned(out.into_bytes())
}

/// Strips `rx="..."` and `ry="..."` attributes only inside `<rect ...>` elements,
/// preserving `<ellipse ...>` radii untouched.
fn strip_rect_radii(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(start) = rest.find("<rect") {
        let after_kw = &rest[start + 5..];
        let is_rect_tag = after_kw.chars().next().is_some_and(|c| c.is_whitespace() || c == '>' || c == '/');
        if !is_rect_tag {
            out.push_str(&rest[..start + 5]);
            rest = after_kw;
            continue;
        }
        out.push_str(&rest[..start + 5]);
        if let Some(end) = after_kw.find('>') {
            let tag_body = &after_kw[..end];
            out.push_str(&remove_attr(
                &remove_attr(tag_body, "rx"),
                "ry",
            ));
            out.push('>');
            rest = &after_kw[end + 1..];
        } else {
            out.push_str(after_kw);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

fn remove_attr(tag_body: &str, attr: &str) -> String {
    let mut out = String::with_capacity(tag_body.len());
    let mut rest = tag_body;
    while let Some(pos) = rest.find(attr) {
        let before_ok = pos == 0 || rest.as_bytes()[pos - 1].is_ascii_whitespace();
        let after = &rest[pos + attr.len()..];
        if before_ok {
            let trimmed = after.trim_start();
            if let Some(after_eq) = trimmed.strip_prefix('=') {
                let after_eq = after_eq.trim_start();
                if let Some(q) = after_eq.chars().next().filter(|&c| c == '"' || c == '\'') {
                    if let Some(close) = after_eq[1..].find(q) {
                        let prefix = &rest[..pos];
                        out.push_str(prefix.trim_end_matches(|c: char| c.is_ascii_whitespace()));
                        rest = &after_eq[1 + close + 1..];
                        continue;
                    }
                }
            }
        }
        out.push_str(&rest[..pos + attr.len()]);
        rest = after;
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sharp_override_is_valid_svg_and_free_of_round_attrs() {
        let opt = resvg::usvg::Options::default();
        for (path, bytes) in SHARP_OVERRIDES {
            let text = std::str::from_utf8(bytes).expect("utf-8 svg");
            assert!(!text.contains(r#"stroke-linecap="round""#), "{path} still has round cap");
            assert!(!text.contains(r#"stroke-linejoin="round""#), "{path} still has round join");
            assert!(!text.contains("rx="), "{path} still has rx=");
            assert!(!text.contains("ry="), "{path} still has ry=");
            let tree = resvg::usvg::Tree::from_data(bytes, &opt).unwrap_or_else(|e| panic!("{path}: {e}"));
            let sz = tree.size();
            assert!(sz.width() > 0.0 && sz.height() > 0.0, "{path}: zero size");
        }
    }

    #[test]
    fn sharp_assets_loads_overrides_and_sharpens_fallbacks() {
        let assets = SharpAssets;
        for path in [
            "icons/house.svg",
            "icons/settings.svg",
            "icons/music.svg",
            "icons/chart-pie.svg",
            "icons/sliders-horizontal.svg",
            "icons/calendar.svg",
        ] {
            let data = assets.load(path).unwrap().unwrap_or_else(|| panic!("missing {path}"));
            let text = std::str::from_utf8(&data).unwrap();
            assert!(!text.contains(r#"stroke-linecap="round""#), "{path} still has round cap");
            assert!(!text.contains(r#"stroke-linejoin="round""#), "{path} still has round join");
        }
    }

    #[test]
    fn strip_rect_radii_keeps_ellipse_attributes_intact() {
        let sample = r#"<svg><rect width="20" height="14" x="2" y="3" rx="2" ry="2" /><ellipse cx="12" cy="5" rx="9" ry="3" /></svg>"#;
        let out = strip_rect_radii(sample);
        assert!(!out.contains(r#"<rect width="20" height="14" x="2" y="3" rx"#), "{out}");
        assert!(out.contains(r#"<ellipse cx="12" cy="5" rx="9" ry="3" />"#), "{out}");
    }
}
