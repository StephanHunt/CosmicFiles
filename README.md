<div align="center">

<img src=".github/assets/cosmicfiles-banner.png" alt="CosmicFiles" width="100%" />

<br /><br />

![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-1A85FF?style=flat-square&labelColor=16181D)
![Rust](https://img.shields.io/badge/Rust-Edition%202024-2A2D34?style=flat-square&labelColor=16181D)
![UI](https://img.shields.io/badge/UI-GPUI%20Native-1A85FF?style=flat-square&labelColor=16181D)
![Version](https://img.shields.io/badge/Version-2.0.0-2A2D34?style=flat-square&labelColor=16181D)
![License](https://img.shields.io/badge/License-MIT-1A85FF?style=flat-square&labelColor=16181D)

<p>
  <strong>A fast, focused, GPU-accelerated Windows File Manager written in Rust.</strong><br />
  <sub>Clean Explorer replacement with DirectLook instant preview, NTFS MFT search, and native Open/Save dialogs — zero bloat, zero telemetry.</sub>
</p>

<p>
  <a href="#core-capabilities">Capabilities</a> &nbsp;•&nbsp;
  <a href="#release-binaries">Binaries</a> &nbsp;•&nbsp;
  <a href="#workspace-architecture">Architecture</a> &nbsp;•&nbsp;
  <a href="#build-from-source">Build</a> &nbsp;•&nbsp;
  <a href="#installation">Install</a> &nbsp;•&nbsp;
  <a href="#license">License</a>
</p>

<br />

<img src=".github/assets/hero.svg" alt="CosmicFiles — Native Windows File Manager UI Preview" width="100%" />

</div>

<img src=".github/assets/divider.svg" alt="" width="100%" />

## Core Capabilities

<table>
  <tr>
    <td width="50%" valign="top">
      <strong>MFT Instant Search</strong><br />
      <sub>Direct NTFS Master File Table scanning and in-memory name indexing for sub-millisecond file lookup across whole drives.</sub>
    </td>
    <td width="50%" valign="top">
      <strong>DirectLook Preview</strong><br />
      <sub>Standalone Spacebar quick-previewer (<code>directlook.exe</code>) supporting images, video, audio, PDF, code, Markdown, and archives.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <strong>Deep Windows Integration</strong><br />
      <sub>One-click Default File Manager registration (<code>Win+E</code>, This PC, Recycle Bin), native Open/Save COM dialog hooks (<code>cosmicfiles_dialog.dll</code>), and context menus.</sub>
    </td>
    <td width="50%" valign="top">
      <strong>Adaptive Native Visuals</strong><br />
      <sub>GPU-rendered GPUI interface with Windows <code>Mica</code>, <code>MicaAlt</code>, <code>Acrylic</code>, and <code>Solid</code> materials, tabs, dual-pane view, and custom <code>theme.toml</code> packs.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <strong>Built-in Archive Engine</strong><br />
      <sub>Browse inside and edit <code>.zip</code>, <code>.7z</code>, <code>.rar</code>, <code>.tar</code>, <code>.gz</code>, <code>.zst</code>, <code>.xz</code>, and <code>.iso</code> volumes seamlessly like normal folders.</sub>
    </td>
    <td width="50%" valign="top">
      <strong>Offline Utilities &amp; Workflows</strong><br />
      <sub>Offline audio/video/image/document converter, Git status badges, SFTP/FTP remote browsing, Auto-Organizer, and Snipping Tool.</sub>
    </td>
  </tr>
</table>

<img src=".github/assets/divider.svg" alt="" width="100%" />

## Release Binaries

Keep all 5 compiled binaries in the same directory so shell hooks, previews, and UAC elevation resolve side by side:

| Binary | Role |
| :--- | :--- |
| `CosmicFiles.exe` | Main GPU-accelerated file manager application |
| `directlook.exe` | Spacebar quick-preview companion host |
| `cosmicfiles_dialog.dll` | Native Win32/COM `IFileOpenDialog` &amp; `IFileSaveDialog` replacement |
| `cosmicfiles-elevated.exe` | On-demand elevated file operations helper |
| `cosmicfiles-launcher.exe` | Lightweight process launcher helper |

<img src=".github/assets/divider.svg" alt="" width="100%" />

## Workspace Architecture

```text
CosmicFiles/
├── crates/
│   ├── rf-app         # Main GPUI UI, workspace, settings, themes & DirectLook binary
│   ├── rf-core        # Pure Rust indexing, rename rules, filtering & history logic
│   ├── rf-win         # Win32 shell integration, MFT reader, thumbnails & default FM
│   ├── rf-dialog      # COM In-Process Open/Save dialog hook (cosmicfiles_dialog.dll)
│   ├── rf-archive     # Native archive reading, extraction, writing & ISO/UDF browsing
│   ├── rf-convert     # Offline media, image & document conversion engine
│   ├── rf-elevate     # Elevated worker binary (cosmicfiles-elevated.exe)
│   ├── rf-launcher    # Fast launcher stub (cosmicfiles-launcher.exe)
│   ├── rf-player      # Hardware-accelerated media playback backend
│   ├── rustdecoder    # Audio/video demuxing & decoding helpers
│   └── rf-jxl         # JPEG XL image decoding support
└── tools/
    └── gpustress      # GPU rendering benchmark helper
```

<img src=".github/assets/divider.svg" alt="" width="100%" />

## Build from Source

### Prerequisites

- **OS:** Windows 10 / Windows 11 (x64)
- **Toolchain:** Rust toolchain (`edition = "2024"`, `x86_64-pc-windows-msvc`)
- **Build Tools:** Visual Studio 2022 Build Tools (*Desktop development with C++*) + Windows SDK

### Commands

```powershell
# Build all release binaries
cargo build --release -p rf-app -p rf-dialog -p rf-elevate -p rf-launcher

# Run core, Windows, and app test suites
cargo test --profile fast -p rf-core -p rf-win -p rf-app --lib --tests
```

Compiled outputs are emitted to `target\release\`.

<img src=".github/assets/divider.svg" alt="" width="100%" />

## Installation

### Official Windows Installer (Recommended)

Run `CosmicFiles-Setup-2.0.0-x64.exe` to launch the setup wizard:

- Choose **Install for all users** (`Program Files`) or **Install for me only** (`%LOCALAPPDATA%\Programs`).
- Creates a Start Menu shortcut (and optional Desktop shortcut) and registers **App Paths** so `CosmicFiles.exe` can be launched from Run / terminal.
- Uninstall cleanly from **Windows Control Panel → Programs and Features** or **Settings → Apps → Installed apps** (automatically reverts shell, Open/Save dialog, and startup registrations, and asks whether to remove saved settings and cache).

To build the installer from source (requires [Inno Setup 6](https://jrsoftware.org/isinfo.php)):

```powershell
.\scripts\build-installer.ps1
```

The compiled installer is written to `dist\CosmicFiles-Setup-2.0.0-x64.exe`. Pass `-NoBuild` to reuse existing binaries in `target\release\`.

### Manual / Portable

1. Copy all 5 files from `target\release\` (`CosmicFiles.exe`, `directlook.exe`, `cosmicfiles_dialog.dll`, `cosmicfiles-elevated.exe`, `cosmicfiles-launcher.exe`) into a permanent folder such as `%LOCALAPPDATA%\CosmicFiles`.
2. Launch `CosmicFiles.exe`.
3. Open **Settings** inside **CosmicFiles** to toggle **Set as default file manager**, **Open/Save dialogs**, and **Start with Windows** as desired.

> [!NOTE]
> Upstream auto-update checks are disabled in this standalone build so local customizations remain intact.

<img src=".github/assets/divider.svg" alt="" width="100%" />

## License

Licensed under the **MIT License** — Copyright © 2026 [StephanHunt](https://github.com/StephanHunt). See [LICENSE](LICENSE) for full text.
