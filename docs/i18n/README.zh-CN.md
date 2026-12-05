<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <b>简体中文</b> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a>
</p>

<div align="center">

<a href="https://atlasnative.com">
  <img src="../images/readme/hero.png" alt="Atlas — 基于 Rust 和 GPUI 构建的原生 GPU 加速文件管理器" width="100%">
</a>

# Atlas

**快如思绪的文件管理器。**

面向 **Windows** 与 **Linux** 的原生、GPU 加速、本地优先文件管理器。使用 **Rust** 与 **[GPUI](https://www.gpui.rs/)** 从零构建。

<p>
  <a href="https://apps.microsoft.com/detail/9MX95D1GDMR3"><img src="https://img.shields.io/badge/Microsoft_Store-Windows_10_%7C_11-0078D4?style=for-the-badge&logo=microsoft&logoColor=white" alt="Microsoft Store 下载"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/badge/Linux_安装包-APT_%C2%B7_DNF_%C2%B7_AUR_%C2%B7_AppImage-FF5A1F?style=for-the-badge&logo=linux&logoColor=white" alt="下载 Linux 版"></a>
  <a href="https://atlasnative.com"><img src="https://img.shields.io/badge/atlasnative.com-141416?style=for-the-badge&logo=googlechrome&logoColor=white" alt="官方网站"></a>
  <a href="https://discord.gg/aeAvQ27bgG"><img src="https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord 社区"></a>
</p>

<p>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/github/v/release/neondeex/atlas-filemanager?style=flat-square&label=release&labelColor=141416&color=ff5a1f" alt="最新版本"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/stargazers"><img src="https://img.shields.io/github/stars/neondeex/atlas-filemanager?style=flat-square&labelColor=141416&color=ff9a5c" alt="GitHub Stars"></a>
  <img src="https://img.shields.io/badge/技术栈-Rust_%2B_GPUI-141416?style=flat-square&logo=rust&logoColor=ff5a1f" alt="Rust + GPUI">
  <img src="https://img.shields.io/badge/支持平台-Windows_%7C_Linux-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="支持平台：Windows 与 Linux">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/许可证-AGPL--3.0--or--later-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="AGPL-3.0-or-later 许可证"></a>
</p>

</div>

<br>

<table>
  <tr>
    <td width="33%" valign="top">
      <strong>GPU 加速，瞬时响应</strong><br>
      借助 Rust 与 GPUI，每一帧像素均由 GPU 直接绘制。打开包含 100,000 个文件的目录仅需 <strong>48 ms</strong>，热启动仅 <strong>53 ms</strong>，在高刷新率显示器上依然丝滑流畅。
    </td>
    <td width="33%" valign="top">
      <strong>100% 本地优先</strong><br>
      您的文件始终留在本地。离线转换图片、视频、音频和文档，免解压浏览压缩包，密码锁定私密文件夹，并按需挂载云盘或 NAS。
    </td>
    <td width="33%" valign="top">
      <strong>为效率用户而生</strong><br>
      每个分屏独立切换五种视图、拖拽标签即分屏并支持<strong>自动恢复已打开的标签页与会话</strong>、<strong>9 ms</strong> 索引模糊搜索、可搜索右键菜单、命令面板、持久暂存区、实时主题与官方扩展系统。
    </td>
  </tr>
</table>

<br>

## 官方宣传片

<div align="center">
  <a href="https://atlasnative.com/media/atlas-teaser.mp4">
    <img src="../images/readme/teaser.webp" alt="观看 Atlas 2:28 1080p60 官方宣传片" width="100%">
  </a>
  <p>
    <sub>
      点击直接播放 <strong>2:28 官方宣传片（1080p60）</strong>，或前往 <a href="https://atlasnative.com"><strong>atlasnative.com</strong></a> 剧场模式观看。
    </sub>
  </p>
</div>

<br>

## 性能与实测基准

Atlas 围绕操作系统底层原语打造——`NtQueryDirectoryFile` 内核枚举、O(1) 虚拟化渲染、磁盘寻道感知并行 `CopyFile2` 复制，以及原子化 NTFS 元数据操作。

<div align="center">
  <a href="https://atlasnative.com/benchmarks">
    <img src="../images/readme/benchmarks.png" alt="Atlas 与 Windows 资源管理器在 Windows 11 上的实测性能对比" width="100%">
  </a>
</div>

<details>
<summary><strong>完整基准测试数据与测试环境（Windows 11）</strong></summary>

<br>

以下均为 **Windows 11**（`AMD Ryzen 7 5800X`、`NVIDIA GeForce RTX 3070`、本地 NVMe SSD、`release-perf` 构建）上 3–5 次运行的中位数结果。具体表现因硬件、存储介质及杀毒软件而异。完整报告请查看 [atlasnative.com/benchmarks](https://atlasnative.com/benchmarks)。

| 测试项目 | Atlas | Windows 资源管理器 | 速度提升 |
|---|---:|---:|---:|
| **热启动打开窗口**（首帧渲染 / 完整窗口） | **53 ms** / **97 ms** | — | 端到端约 100 ms |
| **冷启动进程**（WARP 快速启动 → 硬件 GPU 热切换） | **155 ms** | — | 开启预览面板为 161 ms |
| **内核原始枚举**（100,000 个文件，`NtQueryDirectoryFile`） | **37 ms** | — | — |
| **打开并排序 100,000 个文件的文件夹**（完整 UI 加载） | **48 ms** | 5,000 ms+ | **快 100×+** |
| **同卷移动**（128 MiB NTFS 元数据重命名） | **0.45 ms** (`<1 ms`) | 12.6 ms | **快 28×** |
| **复制 2,000 × 4 KiB 小文件**（并行 `CopyFile2`） | **356 ms** | 1,979 ms | **快 5.6×** |
| **快速永久删除**（2,000 个文件并行删除） | **119 ms** | 617 ms | **快 5.2×** |
| **复制 128 MiB 单文件**（`3,360 MiB/s`） | **38 ms** | 67 ms | **快 1.8×** |

</details>

<br>

## 核心特性一览

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-views.webp" alt="五种视图：网格、列表、详细信息、Miller 分栏与树形视图" width="100%">
      <p><strong>五种视图，按面板自由切换</strong><br>
      在<strong>网格</strong>、<strong>列表</strong>、<strong>详细信息</strong>、<strong>Miller 分栏</strong>与<strong>树形视图</strong>间自由切换，每个标签页和分屏均独立记忆布局。</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-tabs.webp" alt="标签页与拖拽分屏" width="100%">
      <p><strong>标签页、拖拽分屏与会话自动恢复</strong><br>
      拖拽任意标签页即可横向或纵向分屏、跨分屏拖放文件，重启后<strong>自动保存并恢复所有已打开的标签页与分屏布局</strong>，同时支持 <kbd>Ctrl+Shift+T</kbd> 一键恢复关闭的标签页。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-search.webp" alt="9 毫秒索引模糊搜索" width="100%">
      <p><strong>毫秒级索引模糊搜索</strong><br>
      后台搜索服务支持在数百万文件路径中边输入边匹配，同时配备 <kbd>Ctrl+K</kbd> 文件夹快速跳转与 <kbd>Ctrl+Shift+P</kbd> 命令面板。</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-preview.webp" alt="按空格键即时预览" width="100%">
      <p><strong>按下空格，即刻预览</strong><br>
      按 <kbd>Space</kbd> 秒开预览图片、视频、音频、PDF、Office 文档、语法高亮代码及压缩包内容。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-archives.webp" alt="像文件夹一样直接打开压缩包" width="100%">
      <p><strong>像文件夹一样打开压缩包</strong><br>
      无需解压，直接在 <strong>ZIP、RAR、7z、TAR</strong> 和 <strong>ISO</strong> 压缩包中浏览、搜索并预览文件。</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-storage.webp" alt="可视化磁盘空间分析与安全清理" width="100%">
      <p><strong>可视化释放磁盘空间</strong><br>
      直观洞察占用每块磁盘的大文件与目录，一站式安全清理数 GB 冗余空间。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-network.webp" alt="侧边栏统一管理云盘与网络服务器" width="100%">
      <p><strong>云盘与服务器，尽在侧边栏</strong><br>
      在同一个侧边栏中接入 <strong>Google Drive、OneDrive、Dropbox</strong> 等 rclone 网盘，以及原生 <strong>SMB</strong>（<code>\\server\share</code>）、<strong>SFTP、FTP</strong> 和 <strong>WebDAV</strong>，像本地磁盘一样使用。</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-details.webp" alt="颜色标签、密码加密文件夹与本地格式转换" width="100%">
      <p><strong>标签、加密锁与离线格式转换</strong><br>
      支持颜色标签与多配置文件、密码保护私密文件夹，以及不上传任何字节的本地多媒体与文档格式转换。</p>
    </td>
  </tr>
</table>

<div align="center">
  <img src="../images/readme/bento-extras.png" alt="可搜索右键菜单、径向本地转换器、实时主题与 Drop Zone" width="100%">
  <p><sub><strong>可搜索右键菜单</strong>（融合原生 Windows Shell 菜单）、<strong>径向本地格式转换器</strong>、<strong>实时浅色/深色主题 + VS Code 图标包</strong>，以及<strong>持久 Drop Zone 暂存区</strong>。</sub></p>
</div>

<details>
<summary><strong>查看 Windows 11 实机高清截图（2560×1440）</strong></summary>

<br>

<table>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-01-split.png" alt="分屏与标签页" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-02-search.png" alt="子文件夹搜索与 PDF 实时预览" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-03-preview-img.png" alt="图片实时预览面板" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-04-convert.png" alt="径向格式选择器本地转换" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-05-palette.png" alt="可搜索命令面板" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-06-tree.png" alt="可展开树形视图" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-07-archive.png" alt="直接浏览 ZIP 压缩包" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-08-cloud.png" alt="添加 SFTP、SMB、WebDAV 与云盘" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-09-theme.png" alt="实时切换浅色与深色主题" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-10-settings.png" alt="可搜索设置与 Win+E 集成" width="100%"></td>
  </tr>
</table>

</details>

<br>

## 安装方式

### Windows 10 / 11

- **Microsoft Store（推荐）：** [在 Microsoft Store 获取 Atlas](https://apps.microsoft.com/detail/9MX95D1GDMR3) — 免费安装并自动更新。支持可选的 <kbd>Win+E</kbd> 替换集成，卸载时自动无痕恢复系统资源管理器。

### Linux (`x86_64`)

提供已签名的 **APT、DNF、Pacman、Zypper** 原生软件源，以及 **AUR**、**AppImage** 和 **Nix**：

```bash
# 通用安装脚本（APT · DNF · Pacman · Zypper）
curl -fsSL https://neondeex.github.io/atlas-filemanager/install-linux.sh | sudo bash
```

```bash
# Arch Linux (AUR)
paru -S atlas-filemanager-bin
```

- **AppImage 与压缩包：** 从 [GitHub Releases](https://github.com/neondeex/atlas-filemanager/releases/latest) 下载
- **签名软件源与 GPG 密钥：** [neondeex.github.io/atlas-filemanager](https://neondeex.github.io/atlas-filemanager/)
- **Nix：** 仓库根目录已内置 `flake.nix`。

> **平台支持：** 现已支持 Windows 10/11 与 Linux；macOS 已列入开发路线图。
>
> **免费且开源：** Atlas 永久免费使用，无需注册账号。可选的一次性买断 **Founding License** 可解锁更高上限（更多分屏、配置文件、云连接、每日转换次数及批量重命名），并支持独立开发——详见 [atlasnative.com/#pricing](https://atlasnative.com/#pricing)。

<br>

## 常用快捷键

所有快捷键均可在设置（<kbd>Ctrl+,</kbd>）中搜索和自定义。

| 快捷键 | 功能 |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | 命令面板 |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | 模糊跳转到文件夹 |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | 聚焦并选中地址栏 |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | 新建 / 关闭 / 重新打开标签页 |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd>, <kbd>Ctrl</kbd>+<kbd>1</kbd>–<kbd>9</kbd> | 切换标签页 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | 横向 / 纵向分屏 |
| <kbd>F6</kbd>, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>←</kbd><kbd>→</kbd><kbd>↑</kbd><kbd>↓</kbd> | 在分屏间移动焦点 |
| <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> / <kbd>Alt</kbd>+<kbd>↑</kbd> | 后退 / 前进 / 返回上级目录 |
| <kbd>Ctrl</kbd>+<kbd>F</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | 当前目录筛选 / 子目录搜索 |
| <kbd>Space</kbd>, <kbd>Ctrl</kbd>+<kbd>I</kbd> | 快速预览 / 属性检查器 |
| <kbd>F2</kbd> | 重命名 / 批量重命名 |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | 撤销 / 重做文件操作 |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> | 本地格式转换 |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | 打开设置 |

<br>

## 从源码构建

**环境要求：** [Rust](https://rustup.rs/)（具体工具链版本已在 [`rust-toolchain.toml`](../../rust-toolchain.toml) 中锁定，`cargo` 会自动匹配）。

- **Windows 10/11：** Visual Studio Build Tools（MSVC + Windows SDK）。
- **Linux：** `clang`、`pkg-config`、Vulkan、X11/Wayland、OpenSSL、ALSA、Fontconfig、bzip2、lzma 及 `ffmpeg` 开发包（完整 `apt` 依赖列表见 [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml)）。

```bash
git clone https://github.com/neondeex/atlas-filemanager.git
cd atlas-filemanager

cargo run --release          # 编译并运行 Atlas
cargo check --workspace      # 检查整个工作区的类型
cargo test --workspace       # 运行所有测试
```

首次构建需编译 GPUI，耗时数分钟。常用构建别名位于 [`.cargo/config.toml`](../../.cargo/config.toml)。如需体验可选的免费版限制，请参见 [构建版本说明](../build-editions.md)。

<br>

## 项目结构

| 路径 | 职责 |
|---|---|
| `crates/atlas-model` | 共享数据类型、配置与应用状态 |
| `crates/atlas-core` | 文件系统、搜索、预览、本地转换、压缩包、云盘与网络 |
| `crates/atlas-ui` | GPUI 桌面界面：视图、浮层、拖放、主题与国际化 |
| `crates/atlas-win-space` | Windows 磁盘空间分析与清理引擎 |
| `crates/atlas-search-service` | 后台文件索引与搜索服务 |
| `extensions/` | 官方声明式及 Sidecar 扩展（图标、缩略图、Pandoc、Opus、云盘） |
| `vendor/` | GPUI 与 `gpui-component` 的定制分支（Apache-2.0） |
| `docs/` | 架构指南、构建版本与扩展开发文档 |

请参阅 [ARCHITECTURE.md](../../ARCHITECTURE.md) 了解模块依赖规范，参阅 [docs/extensions.md](../extensions.md) 编写自己的扩展。

<br>

## 参与贡献

欢迎提交 Bug 反馈、功能建议、界面翻译与 Pull Request。

- 提交 PR 前请先阅读 [CONTRIBUTING.md](../../CONTRIBUTING.md) 与[行为准则](../../CODE_OF_CONDUCT.md)。
- 较大的功能改动或问题反馈，请先提交 [Issue](https://github.com/neondeex/atlas-filemanager/issues)。
- 加入 [Discord](https://discord.gg/aeAvQ27bgG) 与开发者交流并参与路线图投票。
- 如需私密报告安全漏洞，请查看 [SECURITY.md](../../SECURITY.md)。

## License

Atlas 采用 **[GNU AGPL v3.0 或更高版本](../../LICENSE)** 开源许可。第三方组件保留其各自许可证，详见 [NOTICE](../../NOTICE) 与 [`legal/THIRD-PARTY-NOTICES.txt`](../../legal/THIRD-PARTY-NOTICES.txt)。

Atlas 名称与徽标不受 AGPL 许可证涵盖。
