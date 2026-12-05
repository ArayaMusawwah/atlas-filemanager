<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <b>Français</b> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a>
</p>

<div align="center">

<a href="https://atlasnative.com">
  <img src="../images/readme/hero.png" alt="Atlas — Gestionnaire de fichiers natif accéléré par GPU construit avec Rust et GPUI" width="100%">
</a>

# Atlas

**Le gestionnaire de fichiers à la vitesse de la pensée.**

Un gestionnaire de fichiers natif, accéléré par GPU et local-first pour **Windows** et **Linux**. Conçu de zéro avec **Rust** et **[GPUI](https://www.gpui.rs/)**.

<p>
  <a href="https://apps.microsoft.com/detail/9MX95D1GDMR3"><img src="https://img.shields.io/badge/Microsoft_Store-Windows_10_%7C_11-0078D4?style=for-the-badge&logo=microsoft&logoColor=white" alt="Télécharger sur Microsoft Store"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/badge/Paquets_Linux-APT_%C2%B7_DNF_%C2%B7_AUR_%C2%B7_AppImage-FF5A1F?style=for-the-badge&logo=linux&logoColor=white" alt="Télécharger pour Linux"></a>
  <a href="https://atlasnative.com"><img src="https://img.shields.io/badge/atlasnative.com-141416?style=for-the-badge&logo=googlechrome&logoColor=white" alt="Site officiel"></a>
  <a href="https://discord.gg/aeAvQ27bgG"><img src="https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord"></a>
</p>

<p>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/github/v/release/neondeex/atlas-filemanager?style=flat-square&label=release&labelColor=141416&color=ff5a1f" alt="Dernière version"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/stargazers"><img src="https://img.shields.io/github/stars/neondeex/atlas-filemanager?style=flat-square&labelColor=141416&color=ff9a5c" alt="GitHub Stars"></a>
  <img src="https://img.shields.io/badge/Con%C3%A7u_avec-Rust_%2B_GPUI-141416?style=flat-square&logo=rust&logoColor=ff5a1f" alt="Rust + GPUI">
  <img src="https://img.shields.io/badge/Plateformes-Windows_%7C_Linux-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="Plateformes : Windows et Linux">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/Licence-AGPL--3.0--or--later-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="AGPL-3.0-or-later"></a>
</p>

</div>

<br>

<table>
  <tr>
    <td width="33%" valign="top">
      <strong>Accéléré par GPU &amp; instantané</strong><br>
      Chaque pixel est rendu sur le GPU avec Rust et GPUI. Ouvre un dossier de 100 000 fichiers en <strong>48 ms</strong>, démarre à chaud en <strong>53 ms</strong> et défile avec fluidité à la fréquence native de votre écran.
    </td>
    <td width="33%" valign="top">
      <strong>100 % Local-First</strong><br>
      Vos fichiers restent sur votre machine. Convertissez images, vidéos, audio et documents hors ligne, explorez les archives sans extraire, verrouillez vos dossiers privés et montez le cloud ou un NAS à la demande.
    </td>
    <td width="33%" valign="top">
      <strong>Pensé pour les utilisateurs exigeants</strong><br>
      Cinq vues par panneau, onglets glisser-pour-scinder avec <strong>restauration automatique des onglets ouverts</strong>, recherche floue indexée en <strong>9 ms</strong>, menus contextuels filtrables, palette de commandes, Drop Zone, thèmes en direct et extensions officielles.
    </td>
  </tr>
</table>

<br>

## Teaser officiel

<div align="center">
  <a href="https://atlasnative.com/media/atlas-teaser.mp4">
    <img src="../images/readme/teaser.webp" alt="Regarder le teaser officiel d'Atlas (2:28, 1080p60)" width="100%">
  </a>
  <p>
    <sub>
      Cliquez pour lire directement le <strong>teaser officiel de 2:28 (1080p60)</strong> ou regardez-le en mode cinéma sur <a href="https://atlasnative.com"><strong>atlasnative.com</strong></a>.
    </sub>
  </p>
</div>

<br>

## Performances & Benchmarks

Atlas repose sur les primitives natives du système : énumération noyau `NtQueryDirectoryFile`, rendu virtualisé O(1), copie parallèle `CopyFile2` adaptée au disque et opérations atomiques de métadonnées NTFS.

<div align="center">
  <a href="https://atlasnative.com/benchmarks">
    <img src="../images/readme/benchmarks.png" alt="Benchmarks mesurés d'Atlas sous Windows 11 face à l'Explorateur Windows" width="100%">
  </a>
</div>

<details>
<summary><strong>Détails complets des benchmarks et méthodologie (Windows 11)</strong></summary>

<br>

Toutes les valeurs sont des médianes sur 3 à 5 exécutions sous **Windows 11** (`AMD Ryzen 7 5800X`, `NVIDIA GeForce RTX 3070`, SSD NVMe local, build `release-perf`). Les résultats varient selon le matériel, le stockage et l'antivirus. Rapport complet sur [atlasnative.com/benchmarks](https://atlasnative.com/benchmarks).

| Opération | Atlas | Explorateur Windows | Gain |
|---|---:|---:|---:|
| **Ouverture à chaud** (premier rendu / fenêtre complète) | **53 ms** / **97 ms** | — | ~100 ms de bout en bout |
| **Lancement à froid** (WARP fast-boot → bascule GPU) | **155 ms** | — | 161 ms avec aperçu ouvert |
| **Énumération noyau brute** (100 000 fichiers, `NtQueryDirectoryFile`) | **37 ms** | — | — |
| **Ouvrir &amp; trier 100 000 fichiers** (chargement UI complet) | **48 ms** | 5 000 ms+ | **100×+ plus rapide** |
| **Déplacement sur même volume** (128 Mio, renommage NTFS) | **0,45 ms** (`<1 ms`) | 12,6 ms | **28× plus rapide** |
| **Copie de 2 000 petits fichiers de 4 Kio** (`CopyFile2` parallèle) | **356 ms** | 1 979 ms | **5,6× plus rapide** |
| **Suppression définitive rapide** (2 000 fichiers en parallèle) | **119 ms** | 617 ms | **5,2× plus rapide** |
| **Copie d'un fichier de 128 Mio** (`3 360 Mio/s`) | **38 ms** | 67 ms | **1,8× plus rapide** |

</details>

<br>

## Fonctionnalités clés

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-views.webp" alt="Cinq vues : Grille, Liste, Détails, Colonnes Miller et Arbre" width="100%">
      <p><strong>Cinq vues, configurables par panneau</strong><br>
      Passez librement entre <strong>Grille</strong>, <strong>Liste</strong>, <strong>Détails</strong>, <strong>Colonnes Miller</strong> et <strong>Arborescence</strong>. Chaque onglet et panneau conserve sa propre mise en page.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-tabs.webp" alt="Onglets et panneaux scindés par glisser-déposer" width="100%">
      <p><strong>Onglets, panneaux scindés &amp; restauration de session</strong><br>
      Glissez un onglet pour diviser horizontalement ou verticalement et reprenez exactement où vous en étiez — vos onglets ouverts et vos panneaux scindés sont <strong>automatiquement enregistrés et restaurés</strong> au redémarrage (plus <kbd>Ctrl+Shift+T</kbd> pour rouvrir un onglet fermé).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-search.webp" alt="Recherche floue indexée en 9 ms" width="100%">
      <p><strong>Recherche floue indexée en quelques millisecondes</strong><br>
      Un service d'indexation en arrière-plan retrouve vos fichiers parmi des millions de chemins au fil de la frappe, avec saut de dossier (<kbd>Ctrl+K</kbd>) et palette de commandes (<kbd>Ctrl+Shift+P</kbd>).</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-preview.webp" alt="Aperçu instantané avec la barre d'espace" width="100%">
      <p><strong>Appuyez sur Espace pour tout prévisualiser</strong><br>
      Appuyez sur <kbd>Espace</kbd> pour afficher instantanément images, vidéos, audio, PDF, documents Office, code coloré et archives.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-archives.webp" alt="Ouvrir ZIP, RAR, 7z, TAR et ISO comme des dossiers" width="100%">
      <p><strong>Ouvrez les archives comme des dossiers</strong><br>
      Parcourez, cherchez et prévisualisez directement dans <strong>ZIP, RAR, 7z, TAR</strong> et <strong>ISO</strong> sans rien extraire.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-storage.webp" alt="Analyseur visuel d'espace disque et nettoyage sûr" width="100%">
      <p><strong>Libérez votre espace disque visuellement</strong><br>
      Repérez immédiatement ce qui remplit chaque lecteur et nettoyez plusieurs gigaoctets en toute sécurité en un seul passage.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-network.webp" alt="Cloud et serveurs réseau dans une seule barre latérale" width="100%">
      <p><strong>Tous vos serveurs dans une barre latérale</strong><br>
      Connectez <strong>Google Drive, OneDrive, Dropbox</strong> et rclone aux côtés du <strong>SMB</strong> natif (<code>\\serveur\partage</code>), <strong>SFTP, FTP</strong> et <strong>WebDAV</strong> — montés comme des disques locaux.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-details.webp" alt="Étiquettes couleur, dossiers verrouillés et conversion locale" width="100%">
      <p><strong>Tags, verrouillage &amp; conversion hors ligne</strong><br>
      Classez par étiquettes couleur et profils, protégez vos dossiers privés par mot de passe et convertissez vos fichiers localement sans jamais rien téléverser.</p>
    </td>
  </tr>
</table>

<div align="center">
  <img src="../images/readme/bento-extras.png" alt="Menus contextuels filtrables, convertisseur radial local, thèmes en direct et Drop Zone" width="100%">
  <p><sub><strong>Menus contextuels filtrables</strong> (incluant le menu shell Windows), <strong>convertisseur radial local</strong>, <strong>thèmes clair/sombre en direct + packs d'icônes VS Code</strong> et <strong>Drop Zone persistante</strong>.</sub></p>
</div>

<details>
<summary><strong>Découvrir les captures réelles sous Windows 11 (2560×1440)</strong></summary>

<br>

<table>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-01-split.png" alt="Panneaux scindés et onglets" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-02-search.png" alt="Recherche dans les sous-dossiers et aperçu PDF" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-03-preview-img.png" alt="Aperçu d'image en direct" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-04-convert.png" alt="Sélecteur radial de conversion locale" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-05-palette.png" alt="Palette de commandes" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-06-tree.png" alt="Vue arborescente" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-07-archive.png" alt="Navigation dans les archives ZIP" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-08-cloud.png" alt="Connexion SFTP, SMB, WebDAV et cloud" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-09-theme.png" alt="Thèmes clair et sombre en direct" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-10-settings.png" alt="Paramètres filtrables et intégration Win+E" width="100%"></td>
  </tr>
</table>

</details>

<br>

## Installation

### Windows 10 / 11

- **Microsoft Store (recommandé) :** [Obtenir Atlas sur Microsoft Store](https://apps.microsoft.com/detail/9MX95D1GDMR3) — gratuit avec mises à jour automatiques. Intégration <kbd>Win+E</kbd> optionnelle qui restaure proprement l'Explorateur Windows lors de la désinstallation.

### Linux (`x86_64`)

Dépôts natifs signés pour **APT, DNF, Pacman, Zypper**, plus **AUR**, **AppImage** et **Nix** :

```bash
# Installateur universel (APT · DNF · Pacman · Zypper)
curl -fsSL https://neondeex.github.io/atlas-filemanager/install-linux.sh | sudo bash
```

```bash
# Arch Linux (AUR)
paru -S atlas-filemanager-bin
```

- **AppImage &amp; paquets :** Télécharger sur [GitHub Releases](https://github.com/neondeex/atlas-filemanager/releases/latest)
- **Dépôts signés &amp; GPG :** [neondeex.github.io/atlas-filemanager](https://neondeex.github.io/atlas-filemanager/)
- **Nix :** Un fichier `flake.nix` est inclus à la racine.

> **Plateformes :** Disponible dès maintenant sur Windows 10/11 et Linux ; macOS figure sur la feuille de route.
>
> **Gratuit &amp; Open Source :** Atlas est gratuit pour toujours, sans compte requis. Une **Founding License** optionnelle (paiement unique) débloque des limites étendues (plus de panneaux, profils, connexions cloud, conversions quotidiennes et renommage par lots) et soutient le développement indépendant — voir [atlasnative.com/#pricing](https://atlasnative.com/#pricing).

<br>

## Raccourcis clavier

Tous les raccourcis sont consultables et personnalisables dans les Paramètres (<kbd>Ctrl+,</kbd>).

| Raccourci | Action |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | Palette de commandes |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | Aller au dossier (recherche floue) |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Cibler et sélectionner la barre d'adresse |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | Nouvel onglet / fermer / rouvrir |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd>, <kbd>Ctrl</kbd>+<kbd>1</kbd>–<kbd>9</kbd> | Changer d'onglet |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | Scinder horizontalement / verticalement |
| <kbd>F6</kbd>, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>←</kbd><kbd>→</kbd><kbd>↑</kbd><kbd>↓</kbd> | Déplacer le focus entre les panneaux |
| <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> / <kbd>Alt</kbd>+<kbd>↑</kbd> | Précédent / suivant / dossier parent |
| <kbd>Ctrl</kbd>+<kbd>F</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Filtrer le dossier / rechercher dans les sous-dossiers |
| <kbd>Espace</kbd>, <kbd>Ctrl</kbd>+<kbd>I</kbd> | Aperçu rapide / inspecteur |
| <kbd>F2</kbd> | Renommer / renommage par lots |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | Annuler / rétablir |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> | Convertisseur de formats local |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Paramètres |

<br>

## Compiler depuis les sources

**Prérequis :** [Rust](https://rustup.rs/) (la toolchain exacte est verrouillée dans [`rust-toolchain.toml`](../../rust-toolchain.toml) et sélectionnée automatiquement par `cargo`).

- **Windows 10/11 :** Visual Studio Build Tools (MSVC + Windows SDK).
- **Linux :** `clang`, `pkg-config`, Vulkan, X11/Wayland, OpenSSL, ALSA, Fontconfig, bzip2, lzma et les paquets de développement `ffmpeg` (voir [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml) pour la liste exacte `apt`).

```bash
git clone https://github.com/neondeex/atlas-filemanager.git
cd atlas-filemanager

cargo run --release          # compiler et lancer Atlas
cargo check --workspace      # vérifier l'ensemble du workspace
cargo test --workspace       # exécuter tous les tests
```

La première compilation construit GPUI et prend quelques minutes. Des alias utiles se trouvent dans [`.cargo/config.toml`](../../.cargo/config.toml). Pour tester les limites optionnelles de l'édition Free, consultez [Build editions](../build-editions.md).

<br>

## Architecture du dépôt

| Chemin | Rôle |
|---|---|
| `crates/atlas-model` | Types partagés, paramètres et état applicatif |
| `crates/atlas-core` | Système de fichiers, recherche, aperçu, conversion locale, archives, cloud &amp; réseau |
| `crates/atlas-ui` | Interface GPUI : vues, fenêtres flottantes, glisser-déposer, thèmes et traductions |
| `crates/atlas-win-space` | Moteur d'analyse et de nettoyage disque sous Windows |
| `crates/atlas-search-service` | Service d'indexation de recherche en arrière-plan |
| `extensions/` | Extensions officielles déclaratives et sidecar |
| `vendor/` | Forks patchés de GPUI et `gpui-component` (Apache-2.0) |
| `docs/` | Guides d'architecture, éditions et SDK d'extensions |

Consultez [ARCHITECTURE.md](../../ARCHITECTURE.md) pour les règles de dépendances et [docs/extensions.md](../extensions.md) pour créer votre propre extension.

<br>

## Contribuer

Les signalements de bugs, idées, traductions et pull requests sont toujours les bienvenus.

- Lisez [CONTRIBUTING.md](../../CONTRIBUTING.md) et le [Code de conduite](../../CODE_OF_CONDUCT.md) avant d'ouvrir une PR.
- Ouvrez une [issue](https://github.com/neondeex/atlas-filemanager/issues) pour discuter des évolutions importantes ou signaler un bug.
- Rejoignez le [Discord](https://discord.gg/aeAvQ27bgG) pour échanger avec les développeurs et voter sur la feuille de route.
- Pour signaler une faille de sécurité en privé, consultez [SECURITY.md](../../SECURITY.md).

## License

Atlas est distribué sous licence **[GNU AGPL v3.0 ou ultérieure](../../LICENSE)**. Les composants tiers conservent leurs propres licences ; voir [NOTICE](../../NOTICE) et [`legal/THIRD-PARTY-NOTICES.txt`](../../legal/THIRD-PARTY-NOTICES.txt).

Le nom et le logo Atlas ne sont pas couverts par la licence AGPL.
