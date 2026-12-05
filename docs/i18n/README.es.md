<p align="center">
  <a href="../../README.md">English</a> ·
  <b>Español</b> ·
  <a href="README.zh-CN.md">简体中文</a> ·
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
  <img src="../images/readme/hero.png" alt="Atlas — Gestor de archivos nativo acelerado por GPU creado con Rust y GPUI" width="100%">
</a>

# Atlas

**El gestor de archivos a la velocidad del pensamiento.**

Un gestor de archivos nativo, acelerado por GPU y local-first para **Windows** y **Linux**. Construido desde cero con **Rust** y **[GPUI](https://www.gpui.rs/)**.

<p>
  <a href="https://apps.microsoft.com/detail/9MX95D1GDMR3"><img src="https://img.shields.io/badge/Microsoft_Store-Windows_10_%7C_11-0078D4?style=for-the-badge&logo=microsoft&logoColor=white" alt="Descargar en Microsoft Store"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/badge/Paquetes_Linux-APT_%C2%B7_DNF_%C2%B7_AUR_%C2%B7_AppImage-FF5A1F?style=for-the-badge&logo=linux&logoColor=white" alt="Descargar para Linux"></a>
  <a href="https://atlasnative.com"><img src="https://img.shields.io/badge/atlasnative.com-141416?style=for-the-badge&logo=googlechrome&logoColor=white" alt="Sitio web"></a>
  <a href="https://discord.gg/aeAvQ27bgG"><img src="https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord"></a>
</p>

<p>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/github/v/release/neondeex/atlas-filemanager?style=flat-square&label=release&labelColor=141416&color=ff5a1f" alt="Última versión"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/stargazers"><img src="https://img.shields.io/github/stars/neondeex/atlas-filemanager?style=flat-square&labelColor=141416&color=ff9a5c" alt="Estrellas en GitHub"></a>
  <img src="https://img.shields.io/badge/Hecho_con-Rust_%2B_GPUI-141416?style=flat-square&logo=rust&logoColor=ff5a1f" alt="Hecho con Rust + GPUI">
  <img src="https://img.shields.io/badge/Plataformas-Windows_%7C_Linux-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="Plataformas: Windows y Linux">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/Licencia-AGPL--3.0--or--later-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="Licencia: AGPL-3.0-or-later"></a>
</p>

</div>

<br>

<table>
  <tr>
    <td width="33%" valign="top">
      <strong>Acelerado por GPU e instantáneo</strong><br>
      Cada píxel se renderiza en la GPU con Rust y GPUI. Abre una carpeta de 100,000 archivos en <strong>48 ms</strong>, arranca en <strong>53 ms</strong> en caliente y hace scroll fluido a toda la tasa de refresco de tu monitor.
    </td>
    <td width="33%" valign="top">
      <strong>100% Local-First</strong><br>
      Tus archivos nunca salen de tu PC. Convierte imágenes, video, audio y documentos sin conexión, explora archivos comprimidos sin descomprimir, protege carpetas con contraseña y monta la nube o tu NAS solo cuando lo pidas.
    </td>
    <td width="33%" valign="top">
      <strong>Hecho para usuarios exigentes</strong><br>
      Cinco vistas por panel, pestañas con división por arrastre y <strong>restauración automática de pestañas abiertas</strong>, búsqueda difusa indexada en <strong>9 ms</strong>, menús contextuales buscables, paleta de comandos, Drop Zone, temas en vivo y extensiones oficiales.
    </td>
  </tr>
</table>

<br>

## Teaser oficial

<div align="center">
  <a href="https://atlasnative.com/media/atlas-teaser.mp4">
    <img src="../images/readme/teaser.webp" alt="Ver el teaser oficial de Atlas de 2:28 en 1080p60" width="100%">
  </a>
  <p>
    <sub>
      Haz clic para reproducir el <strong>teaser oficial de 2:28 (1080p60)</strong> directamente, o míralo en modo cine en <a href="https://atlasnative.com"><strong>atlasnative.com</strong></a>.
    </sub>
  </p>
</div>

<br>

## Rendimiento y Benchmarks

Atlas está diseñado alrededor de primitivas nativas del sistema operativo: enumeración de kernel `NtQueryDirectoryFile`, renderizado virtualizado O(1), copias paralelas `CopyFile2` conscientes de latencia y renombrado atómico de metadatos NTFS.

<div align="center">
  <a href="https://atlasnative.com/benchmarks">
    <img src="../images/readme/benchmarks.png" alt="Benchmarks medidos de Atlas en Windows 11 frente al Explorador de Windows" width="100%">
  </a>
</div>

<details>
<summary><strong>Desglose completo de benchmarks y metodología (Windows 11)</strong></summary>

<br>

Todas las cifras son medianas de 3 a 5 ejecuciones en **Windows 11** (`AMD Ryzen 7 5800X`, `NVIDIA GeForce RTX 3070`, SSD NVMe local, compilación `release-perf`). Los resultados varían según el hardware, el almacenamiento y el antivirus. Consulta el informe completo en [atlasnative.com/benchmarks](https://atlasnative.com/benchmarks).

| Operación | Atlas | Explorador de Windows | Mejora |
|---|---:|---:|---:|
| **Apertura de ventana en caliente** (primer render / ventana completa) | **53 ms** / **97 ms** | — | ~100 ms de principio a fin |
| **Arranque en frío** (WARP fast-boot → cambio a GPU) | **155 ms** | — | 161 ms con vista previa abierta |
| **Enumeración directa de kernel** (100,000 archivos, `NtQueryDirectoryFile`) | **37 ms** | — | — |
| **Abrir y ordenar carpeta de 100,000 archivos** (carga UI completa) | **48 ms** | 5,000 ms+ | **100×+ más rápido** |
| **Mover en el mismo volumen** (128 MiB, metadatos NTFS) | **0.45 ms** (`<1 ms`) | 12.6 ms | **28× más rápido** |
| **Copiar 2,000 archivos pequeños de 4 KiB** (`CopyFile2` paralelo) | **356 ms** | 1,979 ms | **5.6× más rápido** |
| **Eliminación permanente rápida** (2,000 archivos en paralelo) | **119 ms** | 617 ms | **5.2× más rápido** |
| **Copiar un archivo de 128 MiB** (`3,360 MiB/s`) | **38 ms** | 67 ms | **1.8× más rápido** |

</details>

<br>

## Características principales

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-views.webp" alt="Cinco vistas: Cuadrícula, Lista, Detalles, Columnas Miller y Árbol" width="100%">
      <p><strong>Cinco vistas, configurables por panel</strong><br>
      Cambia al instante entre <strong>Cuadrícula</strong>, <strong>Lista</strong>, <strong>Detalles</strong>, <strong>Columnas Miller</strong> y <strong>Árbol</strong>. Cada pestaña y panel conserva su propia vista.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-tabs.webp" alt="Pestañas y paneles divididos por arrastre" width="100%">
      <p><strong>Pestañas, paneles divididos y restauración de sesión</strong><br>
      Arrastra cualquier pestaña para dividir horizontal o verticalmente, mueve archivos entre paneles y retoma justo donde lo dejaste: tus pestañas abiertas y paneles divididos se <strong>guardan y restauran automáticamente</strong> al reiniciar (además de <kbd>Ctrl+Shift+T</kbd> para reabrir pestañas cerradas).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-search.webp" alt="Búsqueda difusa indexada instantánea en 9 ms" width="100%">
      <p><strong>Búsqueda difusa indexada al instante</strong><br>
      Un servicio en segundo plano encuentra archivos entre millones de rutas en milisegundos mientras escribes, junto con <kbd>Ctrl+K</kbd> para saltar de carpeta y <kbd>Ctrl+Shift+P</kbd> para la paleta de comandos.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-preview.webp" alt="Vista previa instantánea con Espacio" width="100%">
      <p><strong>Pulsa Espacio y previsualiza todo</strong><br>
      Pulsa <kbd>Espacio</kbd> para abrir una vista previa instantánea de imágenes, video, audio, PDFs, documentos de Office, código con resaltado de sintaxis y archivos comprimidos.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-archives.webp" alt="Abrir ZIP, RAR, 7z, TAR e ISO como carpetas" width="100%">
      <p><strong>Abre archivos comprimidos como carpetas</strong><br>
      Explora, busca y previsualiza archivos dentro de <strong>ZIP, RAR, 7z, TAR</strong> e <strong>ISO</strong> sin tener que descomprimir nada.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-storage.webp" alt="Analizador visual de disco y limpieza segura" width="100%">
      <p><strong>Recupera espacio en disco</strong><br>
      Visualiza qué está llenando cada unidad con un analizador interactivo y limpia gigabytes de espacio de forma segura en un solo paso.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-network.webp" alt="Nube y servidores de red en una sola barra lateral" width="100%">
      <p><strong>Todos tus servidores en una barra lateral</strong><br>
      Conecta <strong>Google Drive, OneDrive, Dropbox</strong> y proveedores rclone junto con <strong>SMB</strong> nativo (<code>\\servidor\recurso</code>), <strong>SFTP, FTP</strong> y <strong>WebDAV</strong>, montados como discos locales.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-details.webp" alt="Etiquetas de color, carpetas con contraseña y conversión local" width="100%">
      <p><strong>Etiquetas, privacidad y conversión local</strong><br>
      Organiza con etiquetas de color y perfiles, protege carpetas sensibles con contraseña y convierte archivos localmente sin subir ni un solo byte.</p>
    </td>
  </tr>
</table>

<div align="center">
  <img src="../images/readme/bento-extras.png" alt="Menús contextuales buscables, conversor radial local, temas en vivo y Drop Zone" width="100%">
  <p><sub><strong>Menús contextuales buscables</strong> (incluyendo el menú nativo de Windows), <strong>conversor radial local</strong>, <strong>temas claros/oscuros en vivo + paquetes de íconos de VS Code</strong> y una <strong>Drop Zone persistente</strong>.</sub></p>
</div>

<details>
<summary><strong>Explorar capturas reales en Windows 11 (2560×1440)</strong></summary>

<br>

<table>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-01-split.png" alt="Paneles divididos y pestañas en Atlas" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-02-search.png" alt="Búsqueda en subcarpetas con vista previa de PDF" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-03-preview-img.png" alt="Panel de vista previa de imágenes" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-04-convert.png" alt="Selector radial de formatos para conversión local" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-05-palette.png" alt="Paleta de comandos buscable" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-06-tree.png" alt="Vista de árbol expandible" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-07-archive.png" alt="Navegación dentro de archivos ZIP" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-08-cloud.png" alt="Conexión a SFTP, SMB, WebDAV y nube" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-09-theme.png" alt="Temas claro y oscuro en vivo" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-10-settings.png" alt="Configuración buscable e integración con Win+E" width="100%"></td>
  </tr>
</table>

</details>

<br>

## Instalación

### Windows 10 / 11

- **Microsoft Store (recomendado):** [Obtén Atlas en Microsoft Store](https://apps.microsoft.com/detail/9MX95D1GDMR3) — instalación gratuita con actualizaciones automáticas. Incluye integración opcional con <kbd>Win+E</kbd> que restaura el Explorador de Windows limpiamente al desinstalar.

### Linux (`x86_64`)

Repositorios nativos firmados para **APT, DNF, Pacman, Zypper**, además de **AUR**, **AppImage** y **Nix**:

```bash
# Instalador universal (APT · DNF · Pacman · Zypper)
curl -fsSL https://neondeex.github.io/atlas-filemanager/install-linux.sh | sudo bash
```

```bash
# Arch Linux (AUR)
paru -S atlas-filemanager-bin
```

- **AppImage y paquetes:** Descarga desde [GitHub Releases](https://github.com/neondeex/atlas-filemanager/releases/latest)
- **Repositorios firmados y GPG:** [neondeex.github.io/atlas-filemanager](https://neondeex.github.io/atlas-filemanager/)
- **Nix:** Se incluye `flake.nix` en la raíz del repositorio.

> **Plataformas:** Disponible hoy para Windows 10/11 y Linux; macOS está en la hoja de ruta.
>
> **Gratis y de código abierto:** Atlas es gratuito para siempre y no requiere cuenta. Una **Founding License** opcional de pago único desbloquea límites ampliados (más paneles, perfiles, conexiones a la nube, conversiones diarias y renombrado masivo) y financia el desarrollo independiente; más detalles en [atlasnative.com/#pricing](https://atlasnative.com/#pricing).

<br>

## Atajos de teclado

Todos los atajos se pueden buscar y reasignar en Configuración (<kbd>Ctrl+,</kbd>).

| Atajo | Acción |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | Paleta de comandos |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | Ir a carpeta (búsqueda difusa) |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Enfocar y seleccionar la barra de dirección |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | Nueva / cerrar / reabrir pestaña |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd>, <kbd>Ctrl</kbd>+<kbd>1</kbd>–<kbd>9</kbd> | Cambiar de pestaña |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | Dividir horizontal / verticalmente |
| <kbd>F6</kbd>, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>←</kbd><kbd>→</kbd><kbd>↑</kbd><kbd>↓</kbd> | Mover el foco entre paneles |
| <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> / <kbd>Alt</kbd>+<kbd>↑</kbd> | Atrás / adelante / carpeta superior |
| <kbd>Ctrl</kbd>+<kbd>F</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Filtrar carpeta / buscar en subcarpetas |
| <kbd>Espacio</kbd>, <kbd>Ctrl</kbd>+<kbd>I</kbd> | Vista previa / inspector |
| <kbd>F2</kbd> | Renombrar / renombrado masivo |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | Deshacer / rehacer operaciones de archivo |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> | Conversor local de formatos |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Configuración |

<br>

## Compilar desde el código fuente

**Requisitos:** [Rust](https://rustup.rs/) (la versión exacta del toolchain está fijada en [`rust-toolchain.toml`](../../rust-toolchain.toml) y `cargo` la selecciona automáticamente).

- **Windows 10/11:** Visual Studio Build Tools (MSVC + Windows SDK).
- **Linux:** `clang`, `pkg-config`, Vulkan, X11/Wayland, OpenSSL, ALSA, Fontconfig, bzip2, lzma y `ffmpeg` (consulta [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml) para la lista exacta de paquetes `apt`).

```bash
git clone https://github.com/neondeex/atlas-filemanager.git
cd atlas-filemanager

cargo run --release          # compilar y ejecutar Atlas
cargo check --workspace      # verificar tipos de todo el workspace
cargo test --workspace       # ejecutar todas las pruebas
```

La primera compilación construye GPUI y toma unos minutos. Hay alias útiles en [`.cargo/config.toml`](../../.cargo/config.toml). Para probar los límites opcionales de la edición Free, consulta [Ediciones de compilación](../build-editions.md).

<br>

## Estructura del proyecto

| Ruta | Responsabilidad |
|---|---|
| `crates/atlas-model` | Tipos de datos compartidos, ajustes y estado de la aplicación |
| `crates/atlas-core` | Sistema de archivos, búsqueda, vista previa, conversión local, archivos comprimidos, nube y red |
| `crates/atlas-ui` | Interfaz de escritorio en GPUI: vistas, overlays, arrastrar y soltar, temas e i18n |
| `crates/atlas-win-space` | Motor de análisis y limpieza de disco en Windows |
| `crates/atlas-search-service` | Servicio de indexación y búsqueda en segundo plano |
| `extensions/` | Extensiones oficiales declarativas y sidecar (íconos, miniaturas, Pandoc, Opus, nube) |
| `vendor/` | Forks parcheados de GPUI y `gpui-component` (Apache-2.0) |
| `docs/` | Guías de arquitectura, ediciones de compilación y documentación de extensiones |

Lee [ARCHITECTURE.md](../../ARCHITECTURE.md) para las reglas de dependencias entre crates y [docs/extensions.md](../extensions.md) para crear tu propia extensión.

<br>

## Contribuir

Los reportes de errores, ideas, traducciones y pull requests son siempre bienvenidos.

- Lee [CONTRIBUTING.md](../../CONTRIBUTING.md) y el [Código de Conducta](../../CODE_OF_CONDUCT.md) antes de abrir un PR.
- Abre un [issue](https://github.com/neondeex/atlas-filemanager/issues) para discutir cambios grandes o reportar fallos.
- Únete al [Discord](https://discord.gg/aeAvQ27bgG) para hablar con el equipo y votar en la hoja de ruta.
- Para reportar vulnerabilidades de seguridad de forma privada, consulta [SECURITY.md](../../SECURITY.md).

## License

Atlas se distribuye bajo la licencia **[GNU AGPL v3.0 o posterior](../../LICENSE)**. Los componentes de terceros conservan sus propias licencias; consulta [NOTICE](../../NOTICE) y [`legal/THIRD-PARTY-NOTICES.txt`](../../legal/THIRD-PARTY-NOTICES.txt).

El nombre y el logotipo de Atlas no están cubiertos por la licencia AGPL.
