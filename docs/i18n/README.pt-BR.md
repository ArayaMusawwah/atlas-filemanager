<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <b>Português (Brasil)</b> ·
  <a href="README.ru.md">Русский</a>
</p>

<br>

<div align="center">
  <a href="https://atlasnative.com"><picture><source media="(prefers-color-scheme: dark)" srcset="../images/readme/mark-dark.svg"><source media="(prefers-color-scheme: light)" srcset="../images/readme/mark-light.svg"><img src="../images/readme/mark-dark.svg" alt="Atlas" width="44" height="44"></picture></a>
  <br><br>
  <h3>O gerenciador de arquivos<br>na velocidade do pensamento.</h3>
  <p>Nativo, acelerado por GPU e local-first — construído em Rust e GPUI para Windows e Linux.</p>
  <br>
  <p>
    <a href="https://apps.microsoft.com/detail/9MX95D1GDMR3">Microsoft Store</a>
    &nbsp;&nbsp;·&nbsp;&nbsp;
    <a href="#instalação">Linux</a>
    &nbsp;&nbsp;·&nbsp;&nbsp;
    <a href="https://atlasnative.com">Site</a>
    &nbsp;&nbsp;·&nbsp;&nbsp;
    <a href="https://atlasnative.com/benchmarks">Benchmarks</a>
    &nbsp;&nbsp;·&nbsp;&nbsp;
    <a href="https://discord.gg/aeAvQ27bgG">Discord</a>
  </p>
  <br>
  <a href="https://atlasnative.com"><picture><source media="(prefers-color-scheme: dark)" srcset="../images/readme/hero-dark.webp"><source media="(prefers-color-scheme: light)" srcset="../images/readme/hero-light.webp"><img src="../images/readme/hero-dark.webp" alt="Janela do gerenciador de arquivos Atlas" width="100%"></picture></a>
</div>

<br>

## Teaser

<div align="center">
  <a href="https://atlasnative.com/media/atlas-teaser.mp4"><img src="../images/readme/teaser.webp" alt="Vídeo teaser do Atlas" width="100%"></a>
  <p><sub>Teaser completo de 2:28 com áudio: <a href="https://atlasnative.com/media/atlas-teaser.mp4">MP4 1080p60</a> · <a href="https://atlasnative.com">atlasnative.com</a></sub></p>
</div>

<br>

## Desempenho

<p>Construído sobre primitivas nativas do sistema — enumeração de kernel <code>NtQueryDirectoryFile</code>, renderização virtualizada O(1) em GPU, <code>CopyFile2</code> em paralelo e operações atômicas de metadados NTFS.</p>

<br>

<div align="center">
  <a href="https://atlasnative.com/benchmarks"><picture><source media="(prefers-color-scheme: dark)" srcset="../images/readme/stats-dark.svg"><source media="(prefers-color-scheme: light)" srcset="../images/readme/stats-light.svg"><img src="../images/readme/stats-dark.svg" alt="Benchmarks medidos do Atlas no Windows 11 em comparação ao Explorador de Arquivos" width="100%"></picture></a>
</div>

<br>

<details>
<summary>Metodologia e números detalhados (Windows 11)</summary>

<br>

<p>Medianas de 3–5 execuções no <strong>Windows 11</strong> (<code>AMD Ryzen 7 5800X</code>, <code>NVIDIA GeForce RTX 3070</code>, SSD NVMe local, build release-perf). Relatório completo em <a href="https://atlasnative.com/benchmarks">atlasnative.com/benchmarks</a>.</p>

| Operação | Atlas | Windows Explorer | Ganho |
|---|---:|---:|---:|
| Abertura a quente (primeiro frame / janela completa) | **53 ms** / **97 ms** | — | ~100 ms no total |
| Inicialização a frio (WARP rápido → GPU) | **155 ms** | — | 161 ms com prévia |
| Enumeração do kernel (100.000 arquivos, `NtQueryDirectoryFile`) | **37 ms** | — | — |
| Abrir e ordenar pasta com 100.000 arquivos | **48 ms** | 5.000 ms+ | **100×+ mais rápido** |
| Mover no mesmo volume (128 MiB, metadados NTFS) | **0,45 ms** (`<1 ms`) | 12,6 ms | **28× mais rápido** |
| Copiar 2.000 arquivos pequenos de 4 KiB (`CopyFile2`) | **356 ms** | 1.979 ms | **5,6× mais rápido** |
| Exclusão permanente rápida (2.000 arquivos) | **119 ms** | 617 ms | **5,2× mais rápido** |
| Copiar arquivo de 128 MiB (`3.360 MiB/s`) | **38 ms** | 67 ms | **1,8× mais rápido** |

</details>

<br>

## Recursos

<table>
<tr>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="../images/readme/feat-views-dark.svg"><source media="(prefers-color-scheme: light)" srcset="../images/readme/feat-views-light.svg"><img src="../images/readme/feat-views-dark.svg" alt="Cinco visualizações, por painel" width="100%"></picture>
<p><strong>Cinco visualizações, por painel</strong><br>Grade, Lista, Detalhes, Colunas Miller e Árvore — cada aba e painel dividido lembra seu próprio layout.</p>
</td>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="../images/readme/feat-tabs-dark.svg"><source media="(prefers-color-scheme: light)" srcset="../images/readme/feat-tabs-light.svg"><img src="../images/readme/feat-tabs-dark.svg" alt="Abas, painéis divididos e restauração de sessão" width="100%"></picture>
<p><strong>Abas, painéis divididos e restauração de sessão</strong><br>Arraste qualquer aba para dividir horizontal ou verticalmente. Abas abertas, divisões e caminhos são salvos e restaurados automaticamente ao reabrir (<kbd>Ctrl+Shift+T</kbd> reabre abas fechadas).</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="../images/readme/feat-search-dark.svg"><source media="(prefers-color-scheme: light)" srcset="../images/readme/feat-search-light.svg"><img src="../images/readme/feat-search-dark.svg" alt="Busca difusa instantânea" width="100%"></picture>
<p><strong>Busca difusa instantânea</strong><br>Serviço indexado em segundo plano encontra arquivos entre milhões de caminhos em ~9 ms, junto ao salto <kbd>Ctrl+K</kbd> e paleta de comandos <kbd>Ctrl+Shift+P</kbd>.</p>
</td>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="../images/readme/feat-convert-dark.svg"><source media="(prefers-color-scheme: light)" srcset="../images/readme/feat-convert-light.svg"><img src="../images/readme/feat-convert-dark.svg" alt="Conversão offline de formatos" width="100%"></picture>
<p><strong>Conversão offline de formatos</strong><br>Converta imagens, vídeo, áudio e documentos localmente direto pelo menu de contexto, sem enviar arquivos para a nuvem.</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="../images/readme/feat-menus-dark.svg"><source media="(prefers-color-scheme: light)" srcset="../images/readme/feat-menus-light.svg"><img src="../images/readme/feat-menus-dark.svg" alt="Menus de contexto pesquisáveis" width="100%"></picture>
<p><strong>Menus de contexto pesquisáveis</strong><br>Clique com o botão direito e digite para filtrar ações imediatamente, incluindo extensões nativas do shell do Windows.</p>
</td>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="../images/readme/feat-archives-dark.svg"><source media="(prefers-color-scheme: light)" srcset="../images/readme/feat-archives-light.svg"><img src="../images/readme/feat-archives-dark.svg" alt="Arquivos compactados como pastas" width="100%"></picture>
<p><strong>Arquivos compactados como pastas</strong><br>Navegue, busque e visualize arquivos dentro de ZIP, RAR, 7Z, TAR e ISO sem precisar extrair antes.</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="../images/readme/feat-preview-dark.svg"><source media="(prefers-color-scheme: light)" srcset="../images/readme/feat-preview-light.svg"><img src="../images/readme/feat-preview-dark.svg" alt="Visualização rápida e Drop Zone" width="100%"></picture>
<p><strong>Visualização rápida e Drop Zone</strong><br>Pressione <kbd>Space</kbd> para pré-visualizar imagens, PDFs, Office, mídia e código. Estacione arquivos na Drop Zone enquanto navega para outra pasta.</p>
</td>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="../images/readme/feat-network-dark.svg"><source media="(prefers-color-scheme: light)" srcset="../images/readme/feat-network-light.svg"><img src="../images/readme/feat-network-dark.svg" alt="Nuvem, NAS, cofre privado e limpeza" width="100%"></picture>
<p><strong>Nuvem, NAS, cofre privado e limpeza</strong><br>Monte Google Drive, OneDrive, Dropbox, SMB, SFTP, FTP e WebDAV na mesma barra lateral, proteja pastas com senha e analise ou libere espaço em disco.</p>
</td>
</tr>
</table>

<details>
<summary>Capturas reais no Windows 11 (2560×1440)</summary>

<br>

<table>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-01-split.png" alt="Split panes and tabs" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-02-search.png" alt="Subfolder search with PDF preview" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-03-preview-img.png" alt="Image preview pane" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-04-convert.png" alt="Radial local format converter" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-05-palette.png" alt="Command palette" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-06-tree.png" alt="Tree view" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-07-archive.png" alt="Archive browsing" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-08-cloud.png" alt="Cloud and server connections" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-09-theme.png" alt="Light and dark themes" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-10-settings.png" alt="Settings and Win+E integration" width="100%"></td>
  </tr>
</table>

</details>

<br>

## Instalação

### Windows 10 / 11

- **Microsoft Store (recomendado):** [Baixar Atlas na Microsoft Store](https://apps.microsoft.com/detail/9MX95D1GDMR3) — grátis, com atualizações automáticas e integração opcional com <kbd>Win+E</kbd> que restaura o Explorador ao desinstalar.

### Linux (`x86_64`)

Repositórios nativos assinados para APT, DNF, Pacman e Zypper, além de AUR, AppImage e Nix:

```bash
# Instalador universal (APT · DNF · Pacman · Zypper)
curl -fsSL https://neondeex.github.io/atlas-filemanager/install-linux.sh | sudo bash
```

```bash
# Arch Linux (AUR)
paru -S atlas-filemanager-bin
```

- **AppImage e tarballs:** [GitHub Releases](https://github.com/neondeex/atlas-filemanager/releases/latest)
- **Repositórios assinados e GPG:** [neondeex.github.io/atlas-filemanager](https://neondeex.github.io/atlas-filemanager/)
- **Nix:** `flake.nix` incluído na raiz do repositório.

> **Plataformas:** Windows 10/11 e Linux disponíveis agora; macOS está planejado.
>
> **Gratuito e código aberto:** Atlas é gratuito sem exigir conta. Uma **Founding License** opcional de pagamento único amplia limites (painéis, perfis, conexões na nuvem, conversões diárias e renomeação em lote) e apoia o desenvolvimento independente — veja [atlasnative.com/#pricing](https://atlasnative.com/#pricing).

<br>

## Atalhos de teclado

Todos os atalhos podem ser pesquisados e remapeados em Configurações (<kbd>Ctrl+,</kbd>).

| Atalho | Ação |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | Paleta de comandos |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | Ir para pasta (busca difusa) |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Focar barra de endereço |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | Nova / fechar / reabrir aba |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd>, <kbd>Ctrl</kbd>+<kbd>1</kbd>–<kbd>9</kbd> | Alternar abas |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | Dividir horizontal / verticalmente |
| <kbd>F6</kbd>, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>←</kbd><kbd>→</kbd><kbd>↑</kbd><kbd>↓</kbd> | Mover foco entre painéis |
| <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> / <kbd>Alt</kbd>+<kbd>↑</kbd> | Voltar / avançar / pasta superior |
| <kbd>Ctrl</kbd>+<kbd>F</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Filtrar pasta / buscar subpastas |
| <kbd>Space</kbd>, <kbd>Ctrl</kbd>+<kbd>I</kbd> | Pré-visualização rápida / inspetor |
| <kbd>F2</kbd> | Renomear / renomeação em lote |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | Desfazer / refazer operações |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> | Conversor local de formatos |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Configurações |

<br>

## Compilar do código-fonte

**Requisitos:** [Rust](https://rustup.rs/) (toolchain fixada em [`rust-toolchain.toml`](../../rust-toolchain.toml), selecionada automaticamente pelo `cargo`).

- **Windows 10/11:** Visual Studio Build Tools (MSVC + Windows SDK).
- **Linux:** `clang`, `pkg-config`, Vulkan, X11/Wayland, OpenSSL, ALSA, Fontconfig, bzip2, lzma e pacotes de desenvolvimento `ffmpeg` (veja [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml)).

```bash
git clone https://github.com/neondeex/atlas-filemanager.git
cd atlas-filemanager

cargo run --release          # compilar e iniciar o Atlas
cargo check --workspace      # checar tipos do workspace
cargo test --workspace       # executar todos os testes
```

O primeiro build compila o GPUI e leva alguns minutos. Aliases úteis estão em [`.cargo/config.toml`](../../.cargo/config.toml); sobre limites da edição Free, veja [Build editions](../../docs/build-editions.md).

<br>

## Estrutura do projeto

| Caminho | Responsabilidade |
|---|---|
| `crates/atlas-model` | Tipos compartilhados, configurações e estado da aplicação |
| `crates/atlas-core` | Sistema de arquivos, busca, pré-visualização, conversão local, compactados, nuvem e rede |
| `crates/atlas-ui` | Interface GPUI: visualizações, overlays, arrastar e soltar, temas e traduções |
| `crates/atlas-win-space` | Analisador de espaço em disco e limpeza para Windows |
| `crates/atlas-search-service` | Serviço de busca indexada em segundo plano |
| `extensions/` | Extensões oficiais declarativas e sidecar (ícones, miniaturas, Pandoc, Opus, nuvem) |
| `vendor/` | Forks com patches do GPUI e `gpui-component` (Apache-2.0) |
| `docs/` | Guias de arquitetura, edições de build e documentação do SDK de extensões |

Consulte [ARCHITECTURE.md](../../ARCHITECTURE.md) para regras de dependências e [docs/extensions.md](../../docs/extensions.md) para criar extensões.

<br>

## Contribuir

Relatos de bugs, traduções e pull requests são bem-vindos.

- Leia [CONTRIBUTING.md](../../CONTRIBUTING.md) e o [Código de Conduta](../../CODE_OF_CONDUCT.md) antes de abrir um PR.
- Abra uma [issue](https://github.com/neondeex/atlas-filemanager/issues) para relatar bugs ou sugerir mudanças.
- Participe do [Discord](https://discord.gg/aeAvQ27bgG) para conversar e opinar no roadmap.
- Para reportar vulnerabilidades com privacidade, veja [SECURITY.md](../../SECURITY.md).

## License

Atlas é licenciado sob a **[GNU AGPL v3.0 ou posterior](../../LICENSE)**. Componentes de terceiros mantêm suas licenças próprias; consulte [NOTICE](../../NOTICE) e [`legal/THIRD-PARTY-NOTICES.txt`](../../legal/THIRD-PARTY-NOTICES.txt).

O nome e o logotipo Atlas não são cobertos pela licença AGPL.
