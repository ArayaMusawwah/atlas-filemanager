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

<div align="center">

<a href="https://atlasnative.com">
  <img src="../images/readme/hero.png" alt="Atlas — Gerenciador de arquivos nativo acelerado por GPU criado em Rust e GPUI" width="100%">
</a>

# Atlas

**O gerenciador de arquivos na velocidade do pensamento.**

Um gerenciador de arquivos nativo, acelerado por GPU e local-first para **Windows** e **Linux**. Construído do zero com **Rust** e **[GPUI](https://www.gpui.rs/)**.

<p>
  <a href="https://apps.microsoft.com/detail/9MX95D1GDMR3"><img src="https://img.shields.io/badge/Microsoft_Store-Windows_10_%7C_11-0078D4?style=for-the-badge&logo=microsoft&logoColor=white" alt="Baixar na Microsoft Store"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/badge/Pacotes_Linux-APT_%C2%B7_DNF_%C2%B7_AUR_%C2%B7_AppImage-FF5A1F?style=for-the-badge&logo=linux&logoColor=white" alt="Baixar para Linux"></a>
  <a href="https://atlasnative.com"><img src="https://img.shields.io/badge/atlasnative.com-141416?style=for-the-badge&logo=googlechrome&logoColor=white" alt="Site oficial"></a>
  <a href="https://discord.gg/aeAvQ27bgG"><img src="https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord"></a>
</p>

<p>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/github/v/release/neondeex/atlas-filemanager?style=flat-square&label=release&labelColor=141416&color=ff5a1f" alt="Última versão"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/stargazers"><img src="https://img.shields.io/github/stars/neondeex/atlas-filemanager?style=flat-square&labelColor=141416&color=ff9a5c" alt="GitHub Stars"></a>
  <img src="https://img.shields.io/badge/Feito_com-Rust_%2B_GPUI-141416?style=flat-square&logo=rust&logoColor=ff5a1f" alt="Rust + GPUI">
  <img src="https://img.shields.io/badge/Plataformas-Windows_%7C_Linux-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="Plataformas: Windows e Linux">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/Licen%C3%A7a-AGPL--3.0--or--later-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="AGPL-3.0-or-later"></a>
</p>

</div>

<br>

<table>
  <tr>
    <td width="33%" valign="top">
      <strong>Acelerado por GPU e instantâneo</strong><br>
      Cada pixel é renderizado na GPU com Rust e GPUI. Abre uma pasta com 100.000 arquivos em <strong>48 ms</strong>, inicia a quente em <strong>53 ms</strong> e rola com fluidez na taxa máxima do seu monitor.
    </td>
    <td width="33%" valign="top">
      <strong>100% Local-First</strong><br>
      Seus arquivos nunca saem do PC. Converta imagens, vídeo, áudio e documentos offline, navegue em arquivos compactados sem extrair, proteja pastas com senha e monte nuvem ou NAS apenas quando quiser.
    </td>
    <td width="33%" valign="top">
      <strong>Feito para usuários avançados</strong><br>
      Cinco modos de exibição por painel, abas com divisão ao arrastar e <strong>restauração automática de abas abertas</strong>, busca difusa indexada em <strong>9 ms</strong>, menus contextuais pesquisáveis, paleta de comandos, Drop Zone, temas ao vivo e extensões oficiais.
    </td>
  </tr>
</table>

<br>

## Teaser oficial

<div align="center">
  <a href="https://atlasnative.com/media/atlas-teaser.mp4">
    <img src="../images/readme/teaser.webp" alt="Assistir ao teaser oficial do Atlas de 2:28 em 1080p60" width="100%">
  </a>
  <p>
    <sub>
      Clique para reproduzir o <strong>teaser oficial de 2:28 (1080p60)</strong> diretamente, ou assista no modo cinema em <a href="https://atlasnative.com"><strong>atlasnative.com</strong></a>.
    </sub>
  </p>
</div>

<br>

## Desempenho e Benchmarks

O Atlas é construído sobre primitivas nativas do sistema — enumeração de kernel `NtQueryDirectoryFile`, renderização virtualizada O(1), cópia paralela `CopyFile2` sensível à latência e operações atômicas de metadados NTFS.

<div align="center">
  <a href="https://atlasnative.com/benchmarks">
    <img src="../images/readme/benchmarks.png" alt="Benchmarks medidos do Atlas no Windows 11 em comparação ao Explorador de Arquivos" width="100%">
  </a>
</div>

<details>
<summary><strong>Detalhamento completo dos benchmarks e metodologia (Windows 11)</strong></summary>

<br>

Todos os números são medianas de 3 a 5 execuções no **Windows 11** (`AMD Ryzen 7 5800X`, `NVIDIA GeForce RTX 3070`, SSD NVMe local, build `release-perf`). Resultados variam conforme hardware, armazenamento e antivírus. Veja o relatório completo em [atlasnative.com/benchmarks](https://atlasnative.com/benchmarks).

| Operação | Atlas | Explorador do Windows | Ganho |
|---|---:|---:|---:|
| **Abertura a quente** (primeiro frame / janela completa) | **53 ms** / **97 ms** | — | ~100 ms ponta a ponta |
| **Inicialização a frio** (WARP fast-boot → troca para GPU) | **155 ms** | — | 161 ms com pré-visualização |
| **Enumeração bruta de kernel** (100.000 arquivos, `NtQueryDirectoryFile`) | **37 ms** | — | — |
| **Abrir e ordenar 100.000 arquivos** (UI completa) | **48 ms** | 5.000 ms+ | **100×+ mais rápido** |
| **Mover no mesmo volume** (128 MiB, metadados NTFS) | **0,45 ms** (`<1 ms`) | 12,6 ms | **28× mais rápido** |
| **Copiar 2.000 arquivos pequenos de 4 KiB** (`CopyFile2` paralelo) | **356 ms** | 1.979 ms | **5,6× mais rápido** |
| **Exclusão permanente rápida** (2.000 arquivos em paralelo) | **119 ms** | 617 ms | **5,2× mais rápido** |
| **Copiar arquivo único de 128 MiB** (`3.360 MiB/s`) | **38 ms** | 67 ms | **1,8× mais rápido** |

</details>

<br>

## Recursos em destaque

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-views.webp" alt="Cinco visualizações: Grade, Lista, Detalhes, Colunas Miller e Árvore" width="100%">
      <p><strong>Cinco visualizações, por painel</strong><br>
      Alterne entre <strong>Grade</strong>, <strong>Lista</strong>, <strong>Detalhes</strong>, <strong>Colunas Miller</strong> e <strong>Árvore</strong>. Cada aba e painel dividido lembra seu próprio layout.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-tabs.webp" alt="Abas e divisão de painéis ao arrastar" width="100%">
      <p><strong>Abas, painéis divididos e restauração de sessão</strong><br>
      Arraste qualquer aba para dividir na horizontal ou vertical e continue exatamente de onde parou — suas abas abertas e layouts divididos são <strong>salvos e restaurados automaticamente</strong> ao reiniciar (além de <kbd>Ctrl+Shift+T</kbd> para reabrir abas fechadas).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-search.webp" alt="Busca difusa indexada em 9 ms" width="100%">
      <p><strong>Busca difusa indexada instantânea</strong><br>
      Um serviço em segundo plano encontra arquivos entre milhões de caminhos em milissegundos enquanto você digita — além de <kbd>Ctrl+K</kbd> para ir à pasta e <kbd>Ctrl+Shift+P</kbd> para a paleta de comandos.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-preview.webp" alt="Pré-visualização instantânea com Espaço" width="100%">
      <p><strong>Pressione Espaço e visualize tudo</strong><br>
      Aperte <kbd>Space</kbd> para pré-visualizar na hora imagens, vídeo, áudio, PDFs, documentos Office, código com destaque de sintaxe e arquivos compactados.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-archives.webp" alt="Abrir ZIP, RAR, 7z, TAR e ISO como pastas" width="100%">
      <p><strong>Abra compactados como pastas</strong><br>
      Navegue, pesquise e visualize o conteúdo de <strong>ZIP, RAR, 7z, TAR</strong> e <strong>ISO</strong> diretamente sem precisar extrair.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-storage.webp" alt="Analisador visual de espaço em disco e limpeza segura" width="100%">
      <p><strong>Recupere espaço em disco visualmente</strong><br>
      Veja exatamente o que ocupa cada unidade com o analisador interativo e libere gigabytes com segurança em uma única passada.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-network.webp" alt="Nuvem e servidores de rede em uma só barra lateral" width="100%">
      <p><strong>Todos os servidores em uma barra lateral</strong><br>
      Conecte <strong>Google Drive, OneDrive, Dropbox</strong> e provedores rclone junto ao <strong>SMB</strong> nativo (<code>\\servidor\compartilhamento</code>), <strong>SFTP, FTP</strong> e <strong>WebDAV</strong>, montados como discos locais.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-details.webp" alt="Tags coloridas, pastas com senha e conversão offline" width="100%">
      <p><strong>Tags, bloqueio e conversão offline</strong><br>
      Organize com etiquetas coloridas e perfis, proteja pastas privadas com senha e converta formatos localmente sem enviar nenhum byte para a nuvem.</p>
    </td>
  </tr>
</table>

<div align="center">
  <img src="../images/readme/bento-extras.png" alt="Menus contextuais pesquisáveis, conversor radial local, temas ao vivo e Drop Zone" width="100%">
  <p><sub><strong>Menus contextuais pesquisáveis</strong> (incluindo o menu shell nativo do Windows), <strong>conversor radial local</strong>, <strong>temas claro/escuro ao vivo + pacotes de ícones do VS Code</strong> e <strong>Drop Zone persistente</strong>.</sub></p>
</div>

<details>
<summary><strong>Explorar capturas reais no Windows 11 (2560×1440)</strong></summary>

<br>

<table>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-01-split.png" alt="Painéis divididos e abas" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-02-search.png" alt="Busca em subpastas com pré-visualização de PDF" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-03-preview-img.png" alt="Painel de pré-visualização de imagem" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-04-convert.png" alt="Seletor radial de conversão local" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-05-palette.png" alt="Paleta de comandos pesquisável" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-06-tree.png" alt="Visualização em árvore" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-07-archive.png" alt="Navegação dentro de arquivos ZIP" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-08-cloud.png" alt="Conexão SFTP, SMB, WebDAV e nuvem" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-09-theme.png" alt="Temas claro e escuro ao vivo" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-10-settings.png" alt="Configurações pesquisáveis e integração Win+E" width="100%"></td>
  </tr>
</table>

</details>

<br>

## Instalação

### Windows 10 / 11

- **Microsoft Store (recomendado):** [Baixar o Atlas na Microsoft Store](https://apps.microsoft.com/detail/9MX95D1GDMR3) — gratuito com atualizações automáticas. Integração opcional com <kbd>Win+E</kbd> que restaura o Explorador do Windows automaticamente ao desinstalar.

### Linux (`x86_64`)

Repositórios nativos assinados para **APT, DNF, Pacman, Zypper**, além de **AUR**, **AppImage** e **Nix**:

```bash
# Instalador universal (APT · DNF · Pacman · Zypper)
curl -fsSL https://neondeex.github.io/atlas-filemanager/install-linux.sh | sudo bash
```

```bash
# Arch Linux (AUR)
paru -S atlas-filemanager-bin
```

- **AppImage e pacotes:** Baixe em [GitHub Releases](https://github.com/neondeex/atlas-filemanager/releases/latest)
- **Repositórios assinados e GPG:** [neondeex.github.io/atlas-filemanager](https://neondeex.github.io/atlas-filemanager/)
- **Nix:** O repositório inclui `flake.nix` na raiz.

> **Plataformas:** Windows 10/11 e Linux disponíveis hoje; macOS está no roadmap.
>
> **Gratuito e Código Aberto:** O Atlas é gratuito para sempre, sem necessidade de conta. Uma **Founding License** opcional (pagamento único) libera limites maiores (mais painéis, perfis, conexões de nuvem, conversões diárias e renomeação em lote) e apoia o desenvolvimento independente — veja [atlasnative.com/#pricing](https://atlasnative.com/#pricing).

<br>

## Atalhos de teclado

Todos os atalhos podem ser pesquisados e reatribuídos em Configurações (<kbd>Ctrl+,</kbd>).

| Atalho | Ação |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | Paleta de comandos |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | Ir para pasta (busca difusa) |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Focar e selecionar barra de endereço |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | Nova / fechar / reabrir aba |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd>, <kbd>Ctrl</kbd>+<kbd>1</kbd>–<kbd>9</kbd> | Alternar abas |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | Dividir horizontal / verticalmente |
| <kbd>F6</kbd>, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>←</kbd><kbd>→</kbd><kbd>↑</kbd><kbd>↓</kbd> | Mover foco entre painéis |
| <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> / <kbd>Alt</kbd>+<kbd>↑</kbd> | Voltar / avançar / pasta superior |
| <kbd>Ctrl</kbd>+<kbd>F</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Filtrar pasta / buscar em subpastas |
| <kbd>Space</kbd>, <kbd>Ctrl</kbd>+<kbd>I</kbd> | Pré-visualização rápida / inspetor |
| <kbd>F2</kbd> | Renomear / renomeação em lote |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | Desfazer / refazer operações |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> | Conversor local de formatos |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Configurações |

<br>

## Compilar a partir do código-fonte

**Requisitos:** [Rust](https://rustup.rs/) (a toolchain exata está fixada em [`rust-toolchain.toml`](../../rust-toolchain.toml) e é selecionada automaticamente pelo `cargo`).

- **Windows 10/11:** Visual Studio Build Tools (MSVC + Windows SDK).
- **Linux:** `clang`, `pkg-config`, Vulkan, X11/Wayland, OpenSSL, ALSA, Fontconfig, bzip2, lzma e pacotes de desenvolvimento do `ffmpeg` (veja a lista exata `apt` em [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml)).

```bash
git clone https://github.com/neondeex/atlas-filemanager.git
cd atlas-filemanager

cargo run --release          # compilar e executar o Atlas
cargo check --workspace      # verificar tipos de todo o workspace
cargo test --workspace       # executar todos os testes
```

A primeira compilação constrói o GPUI e leva alguns minutos. Aliases úteis estão em [`.cargo/config.toml`](../../.cargo/config.toml). Para testar os limites opcionais da edição Free, veja [Build editions](../build-editions.md).

<br>

## Estrutura do projeto

| Caminho | Responsabilidade |
|---|---|
| `crates/atlas-model` | Tipos compartilhados, configurações e estado da aplicação |
| `crates/atlas-core` | Sistema de arquivos, busca, pré-visualização, conversão local, arquivos compactados, nuvem e rede |
| `crates/atlas-ui` | Interface desktop GPUI: visualizações, overlays, arrastar e soltar, temas e i18n |
| `crates/atlas-win-space` | Motor de análise e limpeza de disco no Windows |
| `crates/atlas-search-service` | Serviço de busca indexada em segundo plano |
| `extensions/` | Extensões oficiais declarativas e sidecar |
| `vendor/` | Forks modificados do GPUI e `gpui-component` (Apache-2.0) |
| `docs/` | Guias de arquitetura, edições de build e documentação de extensões |

Leia [ARCHITECTURE.md](../../ARCHITECTURE.md) para regras de dependências e [docs/extensions.md](../extensions.md) para criar sua própria extensão.

<br>

## Contribuir

Relatos de bugs, ideias, traduções e pull requests são sempre bem-vindos.

- Leia [CONTRIBUTING.md](../../CONTRIBUTING.md) e o [Código de Conduta](../../CODE_OF_CONDUCT.md) antes de abrir um PR.
- Abra uma [issue](https://github.com/neondeex/atlas-filemanager/issues) para discutir grandes mudanças ou relatar problemas.
- Entre no [Discord](https://discord.gg/aeAvQ27bgG) para conversar com os desenvolvedores e votar no roadmap.
- Para reportar vulnerabilidades de segurança em privado, consulte [SECURITY.md](../../SECURITY.md).

## License

O Atlas é licenciado sob a **[GNU AGPL v3.0 ou posterior](../../LICENSE)**. Componentes de terceiros mantêm suas próprias licenças; consulte [NOTICE](../../NOTICE) e [`legal/THIRD-PARTY-NOTICES.txt`](../../legal/THIRD-PARTY-NOTICES.txt).

O nome e o logotipo do Atlas não são cobertos pela licença AGPL.
