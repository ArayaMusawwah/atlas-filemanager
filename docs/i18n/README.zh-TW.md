<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <b>繁體中文</b> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a>
</p>

<div align="center">

<a href="https://atlasnative.com">
  <img src="../images/readme/hero.png" alt="Atlas — 以 Rust 與 GPUI 打造的原生 GPU 加速檔案管理器" width="100%">
</a>

# Atlas

**快如思緒的檔案管理器。**

專為 **Windows** 與 **Linux** 打造的原生、GPU 加速、本機優先檔案管理器。使用 **Rust** 與 **[GPUI](https://www.gpui.rs/)** 從零構建。

<p>
  <a href="https://apps.microsoft.com/detail/9MX95D1GDMR3"><img src="https://img.shields.io/badge/Microsoft_Store-Windows_10_%7C_11-0078D4?style=for-the-badge&logo=microsoft&logoColor=white" alt="前往 Microsoft Store 下載"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/badge/Linux_套件-APT_%C2%B7_DNF_%C2%B7_AUR_%C2%B7_AppImage-FF5A1F?style=for-the-badge&logo=linux&logoColor=white" alt="下載 Linux 版本"></a>
  <a href="https://atlasnative.com"><img src="https://img.shields.io/badge/atlasnative.com-141416?style=for-the-badge&logo=googlechrome&logoColor=white" alt="官方網站"></a>
  <a href="https://discord.gg/aeAvQ27bgG"><img src="https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord 社群"></a>
</p>

<p>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/github/v/release/neondeex/atlas-filemanager?style=flat-square&label=release&labelColor=141416&color=ff5a1f" alt="最新版本"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/stargazers"><img src="https://img.shields.io/github/stars/neondeex/atlas-filemanager?style=flat-square&labelColor=141416&color=ff9a5c" alt="GitHub Stars"></a>
  <img src="https://img.shields.io/badge/技術架構-Rust_%2B_GPUI-141416?style=flat-square&logo=rust&logoColor=ff5a1f" alt="Rust + GPUI">
  <img src="https://img.shields.io/badge/支援平台-Windows_%7C_Linux-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="支援平台：Windows 與 Linux">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/授權條款-AGPL--3.0--or--later-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="AGPL-3.0-or-later"></a>
</p>

</div>

<br>

<table>
  <tr>
    <td width="33%" valign="top">
      <strong>GPU 加速，瞬間回應</strong><br>
      透過 Rust 與 GPUI 由 GPU 繪製每一像素。開啟包含 100,000 個檔案的資料夾僅需 <strong>48 ms</strong>，熱啟動 <strong>53 ms</strong>，在高更新率螢幕上流暢捲動。
    </td>
    <td width="33%" valign="top">
      <strong>100% 本機優先</strong><br>
      檔案始終留在您的電腦上。離線轉換圖片、影片、音訊與文件，免解壓瀏覽壓縮檔，以密碼鎖定私密資料夾，並依需求掛載雲端硬碟或 NAS。
    </td>
    <td width="33%" valign="top">
      <strong>為專業效率而生</strong><br>
      每個分割窗格獨立選擇五種檢視、拖曳分頁立即分割並支援<strong>自動還原開啟中的分頁與工作階段</strong>、<strong>9 ms</strong> 索引模糊搜尋、可搜尋右鍵選單、命令面板、Drop Zone、即時主題與官方擴充功能。
    </td>
  </tr>
</table>

<br>

## 官方預告片

<div align="center">
  <a href="https://atlasnative.com/media/atlas-teaser.mp4">
    <img src="../images/readme/teaser.webp" alt="觀看 Atlas 2:28 1080p60 官方預告片" width="100%">
  </a>
  <p>
    <sub>
      點擊直接串流播放 <strong>2:28 官方預告片（1080p60）</strong>，或前往 <a href="https://atlasnative.com"><strong>atlasnative.com</strong></a> 劇院模式觀看。
    </sub>
  </p>
</div>

<br>

## 效能與實測基準

Atlas 深度運用作業系統原生底層機制——`NtQueryDirectoryFile` 核心列舉、O(1) 虛擬化渲染、磁碟尋道感知平行 `CopyFile2` 複製，以及原子化 NTFS 中繼資料操作。

<div align="center">
  <a href="https://atlasnative.com/benchmarks">
    <img src="../images/readme/benchmarks.png" alt="Atlas 與 Windows 檔案總管在 Windows 11 上的效能基準比較" width="100%">
  </a>
</div>

<details>
<summary><strong>完整基準數據與測試方法（Windows 11）</strong></summary>

<br>

所有數據均為 **Windows 11**（`AMD Ryzen 7 5800X`、`NVIDIA GeForce RTX 3070`、本機 NVMe SSD、`release-perf` 建置）上 3–5 次測試的中位數。實際數據會依硬體、儲存裝置與防毒軟體而異。完整報告請見 [atlasnative.com/benchmarks](https://atlasnative.com/benchmarks)。

| 測試項目 | Atlas | Windows 檔案總管 | 效能倍率 |
|---|---:|---:|---:|
| **熱啟動開啟視窗**（首幀繪製 / 完整視窗） | **53 ms** / **97 ms** | — | 端到端約 100 ms |
| **冷啟動程序**（WARP 快速啟動 → GPU 熱切換） | **155 ms** | — | 開啟預覽面板為 161 ms |
| **核心原始列舉**（100,000 個檔案，`NtQueryDirectoryFile`） | **37 ms** | — | — |
| **開啟並排序 100,000 個檔案的資料夾**（完整 UI 載入） | **48 ms** | 5,000 ms+ | **快 100×+** |
| **同磁碟區移動**（128 MiB NTFS 中繼資料重新命名） | **0.45 ms** (`<1 ms`) | 12.6 ms | **快 28×** |
| **複製 2,000 × 4 KiB 小檔案**（平行 `CopyFile2`） | **356 ms** | 1,979 ms | **快 5.6×** |
| **快速永久刪除**（2,000 個檔案平行刪除） | **119 ms** | 617 ms | **快 5.2×** |
| **複製 128 MiB 單一檔案**（`3,360 MiB/s`） | **38 ms** | 67 ms | **快 1.8×** |

</details>

<br>

## 核心功能一覽

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-views.webp" alt="五種檢視：格線、清單、詳細資料、Miller 欄與樹狀檢視" width="100%">
      <p><strong>五種檢視，依窗格獨立設定</strong><br>
      自由切換<strong>格線</strong>、<strong>清單</strong>、<strong>詳細資料</strong>、<strong>Miller 分欄</strong>與<strong>樹狀檢視</strong>，每個分頁與分割窗格皆保留獨立版面。</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-tabs.webp" alt="分頁與拖曳分割窗格" width="100%">
      <p><strong>分頁、拖曳分割與自動還原工作階段</strong><br>
      拖曳任意分頁即可水平或垂直分割、跨窗格拖放檔案，重新啟動後<strong>自動儲存並還原所有開啟中的分頁與分割版面</strong>，並可用 <kbd>Ctrl+Shift+T</kbd> 重新開啟已關閉分頁。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-search.webp" alt="9 毫秒索引模糊搜尋" width="100%">
      <p><strong>毫秒級索引模糊搜尋</strong><br>
      背景索引服務於數百萬條路徑中隨打即搜，搭配 <kbd>Ctrl+K</kbd> 快速跳轉資料夾與 <kbd>Ctrl+Shift+P</kbd> 命令面板。</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-preview.webp" alt="按空白鍵即時預覽" width="100%">
      <p><strong>按下空白鍵，即刻預覽</strong><br>
      按 <kbd>Space</kbd> 瞬間預覽圖片、影片、音訊、PDF、Office 文件、語法高亮程式碼及壓縮檔。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-archives.webp" alt="像資料夾一樣瀏覽壓縮檔" width="100%">
      <p><strong>像資料夾一樣開啟壓縮檔</strong><br>
      無需解壓縮，直接瀏覽、搜尋與預覽 <strong>ZIP、RAR、7z、TAR</strong> 與 <strong>ISO</strong> 內的檔案。</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-storage.webp" alt="視覺化磁碟空間分析與清理" width="100%">
      <p><strong>視覺化釋放磁碟空間</strong><br>
      透過互動式空間分析一眼看清佔用磁碟的來源，一次安全清理數 GB 空間。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-network.webp" alt="單一側邊欄管理雲端與伺服器" width="100%">
      <p><strong>所有伺服器，盡在側邊欄</strong><br>
      連接 <strong>Google Drive、OneDrive、Dropbox</strong> 等 rclone 服務，以及原生 <strong>SMB</strong>（<code>\\server\share</code>）、<strong>SFTP、FTP</strong> 與 <strong>WebDAV</strong>，如同本機磁碟般操作。</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-details.webp" alt="顏色標籤、加密資料夾與離線格式轉換" width="100%">
      <p><strong>標籤、加密鎖與離線轉換</strong><br>
      支援顏色標籤與設定檔、密碼鎖定私密資料夾，以及全程於本機執行的檔案格式轉換。</p>
    </td>
  </tr>
</table>

<div align="center">
  <img src="../images/readme/bento-extras.png" alt="可搜尋右鍵選單、徑向本機轉換器、即時主題與 Drop Zone" width="100%">
  <p><sub><strong>可搜尋右鍵選單</strong>（整合原生 Windows Shell 動作）、<strong>徑向本機格式轉換器</strong>、<strong>即時淺色/深色主題 + VS Code 圖示包</strong>，以及<strong>常駐 Drop Zone 暫存區</strong>。</sub></p>
</div>

<details>
<summary><strong>瀏覽 Windows 11 實機高解析度截圖（2560×1440）</strong></summary>

<br>

<table>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-01-split.png" alt="分割窗格與分頁" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-02-search.png" alt="子資料夾搜尋與 PDF 即時預覽" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-03-preview-img.png" alt="圖片即時預覽窗格" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-04-convert.png" alt="徑向格式選擇器" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-05-palette.png" alt="可搜尋命令面板" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-06-tree.png" alt="可展開樹狀檢視" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-07-archive.png" alt="瀏覽 ZIP 壓縮檔" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-08-cloud.png" alt="新增 SFTP、SMB、WebDAV 與雲端硬碟" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-09-theme.png" alt="即時切換淺色與深色主題" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-10-settings.png" alt="可搜尋設定與 Win+E 整合" width="100%"></td>
  </tr>
</table>

</details>

<br>

## 安裝方式

### Windows 10 / 11

- **Microsoft Store（推薦）：** [前往 Microsoft Store 下載 Atlas](https://apps.microsoft.com/detail/9MX95D1GDMR3) — 免費安裝並自動更新。提供可選 <kbd>Win+E</kbd> 整合，解除安裝時自動還原 Windows 檔案總管。

### Linux (`x86_64`)

提供經簽署的 **APT、DNF、Pacman、Zypper** 原生套件庫，並支援 **AUR**、**AppImage** 與 **Nix**：

```bash
# 通用安裝腳本（APT · DNF · Pacman · Zypper）
curl -fsSL https://neondeex.github.io/atlas-filemanager/install-linux.sh | sudo bash
```

```bash
# Arch Linux (AUR)
paru -S atlas-filemanager-bin
```

- **AppImage 與壓縮檔：** 前往 [GitHub Releases](https://github.com/neondeex/atlas-filemanager/releases/latest) 下載
- **簽署套件庫與 GPG：** [neondeex.github.io/atlas-filemanager](https://neondeex.github.io/atlas-filemanager/)
- **Nix：** 專案根目錄已包含 `flake.nix`。

> **支援平台：** 現已推出 Windows 10/11 與 Linux 版本；macOS 正在規劃中。
>
> **免費且開源：** Atlas 永久免費且不需帳號。選購的一次性 **Founding License** 可解鎖更高上限（更多分割窗格、設定檔、雲端連線、每日轉換次數與批次重新命名）並支持獨立開發，詳見 [atlasnative.com/#pricing](https://atlasnative.com/#pricing)。

<br>

## 鍵盤快捷鍵

所有快捷鍵皆可在設定（<kbd>Ctrl+,</kbd>）中搜尋並重新指定。

| 快捷鍵 | 功能 |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | 命令面板 |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | 模糊跳轉至資料夾 |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | 聚焦並選取網址列 |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | 新增 / 關閉 / 重新開啟分頁 |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd>, <kbd>Ctrl</kbd>+<kbd>1</kbd>–<kbd>9</kbd> | 切換分頁 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | 水平 / 垂直分割窗格 |
| <kbd>F6</kbd>, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>←</kbd><kbd>→</kbd><kbd>↑</kbd><kbd>↓</kbd> | 切換窗格焦點 |
| <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> / <kbd>Alt</kbd>+<kbd>↑</kbd> | 上一頁 / 下一頁 / 上一層資料夾 |
| <kbd>Ctrl</kbd>+<kbd>F</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | 篩選目錄 / 搜尋子資料夾 |
| <kbd>Space</kbd>, <kbd>Ctrl</kbd>+<kbd>I</kbd> | 快速預覽 / 檢閱器 |
| <kbd>F2</kbd> | 重新命名 / 批次重新命名 |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | 復原 / 重做檔案操作 |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> | 本機格式轉換器 |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | 開啟設定 |

<br>

## 從原始碼建置

**系統需求：** [Rust](https://rustup.rs/)（確切工具鏈版本鎖定於 [`rust-toolchain.toml`](../../rust-toolchain.toml)，`cargo` 會自動選用）。

- **Windows 10/11：** Visual Studio Build Tools（MSVC + Windows SDK）。
- **Linux：** `clang`、`pkg-config`、Vulkan、X11/Wayland、OpenSSL、ALSA、Fontconfig、bzip2、lzma 與 `ffmpeg` 開發套件（完整 `apt` 清單請參考 [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml)）。

```bash
git clone https://github.com/neondeex/atlas-filemanager.git
cd atlas-filemanager

cargo run --release          # 編譯並啟動 Atlas
cargo check --workspace      # 檢查整個工作區型別
cargo test --workspace       # 執行所有測試
```

首次編譯會建置 GPUI，需數分鐘時間。實用別名位於 [`.cargo/config.toml`](../../.cargo/config.toml)。欲測試選用免費版限制，請參閱 [建置版本指南](../build-editions.md)。

<br>

## 專案結構

| 路徑 | 職責 |
|---|---|
| `crates/atlas-model` | 共用資料型別、設定與應用狀態 |
| `crates/atlas-core` | 檔案系統、搜尋、預覽、本機轉換、壓縮檔、雲端與網路 |
| `crates/atlas-ui` | GPUI 桌面介面：檢視、浮層、拖放、主題與多語系 |
| `crates/atlas-win-space` | Windows 磁碟空間分析與清理引擎 |
| `crates/atlas-search-service` | 背景索引搜尋服務 |
| `extensions/` | 官方宣告式與 Sidecar 擴充功能（圖示、縮圖、Pandoc、Opus、雲端） |
| `vendor/` | GPUI 與 `gpui-component` 的客製分支（Apache-2.0） |
| `docs/` | 架構指南、建置版本與擴充開發文件 |

請閱讀 [ARCHITECTURE.md](../../ARCHITECTURE.md) 了解模組相依規範，以及 [docs/extensions.md](../extensions.md) 開發專屬擴充功能。

<br>

## 參與貢獻

歡迎回報錯誤、提出想法、貢獻翻譯與提交 Pull Request。

- 開啟 PR 前請先閱讀 [CONTRIBUTING.md](../../CONTRIBUTING.md) 與[行為準則](../../CODE_OF_CONDUCT.md)。
- 大型功能變更或問題回報，請先開啟 [Issue](https://github.com/neondeex/atlas-filemanager/issues)。
- 加入 [Discord](https://discord.gg/aeAvQ27bgG) 與開發團隊交流並為開發藍圖投票。
- 私密回報資安漏洞請參閱 [SECURITY.md](../../SECURITY.md)。

## License

Atlas 依據 **[GNU AGPL v3.0 或更新版本](../../LICENSE)** 授權。第三方元件保有其各自授權，詳見 [NOTICE](../../NOTICE) 與 [`legal/THIRD-PARTY-NOTICES.txt`](../../legal/THIRD-PARTY-NOTICES.txt)。

Atlas 名稱與標誌不受 AGPL 授權涵蓋。
