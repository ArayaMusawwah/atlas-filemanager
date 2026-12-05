<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <b>日本語</b> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a>
</p>

<div align="center">

<a href="https://atlasnative.com">
  <img src="../images/readme/hero.png" alt="Atlas — Rust と GPUI で構築されたネイティブ GPU アクセラレーション対応ファイルマネージャー" width="100%">
</a>

# Atlas

**思考の速度で動くファイルマネージャー。**

**Windows** と **Linux** 向けのネイティブ・GPU アクセラレーション・ローカルファーストなファイルマネージャー。**Rust** と **[GPUI](https://www.gpui.rs/)** でゼロから構築されています。

<p>
  <a href="https://apps.microsoft.com/detail/9MX95D1GDMR3"><img src="https://img.shields.io/badge/Microsoft_Store-Windows_10_%7C_11-0078D4?style=for-the-badge&logo=microsoft&logoColor=white" alt="Microsoft Store で入手"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/badge/Linux_パッケージ-APT_%C2%B7_DNF_%C2%B7_AUR_%C2%B7_AppImage-FF5A1F?style=for-the-badge&logo=linux&logoColor=white" alt="Linux 版をダウンロード"></a>
  <a href="https://atlasnative.com"><img src="https://img.shields.io/badge/atlasnative.com-141416?style=for-the-badge&logo=googlechrome&logoColor=white" alt="公式サイト"></a>
  <a href="https://discord.gg/aeAvQ27bgG"><img src="https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord"></a>
</p>

<p>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/github/v/release/neondeex/atlas-filemanager?style=flat-square&label=release&labelColor=141416&color=ff5a1f" alt="最新リリース"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/stargazers"><img src="https://img.shields.io/github/stars/neondeex/atlas-filemanager?style=flat-square&labelColor=141416&color=ff9a5c" alt="GitHub Stars"></a>
  <img src="https://img.shields.io/badge/Built_with-Rust_%2B_GPUI-141416?style=flat-square&logo=rust&logoColor=ff5a1f" alt="Rust + GPUI">
  <img src="https://img.shields.io/badge/対応OS-Windows_%7C_Linux-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="対応OS: Windows / Linux">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/License-AGPL--3.0--or--later-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="AGPL-3.0-or-later"></a>
</p>

</div>

<br>

<table>
  <tr>
    <td width="33%" valign="top">
      <strong>GPU アクセラレーションによる瞬時の応答</strong><br>
      Rust と GPUI ですべてのピクセルを GPU 描画。10万件のフォルダーを <strong>48 ms</strong> で開き、ウォーム起動 <strong>53 ms</strong>、高リフレッシュレートでも滑らかにスクロールします。
    </td>
    <td width="33%" valign="top">
      <strong>100% ローカルファースト</strong><br>
      ファイルが外部に送信されることはありません。画像・動画・音声・文書のオフライン変換、展開不要のアーカイブ閲覧、パスワードロック、必要なときだけのクラウド／NAS マウントに対応。
    </td>
    <td width="33%" valign="top">
      <strong>パワーユーザーのための設計</strong><br>
      ペインごとの5種類のビュー、<strong>開いているタブの自動セッション復元</strong>を備えたドラッグ分割タブ、<strong>9 ms</strong> インデックスあいまい検索、検索可能な右クリックメニュー、コマンドパレット、Drop Zone、ライブテーマと拡張機能を搭載。
    </td>
  </tr>
</table>

<br>

## 公式ティーザー

<div align="center">
  <a href="https://atlasnative.com/media/atlas-teaser.mp4">
    <img src="../images/readme/teaser.webp" alt="Atlas 公式ティーザー（2:28・1080p60）を視聴" width="100%">
  </a>
  <p>
    <sub>
      クリックして <strong>2:28 の公式ティーザー（1080p60）</strong>を直接再生、または <a href="https://atlasnative.com"><strong>atlasnative.com</strong></a> のシアターモードで視聴できます。
    </sub>
  </p>
</div>

<br>

## パフォーマンスと実測ベンチマーク

Atlas は OS ネイティブの低レベル API に基づいて設計されています——`NtQueryDirectoryFile` カーネル列挙、O(1) 仮想化レンダリング、シークペナルティ対応の並列 `CopyFile2`、アトミックな NTFS メタデータ操作。

<div align="center">
  <a href="https://atlasnative.com/benchmarks">
    <img src="../images/readme/benchmarks.png" alt="Windows 11 における Atlas とエクスプローラーの実測ベンチマーク比較" width="100%">
  </a>
</div>

<details>
<summary><strong>詳細なベンチマーク結果と測定環境（Windows 11）</strong></summary>

<br>

すべての数値は **Windows 11**（`AMD Ryzen 7 5800X`、`NVIDIA GeForce RTX 3070`、ローカル NVMe SSD、`release-perf` ビルド）での 3〜5 回計測の中央値です。結果はハードウェア・ストレージ・セキュリティソフトにより異なります。詳細は [atlasnative.com/benchmarks](https://atlasnative.com/benchmarks) をご覧ください。

| 操作 | Atlas | Windows エクスプローラー | 倍率 |
|---|---:|---:|---:|
| **ウォーム起動ウィンドウ表示**（初回描画 / 完全表示） | **53 ms** / **97 ms** | — | 全体約 100 ms |
| **コールドプロセス起動**（WARP 高速起動 → GPU 切替） | **155 ms** | — | プレビュー表示時は 161 ms |
| **カーネル生列挙**（100,000 ファイル、`NtQueryDirectoryFile`） | **37 ms** | — | — |
| **100,000 ファイルのフォルダーを開く＋ソート** | **48 ms** | 5,000 ms+ | **100×+ 高速** |
| **同一ボリューム内移動**（128 MiB NTFS リネーム） | **0.45 ms** (`<1 ms`) | 12.6 ms | **28× 高速** |
| **小ファイル 2,000 件（4 KiB）のコピー**（並列 `CopyFile2`） | **356 ms** | 1,979 ms | **5.6× 高速** |
| **高速完全削除**（2,000 ファイル並列） | **119 ms** | 617 ms | **5.2× 高速** |
| **128 MiB 単一ファイルコピー**（`3,360 MiB/s`） | **38 ms** | 67 ms | **1.8× 高速** |

</details>

<br>

## 主な機能

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-views.webp" alt="5種類のビュー：グリッド、リスト、詳細、Millerカラム、ツリー" width="100%">
      <p><strong>ペインごとに選べる5種類のビュー</strong><br>
      <strong>グリッド</strong>、<strong>リスト</strong>、<strong>詳細</strong>、<strong>Miller カラム</strong>、<strong>ツリー</strong>を自在に切替。タブや分割ペインごとに独立した表示を記憶します。</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-tabs.webp" alt="タブとドラッグによる画面分割" width="100%">
      <p><strong>タブ・分割ペイン &amp; セッション自動復元</strong><br>
      タブをドラッグするだけで上下左右に分割でき、再起動後も<strong>開いていたタブと分割レイアウトを自動で保存・復元</strong>して前回の続きからすぐに作業できます（閉じたタブの復元は <kbd>Ctrl+Shift+T</kbd>）。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-search.webp" alt="9ミリ秒のインデックスあいまい検索" width="100%">
      <p><strong>ミリ秒単位のインデックスあいまい検索</strong><br>
      バックグラウンド検索サービスが数百万パスから入力と同時にファイルを抽出。<kbd>Ctrl+K</kbd> フォルダジャンプと <kbd>Ctrl+Shift+P</kbd> コマンドパレットも搭載。</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-preview.webp" alt="Spaceキーによる瞬時プレビュー" width="100%">
      <p><strong>Space キーで何でも即プレビュー</strong><br>
      <kbd>Space</kbd> を押すだけで画像、動画、音声、PDF、Office 文書、シンタックスハイライト付きコード、アーカイブを瞬時に確認できます。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-archives.webp" alt="ZIP・RAR・7z・TAR・ISOをフォルダのように閲覧" width="100%">
      <p><strong>アーカイブをフォルダーのように開く</strong><br>
      <strong>ZIP・RAR・7z・TAR・ISO</strong> の中身を展開せずに直接ブラウズ、検索、プレビューできます。</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-storage.webp" alt="ディスク容量の可視化とクリーンアップ" width="100%">
      <p><strong>ディスク容量を視覚的に解放</strong><br>
      ドライブを圧迫している項目をインタラクティブに可視化し、不要な大容量データを安全に一括整理できます。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-network.webp" alt="クラウドとネットワークサーバーを1つのサイドバーに統合" width="100%">
      <p><strong>あらゆるサーバーを1つのサイドバーに</strong><br>
      <strong>Google Drive・OneDrive・Dropbox</strong> などの rclone プロバイダーとネイティブ <strong>SMB</strong>（<code>\\server\share</code>）・<strong>SFTP・FTP・WebDAV</strong> をローカルディスクのようにマウント。</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-details.webp" alt="カラータグ、パスワードロック、ローカル変換" width="100%">
      <p><strong>タグ・ロック・オフライン変換</strong><br>
      カラータグとプロファイル整理、プライベートフォルダーのパスワード保護、1バイトもアップロードしないローカル変換機能を搭載。</p>
    </td>
  </tr>
</table>

<div align="center">
  <img src="../images/readme/bento-extras.png" alt="検索可能なコンテキストメニュー、ラジアル変換器、ライブテーマ、Drop Zone" width="100%">
  <p><sub><strong>検索可能なコンテキストメニュー</strong>（ネイティブ Windows シェルメニュー統合）、<strong>ラジアル形式変換器</strong>、<strong>ライブライト／ダークテーマ + VS Code アイコン集</strong>、<strong>Drop Zone</strong>。</sub></p>
</div>

<details>
<summary><strong>Windows 11 実機スクリーンショットを見る（2560×1440）</strong></summary>

<br>

<table>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-01-split.png" alt="分割ペインとタブ" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-02-search.png" alt="サブフォルダー検索と PDF プレビュー" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-03-preview-img.png" alt="ライブ画像プレビュー" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-04-convert.png" alt="ラジアル変換ピッカー" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-05-palette.png" alt="検索可能なコマンドパレット" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-06-tree.png" alt="ツリービュー" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-07-archive.png" alt="ZIP アーカイブの直接閲覧" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-08-cloud.png" alt="SFTP・SMB・WebDAV・クラウド追加" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-09-theme.png" alt="ライブテーマ切替" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-10-settings.png" alt="検索可能な設定と Win+E 統合" width="100%"></td>
  </tr>
</table>

</details>

<br>

## インストール

### Windows 10 / 11

- **Microsoft Store（推奨）：** [Microsoft Store で Atlas を入手](https://apps.microsoft.com/detail/9MX95D1GDMR3) — 無料・自動アップデート対応。オプトインの <kbd>Win+E</kbd> 統合はアンインストール時にエクスプローラーを自動で復元します。

### Linux (`x86_64`)

署名済みの **APT・DNF・Pacman・Zypper** ネイティブリポジトリに加え、**AUR**・**AppImage**・**Nix** に対応：

```bash
# ユニバーサルインストーラー（APT · DNF · Pacman · Zypper）
curl -fsSL https://neondeex.github.io/atlas-filemanager/install-linux.sh | sudo bash
```

```bash
# Arch Linux (AUR)
paru -S atlas-filemanager-bin
```

- **AppImage・パッケージ：** [GitHub Releases](https://github.com/neondeex/atlas-filemanager/releases/latest) からダウンロード
- **署名済みリポジトリ &amp; GPG：** [neondeex.github.io/atlas-filemanager](https://neondeex.github.io/atlas-filemanager/)
- **Nix：** リポジトリ直下に `flake.nix` を同梱しています。

> **対応プラットフォーム：** Windows 10/11 と Linux に対応中。macOS はロードマップに含まれています。
>
> **無料・オープンソース：** Atlas はアカウント不要でずっと無料です。買い切り型の **Founding License**（任意）により、ペイン・プロファイル・クラウド接続・日次変換・一括リネームの上限が解放され、独立開発を支援できます。詳細は [atlasnative.com/#pricing](https://atlasnative.com/#pricing) をご覧ください。

<br>

## キーボードショートカット

すべてのショートカットは設定（<kbd>Ctrl+,</kbd>）から検索・変更できます。

| ショートカット | 動作 |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | コマンドパレット |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | フォルダーへ移動（あいまい検索） |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | アドレスバーにフォーカス＆全選択 |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | タブを開く / 閉じる / 復元 |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd>, <kbd>Ctrl</kbd>+<kbd>1</kbd>–<kbd>9</kbd> | タブ切替 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | 水平 / 垂直分割 |
| <kbd>F6</kbd>, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>←</kbd><kbd>→</kbd><kbd>↑</kbd><kbd>↓</kbd> | ペイン間のフォーカス移動 |
| <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> / <kbd>Alt</kbd>+<kbd>↑</kbd> | 戻る / 進む / 親フォルダー |
| <kbd>Ctrl</kbd>+<kbd>F</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | フィルター / サブフォルダー検索 |
| <kbd>Space</kbd>, <kbd>Ctrl</kbd>+<kbd>I</kbd> | クイックプレビュー / インスペクター |
| <kbd>F2</kbd> | リネーム / 一括リネーム |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | ファイル操作の元に戻す / やり直す |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> | ローカル形式変換 |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | 設定 |

<br>

## ソースからのビルド

**必要環境：** [Rust](https://rustup.rs/)（ツールチェーンのバージョンは [`rust-toolchain.toml`](../../rust-toolchain.toml) で固定されており、`cargo` が自動選択します）。

- **Windows 10/11：** Visual Studio Build Tools（MSVC + Windows SDK）
- **Linux：** `clang`、`pkg-config`、Vulkan、X11/Wayland、OpenSSL、ALSA、Fontconfig、bzip2、lzma、`ffmpeg` 開発パッケージ（正確な `apt` パッケージ一覧は [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml) を参照）。

```bash
git clone https://github.com/neondeex/atlas-filemanager.git
cd atlas-filemanager

cargo run --release          # Atlas をビルドして起動
cargo check --workspace      # ワークスペース全体の型チェック
cargo test --workspace       # 全テスト実行
```

初回ビルドは GPUI のコンパイルに数分かかります。便利なエイリアスは [`.cargo/config.toml`](../../.cargo/config.toml) にあります。Free エディション制限を試すには [Build editions](../build-editions.md) を参照してください。

<br>

## プロジェクト構成

| パス | 役割 |
|---|---|
| `crates/atlas-model` | 共有データ型・設定・アプリケーション状態 |
| `crates/atlas-core` | ファイルシステム、検索、プレビュー、変換、アーカイブ、クラウド／ネットワーク |
| `crates/atlas-ui` | GPUI デスクトップ UI：ビュー、オーバーレイ、D&amp;D、テーマ、多言語化 |
| `crates/atlas-win-space` | Windows ディスク容量解析・クリーンアップエンジン |
| `crates/atlas-search-service` | バックグラウンド検索インデックスサービス |
| `extensions/` | 公式宣言型・サイドカー拡張機能（アイコン、サムネイル、Pandoc、Opus、クラウド） |
| `vendor/` | GPUI および `gpui-component` のパッチ適用フォーク（Apache-2.0） |
| `docs/` | アーキテクチャガイド、ビルドエディション、拡張機能開発ドキュメント |

依存関係ルールは [ARCHITECTURE.md](../../ARCHITECTURE.md)、拡張機能の作成方法は [docs/extensions.md](../extensions.md) をご覧ください。

<br>

## コントリビュート

バグ報告、アイデア、翻訳、Pull Request を歓迎します。

- PR を送る前に [CONTRIBUTING.md](../../CONTRIBUTING.md) と[行動規範](../../CODE_OF_CONDUCT.md)をご確認ください。
- 大きな変更の相談やバグ報告は [Issue](https://github.com/neondeex/atlas-filemanager/issues) からどうぞ。
- 開発者との交流やロードマップ投票は [Discord](https://discord.gg/aeAvQ27bgG) へ。
- セキュリティ脆弱性の非公開報告については [SECURITY.md](../../SECURITY.md) をご確認ください。

## License

Atlas は **[GNU AGPL v3.0 以降](../../LICENSE)** でライセンスされています。サードパーティ製コンポーネントはそれぞれのライセンスに従います（[NOTICE](../../NOTICE) および [`legal/THIRD-PARTY-NOTICES.txt`](../../legal/THIRD-PARTY-NOTICES.txt) を参照）。

Atlas の名称およびロゴは AGPL ライセンスの対象外です。
