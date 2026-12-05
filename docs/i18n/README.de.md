<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <b>Deutsch</b> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a>
</p>

<div align="center">

<a href="https://atlasnative.com">
  <img src="../images/readme/hero.png" alt="Atlas — Nativer, GPU-beschleunigter Dateimanager auf Basis von Rust und GPUI" width="100%">
</a>

# Atlas

**Der Dateimanager in Gedankengeschwindigkeit.**

Ein nativer, GPU-beschleunigter Local-First-Dateimanager für **Windows** und **Linux**. Von Grund auf entwickelt mit **Rust** und **[GPUI](https://www.gpui.rs/)**.

<p>
  <a href="https://apps.microsoft.com/detail/9MX95D1GDMR3"><img src="https://img.shields.io/badge/Microsoft_Store-Windows_10_%7C_11-0078D4?style=for-the-badge&logo=microsoft&logoColor=white" alt="Im Microsoft Store herunterladen"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/badge/Linux_Pakete-APT_%C2%B7_DNF_%C2%B7_AUR_%C2%B7_AppImage-FF5A1F?style=for-the-badge&logo=linux&logoColor=white" alt="Für Linux herunterladen"></a>
  <a href="https://atlasnative.com"><img src="https://img.shields.io/badge/atlasnative.com-141416?style=for-the-badge&logo=googlechrome&logoColor=white" alt="Webseite"></a>
  <a href="https://discord.gg/aeAvQ27bgG"><img src="https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord"></a>
</p>

<p>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/github/v/release/neondeex/atlas-filemanager?style=flat-square&label=release&labelColor=141416&color=ff5a1f" alt="Neueste Version"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/stargazers"><img src="https://img.shields.io/github/stars/neondeex/atlas-filemanager?style=flat-square&labelColor=141416&color=ff9a5c" alt="GitHub Stars"></a>
  <img src="https://img.shields.io/badge/Built_with-Rust_%2B_GPUI-141416?style=flat-square&logo=rust&logoColor=ff5a1f" alt="Rust + GPUI">
  <img src="https://img.shields.io/badge/Plattformen-Windows_%7C_Linux-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="Plattformen: Windows und Linux">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/Lizenz-AGPL--3.0--or--later-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="AGPL-3.0-or-later"></a>
</p>

</div>

<br>

<table>
  <tr>
    <td width="33%" valign="top">
      <strong>GPU-beschleunigt &amp; verzögerungsfrei</strong><br>
      Jedes Pixel wird mit Rust und GPUI auf der GPU gerendert. Öffnet Ordner mit 100.000 Dateien in <strong>48 ms</strong>, startet warm in <strong>53 ms</strong> und scrollt flüssig mit voller Monitor-Bildwiederholrate.
    </td>
    <td width="33%" valign="top">
      <strong>100 % Local-First</strong><br>
      Ihre Dateien bleiben auf Ihrem Rechner. Konvertieren Sie Medien und Dokumente offline, durchsuchen Sie Archive ohne Entpacken, sperren Sie private Ordner und binden Sie Cloud oder NAS nur auf Wunsch ein.
    </td>
    <td width="33%" valign="top">
      <strong>Für Power-User gebaut</strong><br>
      Fünf Ansichten pro Bereich, Drag-to-Split-Tabs mit <strong>automatischer Wiederherstellung offener Tabs</strong>, indexierte Fuzzy-Suche in <strong>9 ms</strong>, durchsuchbare Kontextmenüs, Befehlspalette, Drop Zone, Live-Themes und offizielle Erweiterungen.
    </td>
  </tr>
</table>

<br>

## Offizieller Teaser

<div align="center">
  <a href="https://atlasnative.com/media/atlas-teaser.mp4">
    <img src="../images/readme/teaser.webp" alt="Offiziellen Atlas-Teaser (2:28, 1080p60) ansehen" width="100%">
  </a>
  <p>
    <sub>
      Klicken, um den <strong>offiziellen 2:28-Teaser (1080p60)</strong> direkt abzuspielen, oder im Kinomodus auf <a href="https://atlasnative.com"><strong>atlasnative.com</strong></a> ansehen.
    </sub>
  </p>
</div>

<br>

## Leistung & Benchmarks

Atlas setzt direkt auf native Betriebssystem-Schnittstellen — `NtQueryDirectoryFile`-Kernel-Aufzählung, O(1)-virtualisiertes Rendering, paralleles `CopyFile2` mit Seek-Penalty-Erkennung und atomare NTFS-Metadatenoperationen.

<div align="center">
  <a href="https://atlasnative.com/benchmarks">
    <img src="../images/readme/benchmarks.png" alt="Gemessene Windows-11-Benchmarks von Atlas im Vergleich zum Windows Explorer" width="100%">
  </a>
</div>

<details>
<summary><strong>Vollständige Benchmark-Ergebnisse &amp; Messmethodik (Windows 11)</strong></summary>

<br>

Alle Werte sind Mediane aus 3–5 Durchläufen unter **Windows 11** (`AMD Ryzen 7 5800X`, `NVIDIA GeForce RTX 3070`, lokale NVMe-SSD, `release-perf`-Build). Ergebnisse variieren je nach Hardware, Speichermedium und Antivirus-Konfiguration. Vollständiger Bericht unter [atlasnative.com/benchmarks](https://atlasnative.com/benchmarks).

| Vorgang | Atlas | Windows Explorer | Beschleunigung |
|---|---:|---:|---:|
| **Warmstart-Fensteröffnung** (erstes Frame / volles Fenster) | **53 ms** / **97 ms** | — | ~100 ms Ende-zu-Ende |
| **Kaltstart** (WARP Fast-Boot → GPU-Hot-Swap) | **155 ms** | — | 161 ms mit offener Vorschau |
| **Rohe Kernel-Enumeration** (100.000 Dateien, `NtQueryDirectoryFile`) | **37 ms** | — | — |
| **Ordner mit 100.000 Dateien öffnen &amp; sortieren** | **48 ms** | 5.000 ms+ | **100×+ schneller** |
| **Verschieben auf demselben Volume** (128 MiB NTFS-Rename) | **0,45 ms** (`<1 ms`) | 12,6 ms | **28× schneller** |
| **2.000 × 4 KiB kleine Dateien kopieren** (paralleles `CopyFile2`) | **356 ms** | 1.979 ms | **5,6× schneller** |
| **Schnelles permanentes Löschen** (2.000 Dateien parallel) | **119 ms** | 617 ms | **5,2× schneller** |
| **128-MiB-Einzeldatei kopieren** (`3.360 MiB/s`) | **38 ms** | 67 ms | **1,8× schneller** |

</details>

<br>

## Funktionen im Überblick

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-views.webp" alt="Fünf Ansichten: Raster, Liste, Details, Miller-Spalten und Baum" width="100%">
      <p><strong>Fünf Ansichten, pro Bereich wählbar</strong><br>
      Wechseln Sie nahtlos zwischen <strong>Raster</strong>, <strong>Liste</strong>, <strong>Details</strong>, <strong>Miller-Spalten</strong> und <strong>Baumansicht</strong>. Jeder Tab und Split merkt sich sein eigenes Layout.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-tabs.webp" alt="Tabs und geteilte Ansichten per Drag & Drop" width="100%">
      <p><strong>Tabs, Split-Bereiche &amp; Sitzungswiederherstellung</strong><br>
      Ziehen Sie einen beliebigen Tab zum horizontalen oder vertikalen Teilen und machen Sie genau dort weiter, wo Sie aufgehört haben — offene Tabs und geteilte Layouts werden beim Neustart <strong>automatisch gespeichert und wiederhergestellt</strong> (geschlossene Tabs per <kbd>Ctrl+Shift+T</kbd>).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-search.webp" alt="Indexierte Fuzzy-Suche in 9 ms" width="100%">
      <p><strong>Indexierte Fuzzy-Suche in Millisekunden</strong><br>
      Ein Hintergrund-Indexdienst findet Dateien über Millionen von Pfaden bereits beim Tippen — ergänzt durch Ordnersprung (<kbd>Ctrl+K</kbd>) und Befehlspalette (<kbd>Ctrl+Shift+P</kbd>).</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-preview.webp" alt="Sofortvorschau per Leertaste" width="100%">
      <p><strong>Leertaste drücken, alles ansehen</strong><br>
      Drücken Sie <kbd>Space</kbd> für sofortige Vorschauen von Bildern, Videos, Audio, PDFs, Office-Dokumenten, Code mit Syntaxhervorhebung und Archiven.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-archives.webp" alt="ZIP-, RAR-, 7z-, TAR- und ISO-Archive wie Ordner öffnen" width="100%">
      <p><strong>Archive wie normale Ordner öffnen</strong><br>
      Durchsuchen und betrachten Sie Inhalte von <strong>ZIP, RAR, 7z, TAR</strong> und <strong>ISO</strong> direkt — ganz ohne vorheriges Entpacken.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-storage.webp" alt="Visuelle Speicheranalyse und sichere Bereinigung" width="100%">
      <p><strong>Speicherplatz visuell zurückgewinnen</strong><br>
      Erkennen Sie mit dem interaktiven Speicheranalysator sofort, was jedes Laufwerk füllt, und räumen Sie Gigabyte sicher in einem Durchgang auf.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-network.webp" alt="Cloud-Speicher und Netzwerkserver in einer Seitenleiste" width="100%">
      <p><strong>Alle Server in einer Seitenleiste</strong><br>
      Verbinden Sie <strong>Google Drive, OneDrive, Dropbox</strong> und rclone-Anbieter zusammen mit nativem <strong>SMB</strong> (<code>\\server\share</code>), <strong>SFTP, FTP</strong> und <strong>WebDAV</strong> — eingebunden wie lokale Laufwerke.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-details.webp" alt="Farb-Tags, passwortgeschützte Ordner und lokale Konvertierung" width="100%">
      <p><strong>Tags, Schutz &amp; Offline-Konvertierung</strong><br>
      Organisieren Sie Dateien mit Farb-Tags und Profilen, sichern Sie vertrauliche Ordner mit Passwort und konvertieren Sie Formate lokal ohne Upload.</p>
    </td>
  </tr>
</table>

<div align="center">
  <img src="../images/readme/bento-extras.png" alt="Durchsuchbare Kontextmenüs, radialer Konverter, Live-Themes und Drop Zone" width="100%">
  <p><sub><strong>Durchsuchbare Kontextmenüs</strong> (inkl. nativem Windows-Shell-Menü), <strong>radialer lokaler Konverter</strong>, <strong>Live-Hell/Dunkel-Themes + VS-Code-Icon-Packs</strong> und eine <strong>persistente Drop Zone</strong>.</sub></p>
</div>

<details>
<summary><strong>Echte Windows-11-Screenshots ansehen (2560×1440)</strong></summary>

<br>

<table>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-01-split.png" alt="Geteilte Bereiche und Tabs" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-02-search.png" alt="Unterordnersuche mit PDF-Vorschau" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-03-preview-img.png" alt="Live-Bildvorschau" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-04-convert.png" alt="Radialer Formatkonverter" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-05-palette.png" alt="Durchsuchbare Befehlspalette" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-06-tree.png" alt="Baumansicht" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-07-archive.png" alt="ZIP-Archive durchsuchen" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-08-cloud.png" alt="SFTP, SMB, WebDAV und Cloud-Laufwerke" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-09-theme.png" alt="Live-Themes" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-10-settings.png" alt="Durchsuchbare Einstellungen &amp; Win+E" width="100%"></td>
  </tr>
</table>

</details>

<br>

## Installation

### Windows 10 / 11

- **Microsoft Store (empfohlen):** [Atlas im Microsoft Store herunterladen](https://apps.microsoft.com/detail/9MX95D1GDMR3) — kostenlos mit automatischen Updates. Optionale <kbd>Win+E</kbd>-Integration stellt den Windows Explorer bei Deinstallation sauber wieder her.

### Linux (`x86_64`)

Signierte native Repositories für **APT, DNF, Pacman, Zypper**, sowie **AUR**, **AppImage** und **Nix**:

```bash
# Universeller Installer (APT · DNF · Pacman · Zypper)
curl -fsSL https://neondeex.github.io/atlas-filemanager/install-linux.sh | sudo bash
```

```bash
# Arch Linux (AUR)
paru -S atlas-filemanager-bin
```

- **AppImage &amp; Pakete:** Download über [GitHub Releases](https://github.com/neondeex/atlas-filemanager/releases/latest)
- **Signierte Repositories &amp; GPG:** [neondeex.github.io/atlas-filemanager](https://neondeex.github.io/atlas-filemanager/)
- **Nix:** Eine `flake.nix` liegt im Stammverzeichnis.

> **Plattformen:** Windows 10/11 und Linux sind ab sofort verfügbar; macOS steht auf der Roadmap.
>
> **Kostenlos &amp; Open Source:** Atlas ist dauerhaft kostenlos und ohne Konto nutzbar. Eine optionale einmalige **Founding License** schaltet höhere Limits frei (mehr Bereiche, Profile, Cloud-Verbindungen, tägliche Konvertierungen und Stapel-Umbenennung) und unterstützt die unabhängige Entwicklung — siehe [atlasnative.com/#pricing](https://atlasnative.com/#pricing).

<br>

## Tastenkürzel

Alle Kürzel lassen sich in den Einstellungen (<kbd>Ctrl+,</kbd>) durchsuchen und frei belegen.

| Tastenkürzel | Aktion |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | Befehlspalette |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | Zu Ordner springen (Fuzzy-Suche) |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Adressleiste fokussieren &amp; markieren |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | Tab öffnen / schließen / wiederherstellen |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd>, <kbd>Ctrl</kbd>+<kbd>1</kbd>–<kbd>9</kbd> | Tab wechseln |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | Horizontal / vertikal teilen |
| <kbd>F6</kbd>, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>←</kbd><kbd>→</kbd><kbd>↑</kbd><kbd>↓</kbd> | Fokus zwischen Bereichen wechseln |
| <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> / <kbd>Alt</kbd>+<kbd>↑</kbd> | Zurück / vorwärts / übergeordneter Ordner |
| <kbd>Ctrl</kbd>+<kbd>F</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Ordner filtern / Unterordner durchsuchen |
| <kbd>Space</kbd>, <kbd>Ctrl</kbd>+<kbd>I</kbd> | Schnellvorschau / Inspektor |
| <kbd>F2</kbd> | Umbenennen / Stapel-Umbenennung |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | Dateiaktionen rückgängig / wiederholen |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> | Lokaler Formatkonverter |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Einstellungen |

<br>

## Aus dem Quellcode kompilieren

**Voraussetzungen:** [Rust](https://rustup.rs/) (die exakte Toolchain ist in [`rust-toolchain.toml`](../../rust-toolchain.toml) hinterlegt und wird von `cargo` automatisch gewählt).

- **Windows 10/11:** Visual Studio Build Tools (MSVC + Windows SDK).
- **Linux:** `clang`, `pkg-config`, Vulkan, X11/Wayland, OpenSSL, ALSA, Fontconfig, bzip2, lzma und `ffmpeg`-Entwicklungspakete (exakte `apt`-Liste in [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml)).

```bash
git clone https://github.com/neondeex/atlas-filemanager.git
cd atlas-filemanager

cargo run --release          # Atlas kompilieren und starten
cargo check --workspace      # gesamten Workspace prüfen
cargo test --workspace       # alle Tests ausführen
```

Der erste Build kompiliert GPUI und dauert einige Minuten. Nützliche Aliase stehen in [`.cargo/config.toml`](../../.cargo/config.toml). Zum Testen der optionalen Free-Limits siehe [Build editions](../build-editions.md).

<br>

## Projektstruktur

| Pfad | Aufgabe |
|---|---|
| `crates/atlas-model` | Gemeinsame Datentypen, Einstellungen und Anwendungszustand |
| `crates/atlas-core` | Dateisystem, Suche, Vorschau, Konvertierung, Archive, Cloud &amp; Netzwerk |
| `crates/atlas-ui` | GPUI-Desktop-Oberfläche: Ansichten, Overlays, Drag &amp; Drop, Themes, i18n |
| `crates/atlas-win-space` | Windows-Speicheranalyse- und Bereinigungs-Engine |
| `crates/atlas-search-service` | Hintergrund-Indexdienst für die Suche |
| `extensions/` | Offizielle deklarative und Sidecar-Erweiterungen |
| `vendor/` | Angepasste Forks von GPUI und `gpui-component` (Apache-2.0) |
| `docs/` | Architekturleitfäden, Build-Editionen und Erweiterungsdokumentation |

Lesen Sie [ARCHITECTURE.md](../../ARCHITECTURE.md) für Abhängigkeitsregeln und [docs/extensions.md](../extensions.md) zum Schreiben eigener Erweiterungen.

<br>

## Mitwirken

Fehlerberichte, Ideen, Übersetzungen und Pull Requests sind jederzeit willkommen.

- Bitte lesen Sie vor einem PR [CONTRIBUTING.md](../../CONTRIBUTING.md) und den [Verhaltenskodex](../../CODE_OF_CONDUCT.md).
- Eröffnen Sie ein [Issue](https://github.com/neondeex/atlas-filemanager/issues) für größere Änderungen oder Bugs.
- Treten Sie unserem [Discord](https://discord.gg/aeAvQ27bgG) bei, um mit dem Team zu sprechen und über die Roadmap abzustimmen.
- Sicherheitslücken melden Sie bitte privat gemäß [SECURITY.md](../../SECURITY.md).

## License

Atlas steht unter der **[GNU AGPL v3.0 oder neuer](../../LICENSE)**. Komponenten von Drittanbietern behalten ihre jeweiligen Lizenzen; siehe [NOTICE](../../NOTICE) und [`legal/THIRD-PARTY-NOTICES.txt`](../../legal/THIRD-PARTY-NOTICES.txt).

Name und Logo von Atlas sind nicht von der AGPL-Lizenz abgedeckt.
