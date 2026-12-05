<p align="center">
  <b>English</b> ·
  <a href="docs/i18n/README.es.md">Español</a> ·
  <a href="docs/i18n/README.zh-CN.md">简体中文</a> ·
  <a href="docs/i18n/README.zh-TW.md">繁體中文</a> ·
  <a href="docs/i18n/README.ja.md">日本語</a> ·
  <a href="docs/i18n/README.ko.md">한국어</a> ·
  <a href="docs/i18n/README.de.md">Deutsch</a> ·
  <a href="docs/i18n/README.fr.md">Français</a> ·
  <a href="docs/i18n/README.pt-BR.md">Português (Brasil)</a> ·
  <a href="docs/i18n/README.ru.md">Русский</a>
</p>

<div align="center">

<a href="https://atlasnative.com">
  <img src="docs/images/readme/hero.png" alt="Atlas — Native, GPU-accelerated file manager built with Rust and GPUI" width="100%">
</a>

# Atlas

**The file manager at the speed of thought.**

A native, GPU-accelerated, local-first file manager for **Windows** and **Linux**. Built from scratch with **Rust** and **[GPUI](https://www.gpui.rs/)**.

<p>
  <a href="https://apps.microsoft.com/detail/9MX95D1GDMR3"><img src="https://img.shields.io/badge/Microsoft_Store-Windows_10_%7C_11-0078D4?style=for-the-badge&logo=microsoft&logoColor=white" alt="Get it on Microsoft Store"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/badge/Linux_Packages-APT_%C2%B7_DNF_%C2%B7_AUR_%C2%B7_AppImage-FF5A1F?style=for-the-badge&logo=linux&logoColor=white" alt="Download for Linux"></a>
  <a href="https://atlasnative.com"><img src="https://img.shields.io/badge/atlasnative.com-141416?style=for-the-badge&logo=googlechrome&logoColor=white" alt="Website"></a>
  <a href="https://discord.gg/aeAvQ27bgG"><img src="https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord"></a>
</p>

<p>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/github/v/release/neondeex/atlas-filemanager?style=flat-square&label=release&labelColor=141416&color=ff5a1f" alt="Latest release"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/stargazers"><img src="https://img.shields.io/github/stars/neondeex/atlas-filemanager?style=flat-square&labelColor=141416&color=ff9a5c" alt="GitHub stars"></a>
  <img src="https://img.shields.io/badge/Built_with-Rust_%2B_GPUI-141416?style=flat-square&logo=rust&logoColor=ff5a1f" alt="Built with Rust + GPUI">
  <img src="https://img.shields.io/badge/Platforms-Windows_%7C_Linux-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="Platforms: Windows and Linux">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-AGPL--3.0--or--later-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="License: AGPL-3.0-or-later"></a>
</p>

</div>

<br>

<table>
  <tr>
    <td width="33%" valign="top">
      <strong>GPU-Accelerated &amp; Instant</strong><br>
      Every pixel is drawn on the GPU with Rust and GPUI. Opens a 100,000-file folder in <strong>48 ms</strong>, launches in <strong>53 ms</strong> warm, and scrolls smoothly at your display's full refresh rate.
    </td>
    <td width="33%" valign="top">
      <strong>100% Local-First</strong><br>
      Your files never leave your PC. Convert images, video, audio and documents offline, browse archives without extracting, lock private folders, and mount cloud or NAS shares only when you ask.
    </td>
    <td width="33%" valign="top">
      <strong>Built for Power Users</strong><br>
      Five views chosen per pane, drag-to-split tabs with <strong>automatic session restore</strong>, <strong>9 ms</strong> indexed fuzzy search, searchable right-click menus, command palette, persistent drop zone, live themes and first-party extensions.
    </td>
  </tr>
</table>

<br>

## Official Teaser

<div align="center">
  <a href="https://atlasnative.com/media/atlas-teaser.mp4">
    <img src="docs/images/readme/teaser.webp" alt="Watch the Atlas official 2:28 teaser in 1080p60" width="100%">
  </a>
  <p>
    <sub>
      Click to stream the <strong>2:28 official teaser (1080p60)</strong> directly, or watch it in theater mode on <a href="https://atlasnative.com"><strong>atlasnative.com</strong></a>.
    </sub>
  </p>
</div>

<br>

## Performance & Benchmarks

Atlas is engineered around native OS primitives — `NtQueryDirectoryFile` kernel enumeration, O(1) virtualized rendering, seek-penalty-aware parallel `CopyFile2`, and atomic NTFS metadata operations.

<div align="center">
  <a href="https://atlasnative.com/benchmarks">
    <img src="docs/images/readme/benchmarks.png" alt="Atlas measured Windows 11 benchmarks vs Windows Explorer: 53 ms warm first render, 48 ms to open 100,000 files (100x+ faster), <1 ms same-volume move (28x faster), 356 ms to copy 2,000 small files (5.6x faster), 119 ms fast delete (5.2x faster)" width="100%">
  </a>
</div>

<details>
<summary><strong>Full benchmark breakdown &amp; test methodology (Windows 11)</strong></summary>

<br>

All numbers are medians across 3–5 runs on **Windows 11** (`AMD Ryzen 7 5800X`, `NVIDIA GeForce RTX 3070`, local NVMe SSD, release-perf build). Results vary by hardware, storage media and antivirus configuration. See the full report on [atlasnative.com/benchmarks](https://atlasnative.com/benchmarks).

| Operation | Atlas | Windows Explorer | Speedup |
|---|---:|---:|---:|
| **Warm window open** (first render / full window) | **53 ms** / **97 ms** | — | ~100 ms end-to-end |
| **Cold process launch** (WARP fast-boot → GPU hot-swap) | **155 ms** | — | 161 ms with preview open |
| **Raw kernel enumeration** (100,000 files, `NtQueryDirectoryFile`) | **37 ms** | — | — |
| **Open &amp; sort 100,000-file folder** (full UI load) | **48 ms** | 5,000 ms+ | **100×+ faster** |
| **Same-volume move** (128 MiB NTFS metadata rename) | **0.45 ms** (`<1 ms`) | 12.6 ms | **28× faster** |
| **Copy 2,000 × 4 KiB small files** (parallel `CopyFile2`) | **356 ms** | 1,979 ms | **5.6× faster** |
| **Fast permanent delete** (2,000 files, parallel) | **119 ms** | 617 ms | **5.2× faster** |
| **Copy 128 MiB single file** (`3,360 MiB/s`) | **38 ms** | 67 ms | **1.8× faster** |

</details>

<br>

## Features at a Glance

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/readme/3d-views.webp" alt="Five views: Grid, List, Details, Miller columns and Tree" width="100%">
      <p><strong>Five views, chosen per pane</strong><br>
      Switch effortlessly between <strong>Grid</strong>, <strong>List</strong>, <strong>Details</strong>, <strong>Miller columns</strong> and <strong>Tree</strong>. Every tab and split remembers its own layout.</p>
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/readme/3d-tabs.webp" alt="Tabs and drag-to-split panes" width="100%">
      <p><strong>Tabs, split panes &amp; session restore</strong><br>
      Drag any tab to split horizontally or vertically, drag and drop files across panes, and pick up right where you left off — open tabs and split layouts are <strong>automatically saved and restored</strong> across restarts (plus <kbd>Ctrl+Shift+T</kbd> to reopen closed tabs).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/readme/3d-search.webp" alt="Instant indexed fuzzy search in 9 ms" width="100%">
      <p><strong>Instant indexed fuzzy search</strong><br>
      A background search service finds files across millions of paths in milliseconds as you type — plus <kbd>Ctrl+K</kbd> folder jump and <kbd>Ctrl+Shift+P</kbd> command palette.</p>
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/readme/3d-preview.webp" alt="Instant Quick Look preview on Space" width="100%">
      <p><strong>Hit Space, preview anything</strong><br>
      Press <kbd>Space</kbd> for instant previews of images, video, audio, PDFs, Office documents, syntax-highlighted code and archives.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/readme/3d-archives.webp" alt="Browse ZIP, RAR, 7z, TAR and ISO archives like folders" width="100%">
      <p><strong>Open archives like folders</strong><br>
      Browse, search and preview files inside <strong>ZIP, RAR, 7z, TAR</strong> and <strong>ISO</strong> archives directly without extracting them first.</p>
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/readme/3d-storage.webp" alt="Visual disk space analyzer and safe cleanup" width="100%">
      <p><strong>Space, reclaimed</strong><br>
      See what fills every drive with an interactive visual analyzer and clean gigabytes of clutter safely in one pass.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/readme/3d-network.webp" alt="Cloud drives and network servers in one sidebar" width="100%">
      <p><strong>Every server, one sidebar</strong><br>
      Connect <strong>Google Drive, OneDrive, Dropbox</strong> and rclone providers alongside native <strong>SMB</strong> (<code>\\server\share</code>), <strong>SFTP, FTP</strong> and <strong>WebDAV</strong> — mounted like local disks.</p>
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/readme/3d-details.webp" alt="Color tags, password-locked folders and local conversion" width="100%">
      <p><strong>Tags, locks &amp; offline conversion</strong><br>
      Organize with color tags and profiles, protect sensitive directories behind a password, and convert media locally without uploading a single byte.</p>
    </td>
  </tr>
</table>

<div align="center">
  <img src="docs/images/readme/bento-extras.png" alt="Searchable context menus, radial format converter, live themes and drop zone" width="100%">
  <p><sub><strong>Searchable context menus</strong> (including native Windows shell actions), <strong>radial local converter</strong>, <strong>live Light &amp; Dark themes + VS Code icon packs</strong>, and a <strong>persistent Drop Zone</strong>.</sub></p>
</div>

<details>
<summary><strong>Explore real Windows 11 app screenshots (2560×1440)</strong></summary>

<br>

<table>
  <tr>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-01-split.png" alt="Split panes and tabs in Atlas" width="100%"></td>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-02-search.png" alt="Subfolder search with live PDF preview" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-03-preview-img.png" alt="Live image preview pane" width="100%"></td>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-04-convert.png" alt="Radial format picker for local conversion" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-05-palette.png" alt="Searchable command palette" width="100%"></td>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-06-tree.png" alt="Expandable Tree view" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-07-archive.png" alt="Browsing inside ZIP archives" width="100%"></td>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-08-cloud.png" alt="Adding SFTP, SMB, WebDAV and cloud drives" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-09-theme.png" alt="Live Light and Dark themes" width="100%"></td>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-10-settings.png" alt="Searchable settings with Win+E integration" width="100%"></td>
  </tr>
</table>

</details>

<br>

## Install

### Windows 10 / 11

- **Microsoft Store (recommended):** [Get Atlas on the Microsoft Store](https://apps.microsoft.com/detail/9MX95D1GDMR3) — free to install with automatic updates. Includes opt-in <kbd>Win+E</kbd> integration that restores File Explorer cleanly on uninstall.

### Linux (`x86_64`)

Signed native repositories for **APT, DNF, Pacman, Zypper**, plus **AUR**, **AppImage**, and **Nix**:

```bash
# Universal installer (APT · DNF · Pacman · Zypper)
curl -fsSL https://neondeex.github.io/atlas-filemanager/install-linux.sh | sudo bash
```

```bash
# Arch Linux (AUR)
paru -S atlas-filemanager-bin
```

- **AppImage &amp; Tarballs:** Download from [GitHub Releases](https://github.com/neondeex/atlas-filemanager/releases/latest)
- **Signed Repositories &amp; GPG:** [neondeex.github.io/atlas-filemanager](https://neondeex.github.io/atlas-filemanager/)
- **Nix:** A `flake.nix` is included in the repository root.

> **Platforms:** Windows 10/11 and Linux are available now; macOS is on the roadmap.
>
> **Free &amp; Open Source:** Atlas is free forever with no account required. An optional one-time **Founding License** unlocks higher limits (more panes, profiles, cloud connections, daily conversions and batch rename) and funds independent development — see [atlasnative.com/#pricing](https://atlasnative.com/#pricing).

<br>

## Keyboard Shortcuts

Every shortcut can be searched and remapped in Settings (<kbd>Ctrl+,</kbd>).

| Shortcut | Action |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | Command palette |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | Go to folder (fuzzy jump) |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Focus &amp; select address bar |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | New / close / reopen tab |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd>, <kbd>Ctrl</kbd>+<kbd>1</kbd>–<kbd>9</kbd> | Switch tabs |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | Split horizontally / vertically |
| <kbd>F6</kbd>, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>←</kbd><kbd>→</kbd><kbd>↑</kbd><kbd>↓</kbd> | Move focus between panes |
| <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> / <kbd>Alt</kbd>+<kbd>↑</kbd> | Back / forward / parent folder |
| <kbd>Ctrl</kbd>+<kbd>F</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Filter folder / search subfolders |
| <kbd>Space</kbd>, <kbd>Ctrl</kbd>+<kbd>I</kbd> | Quick Look preview / inspector |
| <kbd>F2</kbd> | Rename / batch rename |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | Undo / redo file operations |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> | Local format converter |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Settings |

<br>

## Build from Source

**Requirements:** [Rust](https://rustup.rs/) (the exact toolchain is pinned in [`rust-toolchain.toml`](rust-toolchain.toml) and selected automatically by `cargo`).

- **Windows 10/11:** Visual Studio Build Tools (MSVC + Windows SDK).
- **Linux:** `clang`, `pkg-config`, Vulkan, X11/Wayland, OpenSSL, ALSA, Fontconfig, bzip2, lzma and `ffmpeg` development packages (see [`.github/workflows/ci.yml`](.github/workflows/ci.yml) for the exact `apt` list).

```bash
git clone https://github.com/neondeex/atlas-filemanager.git
cd atlas-filemanager

cargo run --release          # build and launch Atlas
cargo check --workspace      # type-check the entire workspace
cargo test --workspace       # run all tests
```

The first build compiles GPUI and takes a few minutes. Useful aliases live in [`.cargo/config.toml`](.cargo/config.toml). To try the opt-in Free edition limits, see [Build editions](docs/build-editions.md).

<br>

## Project Layout

| Path | Responsibility |
|---|---|
| `crates/atlas-model` | Shared data types, settings and application state |
| `crates/atlas-core` | File system, search, preview, local conversion, archives, cloud &amp; network |
| `crates/atlas-ui` | GPUI desktop UI: views, overlays, drag &amp; drop, themes and localization |
| `crates/atlas-win-space` | Windows disk-space analyzer and cleanup engine |
| `crates/atlas-search-service` | Background indexed search service |
| `extensions/` | First-party declarative and sidecar extensions (icons, thumbnails, Pandoc, Opus, cloud) |
| `vendor/` | Patched forks of GPUI and `gpui-component` (Apache-2.0) |
| `docs/` | Architecture guides, build editions and extension SDK docs |

Read [ARCHITECTURE.md](ARCHITECTURE.md) for crate dependency rules and [docs/extensions.md](docs/extensions.md) to build your own extension.

<br>

## Contributing

Bug reports, ideas, translations and pull requests are always welcome.

- Read [CONTRIBUTING.md](CONTRIBUTING.md) and our [Code of Conduct](CODE_OF_CONDUCT.md) before opening a PR.
- Open an [issue](https://github.com/neondeex/atlas-filemanager/issues) to discuss larger features or report bugs.
- Join the [Discord](https://discord.gg/aeAvQ27bgG) to chat with the developers and vote on the roadmap.
- To report a security vulnerability privately, see [SECURITY.md](SECURITY.md).

## License

Atlas is licensed under the **[GNU AGPL v3.0 or later](LICENSE)**. Third-party components retain their own licenses; see [NOTICE](NOTICE) and [`legal/THIRD-PARTY-NOTICES.txt`](legal/THIRD-PARTY-NOTICES.txt).

The Atlas name and logo are not covered by the AGPL license.
