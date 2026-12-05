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

<br>

<div align="center">
  <a href="https://atlasnative.com"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/mark-dark.svg"><source media="(prefers-color-scheme: light)" srcset="docs/images/readme/mark-light.svg"><img src="docs/images/readme/mark-dark.svg" alt="Atlas" width="44" height="44"></picture></a>
  <br><br>
  <h3>The file manager<br>at the speed of thought.</h3>
  <p>Native, GPU-accelerated and local-first — built with Rust and GPUI for Windows and Linux.</p>
  <br>
  <p>
    <a href="https://apps.microsoft.com/detail/9MX95D1GDMR3">Microsoft Store</a>
    &nbsp;&nbsp;·&nbsp;&nbsp;
    <a href="#install">Linux</a>
    &nbsp;&nbsp;·&nbsp;&nbsp;
    <a href="https://atlasnative.com">Website</a>
    &nbsp;&nbsp;·&nbsp;&nbsp;
    <a href="https://atlasnative.com/benchmarks">Benchmarks</a>
    &nbsp;&nbsp;·&nbsp;&nbsp;
    <a href="https://discord.gg/aeAvQ27bgG">Discord</a>
  </p>
  <br>
  <a href="https://atlasnative.com"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/hero-dark.webp"><source media="(prefers-color-scheme: light)" srcset="docs/images/readme/hero-light.webp"><img src="docs/images/readme/hero-dark.webp" alt="Atlas file manager window" width="100%"></picture></a>
</div>

<br>

## Teaser

<div align="center">
  <a href="https://atlasnative.com/media/atlas-teaser.mp4"><img src="docs/images/readme/teaser.webp" alt="Atlas teaser video" width="100%"></a>
  <p><sub>Full 2:28 teaser with sound: <a href="https://atlasnative.com/media/atlas-teaser.mp4">1080p60 MP4</a> · <a href="https://atlasnative.com">atlasnative.com</a></sub></p>
</div>

<br>

## Performance

<p>Built on native OS primitives — <code>NtQueryDirectoryFile</code> kernel enumeration, O(1) virtualized GPU rendering, seek-penalty-aware parallel <code>CopyFile2</code>, and atomic NTFS metadata operations.</p>

<br>

<div align="center">
  <a href="https://atlasnative.com/benchmarks"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/stats-dark.svg"><source media="(prefers-color-scheme: light)" srcset="docs/images/readme/stats-light.svg"><img src="docs/images/readme/stats-dark.svg" alt="Atlas measured Windows 11 startup and Explorer comparison benchmarks" width="100%"></picture></a>
</div>

<br>

<details>
<summary>Methodology and raw numbers (Windows 11)</summary>

<br>

<p>Medians across 3–5 runs on <strong>Windows 11</strong> (<code>AMD Ryzen 7 5800X</code>, <code>NVIDIA GeForce RTX 3070</code>, local NVMe SSD, release-perf build). Results vary by hardware, storage media and antivirus configuration. Full report at <a href="https://atlasnative.com/benchmarks">atlasnative.com/benchmarks</a>.</p>

| Operation | Atlas | Windows Explorer | Speedup |
|---|---:|---:|---:|
| Warm window open (first render / full window) | **53 ms** / **97 ms** | — | ~100 ms end-to-end |
| Cold process launch (WARP fast-boot → GPU hot-swap) | **155 ms** | — | 161 ms with preview |
| Raw kernel enumeration (100,000 files, `NtQueryDirectoryFile`) | **37 ms** | — | — |
| Open & sort 100,000-file folder (full UI load) | **48 ms** | 5,000 ms+ | **100×+ faster** |
| Same-volume move (128 MiB NTFS metadata rename) | **0.45 ms** (`<1 ms`) | 12.6 ms | **28× faster** |
| Copy 2,000 × 4 KiB small files (parallel `CopyFile2`) | **356 ms** | 1,979 ms | **5.6× faster** |
| Fast permanent delete (2,000 files, parallel) | **119 ms** | 617 ms | **5.2× faster** |
| Copy 128 MiB single file (`3,360 MiB/s`) | **38 ms** | 67 ms | **1.8× faster** |

</details>

<br>

## Features

<table>
<tr>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/feat-views-dark.svg"><source media="(prefers-color-scheme: light)" srcset="docs/images/readme/feat-views-light.svg"><img src="docs/images/readme/feat-views-dark.svg" alt="Five views, per pane" width="100%"></picture>
<p><strong>Five views, per pane</strong><br>Switch between Grid, List, Details, Miller columns, and Tree. Each tab and split pane remembers its own layout.</p>
</td>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/feat-tabs-dark.svg"><source media="(prefers-color-scheme: light)" srcset="docs/images/readme/feat-tabs-light.svg"><img src="docs/images/readme/feat-tabs-dark.svg" alt="Tabs, splits & session restore" width="100%"></picture>
<p><strong>Tabs, splits & session restore</strong><br>Drag any tab into a horizontal or vertical split. Open tabs, split layouts, and folder paths are saved and restored automatically on relaunch (plus <kbd>Ctrl+Shift+T</kbd> to reopen closed tabs).</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/feat-search-dark.svg"><source media="(prefers-color-scheme: light)" srcset="docs/images/readme/feat-search-light.svg"><img src="docs/images/readme/feat-search-dark.svg" alt="Instant fuzzy search" width="100%"></picture>
<p><strong>Instant fuzzy search</strong><br>Background indexed search finds files across millions of paths in ~9 ms, alongside <kbd>Ctrl+K</kbd> folder jump and <kbd>Ctrl+Shift+P</kbd> command palette.</p>
</td>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/feat-convert-dark.svg"><source media="(prefers-color-scheme: light)" srcset="docs/images/readme/feat-convert-light.svg"><img src="docs/images/readme/feat-convert-dark.svg" alt="Offline format conversion" width="100%"></picture>
<p><strong>Offline format conversion</strong><br>Convert images, video, audio, and documents locally from the context menu without uploading files anywhere.</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/feat-menus-dark.svg"><source media="(prefers-color-scheme: light)" srcset="docs/images/readme/feat-menus-light.svg"><img src="docs/images/readme/feat-menus-dark.svg" alt="Searchable context menus" width="100%"></picture>
<p><strong>Searchable context menus</strong><br>Right-click any file and start typing to filter actions immediately, including native Windows shell extensions.</p>
</td>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/feat-archives-dark.svg"><source media="(prefers-color-scheme: light)" srcset="docs/images/readme/feat-archives-light.svg"><img src="docs/images/readme/feat-archives-dark.svg" alt="Archives as folders" width="100%"></picture>
<p><strong>Archives as folders</strong><br>Browse, search, and preview files inside ZIP, RAR, 7Z, TAR, and ISO archives without extracting first.</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/feat-preview-dark.svg"><source media="(prefers-color-scheme: light)" srcset="docs/images/readme/feat-preview-light.svg"><img src="docs/images/readme/feat-preview-dark.svg" alt="Quick Look & Drop Zone" width="100%"></picture>
<p><strong>Quick Look & Drop Zone</strong><br>Press <kbd>Space</kbd> to preview images, PDFs, Office files, media, and syntax-highlighted code. Park files in the Drop Zone while navigating elsewhere.</p>
</td>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/feat-network-dark.svg"><source media="(prefers-color-scheme: light)" srcset="docs/images/readme/feat-network-light.svg"><img src="docs/images/readme/feat-network-dark.svg" alt="Cloud, NAS, vault & cleanup" width="100%"></picture>
<p><strong>Cloud, NAS, vault & cleanup</strong><br>Mount Google Drive, OneDrive, Dropbox, SMB, SFTP, FTP, and WebDAV in one sidebar, lock private folders behind a password, and analyze or reclaim disk space.</p>
</td>
</tr>
</table>

<details>
<summary>Windows 11 screenshots (2560×1440)</summary>

<br>

<table>
  <tr>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-01-split.png" alt="Split panes and tabs" width="100%"></td>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-02-search.png" alt="Subfolder search with PDF preview" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-03-preview-img.png" alt="Image preview pane" width="100%"></td>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-04-convert.png" alt="Radial local format converter" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-05-palette.png" alt="Command palette" width="100%"></td>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-06-tree.png" alt="Tree view" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-07-archive.png" alt="Archive browsing" width="100%"></td>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-08-cloud.png" alt="Cloud and server connections" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-09-theme.png" alt="Light and dark themes" width="100%"></td>
    <td width="50%"><img src="docs/images/screenshots/atlas-store-10-settings.png" alt="Settings and Win+E integration" width="100%"></td>
  </tr>
</table>

</details>

<br>

## Install

### Windows 10 / 11

- **Microsoft Store (recommended):** [Get Atlas on the Microsoft Store](https://apps.microsoft.com/detail/9MX95D1GDMR3) — free, auto-updating, with opt-in <kbd>Win+E</kbd> integration that cleanly restores File Explorer on uninstall.

### Linux (`x86_64`)

Signed native repositories for APT, DNF, Pacman, and Zypper, plus AUR, AppImage, and Nix:

```bash
# Universal installer (APT · DNF · Pacman · Zypper)
curl -fsSL https://neondeex.github.io/atlas-filemanager/install-linux.sh | sudo bash
```

```bash
# Arch Linux (AUR)
paru -S atlas-filemanager-bin
```

- **AppImage & tarballs:** [GitHub Releases](https://github.com/neondeex/atlas-filemanager/releases/latest)
- **Signed repositories & GPG:** [neondeex.github.io/atlas-filemanager](https://neondeex.github.io/atlas-filemanager/)
- **Nix:** `flake.nix` is included at the repository root.

> **Platforms:** Windows 10/11 and Linux are available now; macOS is planned.
>
> **Free & open source:** Atlas is free to use with no account required. An optional one-time **Founding License** raises limits (panes, profiles, cloud connections, daily conversions, batch rename) and funds independent development — see [atlasnative.com/#pricing](https://atlasnative.com/#pricing).

<br>

## Keyboard Shortcuts

Every shortcut can be searched and remapped in Settings (<kbd>Ctrl+,</kbd>).

| Shortcut | Action |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | Command palette |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | Go to folder (fuzzy jump) |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Focus and select address bar |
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

**Requirements:** [Rust](https://rustup.rs/) (toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml), selected automatically by `cargo`).

- **Windows 10/11:** Visual Studio Build Tools (MSVC + Windows SDK).
- **Linux:** `clang`, `pkg-config`, Vulkan, X11/Wayland, OpenSSL, ALSA, Fontconfig, bzip2, lzma and `ffmpeg` dev packages (see [`.github/workflows/ci.yml`](.github/workflows/ci.yml)).

```bash
git clone https://github.com/neondeex/atlas-filemanager.git
cd atlas-filemanager

cargo run --release          # build and launch Atlas
cargo check --workspace      # type-check the workspace
cargo test --workspace       # run all tests
```

The first build compiles GPUI and takes a few minutes. Useful aliases live in [`.cargo/config.toml`](.cargo/config.toml). For opt-in Free edition limits, see [Build editions](docs/build-editions.md).

<br>

## Project Layout

| Path | Responsibility |
|---|---|
| `crates/atlas-model` | Shared data types, settings and application state |
| `crates/atlas-core` | File system, search, preview, local conversion, archives, cloud & network |
| `crates/atlas-ui` | GPUI desktop UI: views, overlays, drag & drop, themes and localization |
| `crates/atlas-win-space` | Windows disk-space analyzer and cleanup engine |
| `crates/atlas-search-service` | Background indexed search service |
| `extensions/` | First-party declarative and sidecar extensions (icons, thumbnails, Pandoc, Opus, cloud) |
| `vendor/` | Patched forks of GPUI and `gpui-component` (Apache-2.0) |
| `docs/` | Architecture guides, build editions and extension SDK docs |

See [ARCHITECTURE.md](ARCHITECTURE.md) for crate dependency rules and [docs/extensions.md](docs/extensions.md) to write an extension.

<br>

## Contributing

Bug reports, translations and pull requests are welcome.

- Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md) before opening a PR.
- Open an [issue](https://github.com/neondeex/atlas-filemanager/issues) to report bugs or propose changes.
- Join [Discord](https://discord.gg/aeAvQ27bgG) for discussion and roadmap feedback.
- For security disclosures, see [SECURITY.md](SECURITY.md).

## License

Atlas is licensed under the **[GNU AGPL v3.0 or later](LICENSE)**. Third-party components retain their own licenses; see [NOTICE](NOTICE) and [`legal/THIRD-PARTY-NOTICES.txt`](legal/THIRD-PARTY-NOTICES.txt).

The Atlas name and logo are not covered by the AGPL license.
