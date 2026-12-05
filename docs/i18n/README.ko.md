<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <b>한국어</b> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a>
</p>

<div align="center">

<a href="https://atlasnative.com">
  <img src="../images/readme/hero.png" alt="Atlas — Rust와 GPUI로 제작된 네이티브 GPU 가속 파일 관리자" width="100%">
</a>

# Atlas

**생각의 속도로 움직이는 파일 관리자.**

**Windows**와 **Linux**를 위한 네이티브, GPU 가속, 로컬 우선 파일 관리자입니다. **Rust**와 **[GPUI](https://www.gpui.rs/)**로 처음부터 직접 구축했습니다.

<p>
  <a href="https://apps.microsoft.com/detail/9MX95D1GDMR3"><img src="https://img.shields.io/badge/Microsoft_Store-Windows_10_%7C_11-0078D4?style=for-the-badge&logo=microsoft&logoColor=white" alt="Microsoft Store에서 받기"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/badge/Linux_패키지-APT_%C2%B7_DNF_%C2%B7_AUR_%C2%B7_AppImage-FF5A1F?style=for-the-badge&logo=linux&logoColor=white" alt="Linux 다운로드"></a>
  <a href="https://atlasnative.com"><img src="https://img.shields.io/badge/atlasnative.com-141416?style=for-the-badge&logo=googlechrome&logoColor=white" alt="공식 웹사이트"></a>
  <a href="https://discord.gg/aeAvQ27bgG"><img src="https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord"></a>
</p>

<p>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/github/v/release/neondeex/atlas-filemanager?style=flat-square&label=release&labelColor=141416&color=ff5a1f" alt="최신 릴리스"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/stargazers"><img src="https://img.shields.io/github/stars/neondeex/atlas-filemanager?style=flat-square&labelColor=141416&color=ff9a5c" alt="GitHub Stars"></a>
  <img src="https://img.shields.io/badge/Built_with-Rust_%2B_GPUI-141416?style=flat-square&logo=rust&logoColor=ff5a1f" alt="Rust + GPUI">
  <img src="https://img.shields.io/badge/지원_플랫폼-Windows_%7C_Linux-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="지원 플랫폼: Windows, Linux">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/License-AGPL--3.0--or--later-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="AGPL-3.0-or-later"></a>
</p>

</div>

<br>

<table>
  <tr>
    <td width="33%" valign="top">
      <strong>GPU 가속 &amp; 즉각적인 반응</strong><br>
      Rust와 GPUI로 모든 픽셀을 GPU에서 직접 렌더링합니다. 100,000개 파일이 들어있는 폴더를 <strong>48 ms</strong> 만에 열고, 웜 실행 <strong>53 ms</strong>, 고주사율 모니터에서도 끊김 없이 스크롤합니다.
    </td>
    <td width="33%" valign="top">
      <strong>100% 로컬 우선</strong><br>
      파일은 절대 외부로 전송되지 않습니다. 이미지·동영상·오디오·문서 오프라인 변환, 압축 해제 없는 아카이브 탐색, 비밀번호 잠금 폴더, 원할 때만 연결하는 클라우드/NAS 마운트를 지원합니다.
    </td>
    <td width="33%" valign="top">
      <strong>파워 유저를 위한 설계</strong><br>
      패널별 5가지 보기, <strong>열린 탭 자동 세션 복원</strong>을 지원하는 탭 드래그 분할, <strong>9 ms</strong> 인덱스 퍼지 검색, 검색 가능한 컨텍스트 메뉴, 명령 팔레트, Drop Zone, 실시간 테마 및 공식 확장 시스템을 제공합니다.
    </td>
  </tr>
</table>

<br>

## 공식 티저

<div align="center">
  <a href="https://atlasnative.com/media/atlas-teaser.mp4">
    <img src="../images/readme/teaser.webp" alt="Atlas 공식 2:28 1080p60 티저 시청" width="100%">
  </a>
  <p>
    <sub>
      클릭하여 <strong>2:28 공식 티저(1080p60)</strong>를 바로 재생하거나 <a href="https://atlasnative.com"><strong>atlasnative.com</strong></a> 극장 모드에서 감상하세요.
    </sub>
  </p>
</div>

<br>

## 성능 및 벤치마크

Atlas는 운영체제의 네이티브 저수준 프리미티브를 중심으로 설계되었습니다 — `NtQueryDirectoryFile` 커널 열거, O(1) 가상화 렌더링, 시크 페널티 인식 병렬 `CopyFile2`, 원자적 NTFS 메타데이터 작업.

<div align="center">
  <a href="https://atlasnative.com/benchmarks">
    <img src="../images/readme/benchmarks.png" alt="Windows 11에서 측정한 Atlas 대 Windows 탐색기 벤치마크" width="100%">
  </a>
</div>

<details>
<summary><strong>전체 벤치마크 세부 수치 및 측정 환경 (Windows 11)</strong></summary>

<br>

모든 수치는 **Windows 11**(`AMD Ryzen 7 5800X`, `NVIDIA GeForce RTX 3070`, 로컬 NVMe SSD, `release-perf` 빌드)에서 3~5회 측정한 중앙값입니다. 결과는 하드웨어, 스토리지 및 백신 환경에 따라 달라질 수 있습니다. 전체 보고서는 [atlasnative.com/benchmarks](https://atlasnative.com/benchmarks)에서 확인하세요.

| 작업 | Atlas | Windows 탐색기 | 속도 향상 |
|---|---:|---:|---:|
| **웜 창 열기** (첫 렌더링 / 전체 창) | **53 ms** / **97 ms** | — | 종단 간 약 100 ms |
| **콜드 프로세스 실행** (WARP 빠른 부트 → GPU 전환) | **155 ms** | — | 미리보기 패널 열림 시 161 ms |
| **원시 커널 열거** (100,000개 파일, `NtQueryDirectoryFile`) | **37 ms** | — | — |
| **100,000개 파일 폴더 열기 및 정렬** (전체 UI 로드) | **48 ms** | 5,000 ms+ | **100×+ 빠름** |
| **동일 볼륨 이동** (128 MiB NTFS 메타데이터 이름 변경) | **0.45 ms** (`<1 ms`) | 12.6 ms | **28× 빠름** |
| **소형 파일 2,000개(4 KiB) 복사** (병렬 `CopyFile2`) | **356 ms** | 1,979 ms | **5.6× 빠름** |
| **고속 영구 삭제** (2,000개 파일 병렬) | **119 ms** | 617 ms | **5.2× 빠름** |
| **128 MiB 단일 파일 복사** (`3,360 MiB/s`) | **38 ms** | 67 ms | **1.8× 빠름** |

</details>

<br>

## 주요 기능 한눈에 보기

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-views.webp" alt="5가지 보기: 그리드, 목록, 자세히, Miller 컬럼, 트리" width="100%">
      <p><strong>패널마다 선택하는 5가지 보기</strong><br>
      <strong>그리드</strong>, <strong>목록</strong>, <strong>자세히</strong>, <strong>Miller 컬럼</strong>, <strong>트리</strong> 보기를 자유롭게 전환하세요. 각 탭과 분할 패널이 고유한 레이아웃을 기억합니다.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-tabs.webp" alt="탭과 드래그 분할 패널" width="100%">
      <p><strong>탭, 분할 패널 &amp; 세션 자동 복원</strong><br>
      탭을 드래그해 가로/세로로 분할하고 패널 간 파일을 이동할 수 있으며, 재실행 시 <strong>열려 있던 탭과 분할 레이아웃이 자동으로 저장·복원</strong>되어 작업하던 위치에서 바로 이어갈 수 있습니다(닫은 탭 복원은 <kbd>Ctrl+Shift+T</kbd>).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-search.webp" alt="9밀리초 인덱스 퍼지 검색" width="100%">
      <p><strong>밀리초 단위의 인덱스 퍼지 검색</strong><br>
      백그라운드 검색 서비스가 수백만 경로에서 입력과 동시에 파일을 찾아냅니다. <kbd>Ctrl+K</kbd> 폴더 점프와 <kbd>Ctrl+Shift+P</kbd> 명령 팔레트도 함께 제공합니다.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-preview.webp" alt="스페이스바로 즉시 미리보기" width="100%">
      <p><strong>Space 키 한 번으로 무엇이든 미리보기</strong><br>
      <kbd>Space</kbd>를 눌러 이미지, 동영상, 오디오, PDF, Office 문서, 구문 강조 코드 및 압축 파일 내용을 즉시 확인하세요.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-archives.webp" alt="압축 파일을 폴더처럼 열기" width="100%">
      <p><strong>압축 파일을 폴더처럼 탐색</strong><br>
      압축을 풀지 않고도 <strong>ZIP, RAR, 7z, TAR, ISO</strong> 내부를 바로 탐색, 검색 및 미리보기할 수 있습니다.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-storage.webp" alt="시각적 디스크 공간 분석 및 정리" width="100%">
      <p><strong>디스크 공간을 한눈에 확보</strong><br>
      인터랙티브 시각 분석기로 드라이브를 차지하는 항목을 파악하고 수 GB의 불필요한 공간을 안전하게 정리하세요.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-network.webp" alt="하나의 사이드바에서 클라우드와 서버 관리" width="100%">
      <p><strong>모든 서버를 하나의 사이드바에서</strong><br>
      <strong>Google Drive, OneDrive, Dropbox</strong> 등 rclone 클라우드와 네이티브 <strong>SMB</strong>(<code>\\server\share</code>), <strong>SFTP, FTP, WebDAV</strong>를 로컬 디스크처럼 마운트합니다.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-details.webp" alt="컬러 태그, 비밀번호 잠금, 로컬 파일 변환" width="100%">
      <p><strong>태그, 잠금 및 오프라인 변환</strong><br>
      컬러 태그와 프로필 정리, 비밀번호 보호 비공개 폴더, 외부 업로드 없는 로컬 미디어/문서 변환을 지원합니다.</p>
    </td>
  </tr>
</table>

<div align="center">
  <img src="../images/readme/bento-extras.png" alt="검색 가능한 컨텍스트 메뉴, 방사형 로컬 변환기, 실시간 테마, Drop Zone" width="100%">
  <p><sub><strong>검색 가능한 컨텍스트 메뉴</strong>(Windows 네이티브 셸 메뉴 포함), <strong>방사형 로컬 형식 변환기</strong>, <strong>실시간 라이트/다크 테마 + VS Code 아이콘 팩</strong>, <strong>상시 Drop Zone</strong>.</sub></p>
</div>

<details>
<summary><strong>Windows 11 실제 앱 스크린샷 보기 (2560×1440)</strong></summary>

<br>

<table>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-01-split.png" alt="분할 패널과 탭" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-02-search.png" alt="하위 폴더 검색 및 PDF 미리보기" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-03-preview-img.png" alt="이미지 실시간 미리보기" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-04-convert.png" alt="방사형 로컬 형식 변환기" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-05-palette.png" alt="검색 가능한 명령 팔레트" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-06-tree.png" alt="트리 보기" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-07-archive.png" alt="ZIP 아카이브 내부 탐색" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-08-cloud.png" alt="SFTP, SMB, WebDAV 및 클라우드 추가" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-09-theme.png" alt="실시간 라이트/다크 테마" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-10-settings.png" alt="검색 가능한 설정 및 Win+E 통합" width="100%"></td>
  </tr>
</table>

</details>

<br>

## 설치

### Windows 10 / 11

- **Microsoft Store (권장):** [Microsoft Store에서 Atlas 받기](https://apps.microsoft.com/detail/9MX95D1GDMR3) — 무료 설치 및 자동 업데이트 지원. 선택적 <kbd>Win+E</kbd> 통합은 제거 시 Windows 탐색기를 깔끔하게 복원합니다.

### Linux (`x86_64`)

서명된 **APT, DNF, Pacman, Zypper** 네이티브 저장소와 **AUR**, **AppImage**, **Nix**를 지원합니다:

```bash
# 범용 설치 스크립트 (APT · DNF · Pacman · Zypper)
curl -fsSL https://neondeex.github.io/atlas-filemanager/install-linux.sh | sudo bash
```

```bash
# Arch Linux (AUR)
paru -S atlas-filemanager-bin
```

- **AppImage 및 패키지:** [GitHub Releases](https://github.com/neondeex/atlas-filemanager/releases/latest)에서 다운로드
- **서명된 저장소 &amp; GPG:** [neondeex.github.io/atlas-filemanager](https://neondeex.github.io/atlas-filemanager/)
- **Nix:** 저장소 루트에 `flake.nix`가 포함되어 있습니다.

> **플랫폼:** Windows 10/11과 Linux를 지금 사용할 수 있으며, macOS는 로드맵에 포함되어 있습니다.
>
> **무료 &amp; 오픈소스:** Atlas는 계정 없이 평생 무료로 사용할 수 있습니다. 선택적인 일회성 **Founding License**는 더 높은 한도(더 많은 분할 패널, 프로필, 클라우드 연결, 일일 변환, 일괄 이름 변경)를 해제하고 독립 개발을 후원합니다. 자세한 내용은 [atlasnative.com/#pricing](https://atlasnative.com/#pricing)을 참고하세요.

<br>

## 키보드 단축키

모든 단축키는 설정(<kbd>Ctrl+,</kbd>)에서 검색하고 다시 지정할 수 있습니다.

| 단축키 | 동작 |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | 명령 팔레트 |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | 폴더 이동 (퍼지 검색) |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | 주소 표시줄 포커스 및 선택 |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | 새 탭 / 닫기 / 다시 열기 |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd>, <kbd>Ctrl</kbd>+<kbd>1</kbd>–<kbd>9</kbd> | 탭 전환 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | 가로 / 세로 분할 |
| <kbd>F6</kbd>, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>←</kbd><kbd>→</kbd><kbd>↑</kbd><kbd>↓</kbd> | 패널 간 포커스 이동 |
| <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> / <kbd>Alt</kbd>+<kbd>↑</kbd> | 뒤로 / 앞으로 / 상위 폴더 |
| <kbd>Ctrl</kbd>+<kbd>F</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | 폴더 필터 / 하위 폴더 검색 |
| <kbd>Space</kbd>, <kbd>Ctrl</kbd>+<kbd>I</kbd> | 빠른 미리보기 / 인스펙터 |
| <kbd>F2</kbd> | 이름 변경 / 일괄 이름 변경 |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | 파일 작업 실행 취소 / 다시 실행 |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> | 로컬 형식 변환 |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | 설정 |

<br>

## 소스에서 빌드

**요구 사항:** [Rust](https://rustup.rs/) (정확한 툴체인 버전은 [`rust-toolchain.toml`](../../rust-toolchain.toml)에 고정되어 있어 `cargo`가 자동으로 선택합니다).

- **Windows 10/11:** Visual Studio Build Tools (MSVC + Windows SDK).
- **Linux:** `clang`, `pkg-config`, Vulkan, X11/Wayland, OpenSSL, ALSA, Fontconfig, bzip2, lzma, `ffmpeg` 개발 패키지 (정확한 `apt` 목록은 [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml) 참고).

```bash
git clone https://github.com/neondeex/atlas-filemanager.git
cd atlas-filemanager

cargo run --release          # Atlas 빌드 및 실행
cargo check --workspace      # 전체 워크스페이스 타입 검사
cargo test --workspace       # 모든 테스트 실행
```

첫 빌드 시 GPUI를 컴파일하므로 몇 분 정도 걸립니다. 유용한 별칭은 [`.cargo/config.toml`](../../.cargo/config.toml)에 있습니다. 선택적 Free 에디션 제한을 테스트하려면 [Build editions](../build-editions.md)를 참고하세요.

<br>

## 프로젝트 구조

| 경로 | 역할 |
|---|---|
| `crates/atlas-model` | 공유 데이터 타입, 설정 및 애플리케이션 상태 |
| `crates/atlas-core` | 파일 시스템, 검색, 미리보기, 로컬 변환, 아카이브, 클라우드 및 네트워크 |
| `crates/atlas-ui` | GPUI 데스크톱 UI: 보기, 오버레이, 드래그 앤 드롭, 테마, 다국어 |
| `crates/atlas-win-space` | Windows 디스크 공간 분석 및 정리 엔진 |
| `crates/atlas-search-service` | 백그라운드 인덱스 검색 서비스 |
| `extensions/` | 공식 선언형 및 사이드카 확장 (아이콘, 썸네일, Pandoc, Opus, 클라우드) |
| `vendor/` | GPUI 및 `gpui-component` 패치 포크 (Apache-2.0) |
| `docs/` | 아키텍처 가이드, 빌드 에디션, 확장 SDK 문서 |

의존성 규칙은 [ARCHITECTURE.md](../../ARCHITECTURE.md), 확장 개발 방법은 [docs/extensions.md](../extensions.md)를 참고하세요.

<br>

## 기여하기

버그 제보, 아이디어, 번역 및 Pull Request는 언제나 환영합니다.

- PR을 열기 전에 [CONTRIBUTING.md](../../CONTRIBUTING.md)와 [행동 강령](../../CODE_OF_CONDUCT.md)을 읽어주세요.
- 큰 변경 사항 논의나 버그 제보는 [Issue](https://github.com/neondeex/atlas-filemanager/issues)를 통해 진행해 주세요.
- 개발자와 소통하고 로드맵에 투표하려면 [Discord](https://discord.gg/aeAvQ27bgG)에 참여하세요.
- 보안 취약점을 비공개로 제보하려면 [SECURITY.md](../../SECURITY.md)를 참고하세요.

## License

Atlas는 **[GNU AGPL v3.0 이상](../../LICENSE)** 라이선스로 배포됩니다. 서드파티 구성 요소는 각자의 라이선스를 유지하며 [NOTICE](../../NOTICE) 및 [`legal/THIRD-PARTY-NOTICES.txt`](../../legal/THIRD-PARTY-NOTICES.txt)에서 확인할 수 있습니다.

Atlas 이름과 로고는 AGPL 라이선스 적용 대상이 아닙니다.
