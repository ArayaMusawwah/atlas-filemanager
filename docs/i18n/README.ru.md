<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <b>Русский</b>
</p>

<div align="center">

<a href="https://atlasnative.com">
  <img src="../images/readme/hero.png" alt="Atlas — Нативный файловый менеджер с GPU-ускорением на Rust и GPUI" width="100%">
</a>

# Atlas

**Файловый менеджер со скоростью мысли.**

Нативный, ускоренный на GPU, local-first файловый менеджер для **Windows** и **Linux**. Написан с нуля на **Rust** и **[GPUI](https://www.gpui.rs/)**.

<p>
  <a href="https://apps.microsoft.com/detail/9MX95D1GDMR3"><img src="https://img.shields.io/badge/Microsoft_Store-Windows_10_%7C_11-0078D4?style=for-the-badge&logo=microsoft&logoColor=white" alt="Скачать в Microsoft Store"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/badge/Пакеты_Linux-APT_%C2%B7_DNF_%C2%B7_AUR_%C2%B7_AppImage-FF5A1F?style=for-the-badge&logo=linux&logoColor=white" alt="Скачать для Linux"></a>
  <a href="https://atlasnative.com"><img src="https://img.shields.io/badge/atlasnative.com-141416?style=for-the-badge&logo=googlechrome&logoColor=white" alt="Официальный сайт"></a>
  <a href="https://discord.gg/aeAvQ27bgG"><img src="https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord"></a>
</p>

<p>
  <a href="https://github.com/neondeex/atlas-filemanager/releases/latest"><img src="https://img.shields.io/github/v/release/neondeex/atlas-filemanager?style=flat-square&label=release&labelColor=141416&color=ff5a1f" alt="Последний релиз"></a>
  <a href="https://github.com/neondeex/atlas-filemanager/stargazers"><img src="https://img.shields.io/github/stars/neondeex/atlas-filemanager?style=flat-square&labelColor=141416&color=ff9a5c" alt="Звёзды GitHub"></a>
  <img src="https://img.shields.io/badge/Built_with-Rust_%2B_GPUI-141416?style=flat-square&logo=rust&logoColor=ff5a1f" alt="Rust + GPUI">
  <img src="https://img.shields.io/badge/Платформы-Windows_%7C_Linux-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="Платформы: Windows и Linux">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/Лицензия-AGPL--3.0--or--later-141416?style=flat-square&labelColor=141416&color=2c2c30" alt="AGPL-3.0-or-later"></a>
</p>

</div>

<br>

<table>
  <tr>
    <td width="33%" valign="top">
      <strong>GPU-ускорение и мгновенный отклик</strong><br>
      Каждый пиксель отрисовывается на GPU с помощью Rust и GPUI. Открывает папку со 100 000 файлов за <strong>48 мс</strong>, тёплый запуск — <strong>53 мс</strong>, плавная прокрутка на максимальной частоте экрана.
    </td>
    <td width="33%" valign="top">
      <strong>100% Local-First</strong><br>
      Ваши файлы не покидают компьютер. Конвертируйте изображения, видео, аудио и документы офлайн, открывайте архивы без распаковки, запирайте приватные папки паролем и подключайте облако или NAS только по желанию.
    </td>
    <td width="33%" valign="top">
      <strong>Создан для продвинутых пользователей</strong><br>
      Пять режимов просмотра на панель, разделение перетаскиванием вкладок с <strong>автовосстановлением открытых вкладок и сессий</strong>, индексированный нечёткий поиск за <strong>9 мс</strong>, контекстные меню с поиском, палитра команд, Drop Zone, живые темы и расширения.
    </td>
  </tr>
</table>

<br>

## Официальный тизер

<div align="center">
  <a href="https://atlasnative.com/media/atlas-teaser.mp4">
    <img src="../images/readme/teaser.webp" alt="Смотреть официальный тизер Atlas (2:28, 1080p60)" width="100%">
  </a>
  <p>
    <sub>
      Нажмите, чтобы воспроизвести <strong>официальный тизер 2:28 (1080p60)</strong> напрямую, или посмотрите в режиме кинотеатра на <a href="https://atlasnative.com"><strong>atlasnative.com</strong></a>.
    </sub>
  </p>
</div>

<br>

## Производительность и бенчмарки

Atlas построен на нативных примитивах ОС — переборе ядра `NtQueryDirectoryFile`, O(1) виртуализированном рендеринге, параллельном `CopyFile2` с учётом задержек диска и атомарных операциях метаданных NTFS.

<div align="center">
  <a href="https://atlasnative.com/benchmarks">
    <img src="../images/readme/benchmarks.png" alt="Измеренные бенчмарки Atlas на Windows 11 в сравнении с Проводником Windows" width="100%">
  </a>
</div>

<details>
<summary><strong>Полные результаты бенчмарков и методика тестирования (Windows 11)</strong></summary>

<br>

Все значения — медианы по 3–5 запускам на **Windows 11** (`AMD Ryzen 7 5800X`, `NVIDIA GeForce RTX 3070`, локальный NVMe SSD, сборка `release-perf`). Результаты зависят от железа, накопителя и антивируса. Полный отчёт доступен на [atlasnative.com/benchmarks](https://atlasnative.com/benchmarks).

| Операция | Atlas | Проводник Windows | Ускорение |
|---|---:|---:|---:|
| **Тёплое открытие окна** (первый кадр / полное окно) | **53 мс** / **97 мс** | — | ~100 мс всего |
| **Холодный запуск процесса** (WARP fast-boot → переход на GPU) | **155 мс** | — | 161 мс с предпросмотром |
| **Сырой перебор ядра** (100 000 файлов, `NtQueryDirectoryFile`) | **37 мс** | — | — |
| **Открытие и сортировка 100 000 файлов** (полный UI) | **48 мс** | 5 000 мс+ | **в 100×+ быстрее** |
| **Перемещение на одном томе** (128 МиБ, переименование NTFS) | **0,45 мс** (`<1 мс`) | 12,6 мс | **в 28× быстрее** |
| **Копирование 2 000 мелких файлов по 4 КиБ** (параллельный `CopyFile2`) | **356 мс** | 1 979 мс | **в 5,6× быстрее** |
| **Быстрое безвозвратное удаление** (2 000 файлов параллельно) | **119 мс** | 617 мс | **в 5,2× быстрее** |
| **Копирование файла 128 МиБ** (`3 360 МиБ/с`) | **38 мс** | 67 мс | **в 1,8× быстрее** |

</details>

<br>

## Ключевые возможности

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-views.webp" alt="Пять режимов просмотра: Сетка, Список, Таблица, Колонки Миллера и Дерево" width="100%">
      <p><strong>Пять режимов просмотра для каждой панели</strong><br>
      Переключайтесь между <strong>Сеткой</strong>, <strong>Списком</strong>, <strong>Таблицей</strong>, <strong>Колонками Миллера</strong> и <strong>Деревом</strong>. Каждая вкладка и панель хранит свой вид.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-tabs.webp" alt="Вкладки и разделение панелей перетаскиванием" width="100%">
      <p><strong>Вкладки, разделение панелей и восстановление сессии</strong><br>
      Перетащите любую вкладку для горизонтального или вертикального разделения и продолжайте с того же места — открытые вкладки и разделённые панели <strong>автоматически сохраняются и восстанавливаются</strong> при перезапуске (а закрытые вкладки открываются по <kbd>Ctrl+Shift+T</kbd>).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-search.webp" alt="Мгновенный индексированный нечёткий поиск за 9 мс" width="100%">
      <p><strong>Мгновенный нечёткий поиск по индексу</strong><br>
      Фоновая служба находит файлы среди миллионов путей за миллисекунды прямо при вводе — плюс быстрый переход к папке (<kbd>Ctrl+K</kbd>) и палитра команд (<kbd>Ctrl+Shift+P</kbd>).</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-preview.webp" alt="Мгновенный предпросмотр по пробелу" width="100%">
      <p><strong>Нажмите Пробел — откроется предпросмотр</strong><br>
      Клавиша <kbd>Space</kbd> мгновенно показывает изображения, видео, аудио, PDF, документы Office, код с подсветкой синтаксиса и архивы.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-archives.webp" alt="Открытие ZIP, RAR, 7z, TAR и ISO как обычных папок" width="100%">
      <p><strong>Архивы открываются как папки</strong><br>
      Просматривайте, ищите и открывайте предпросмотр внутри <strong>ZIP, RAR, 7z, TAR</strong> и <strong>ISO</strong> напрямую без распаковки.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-storage.webp" alt="Визуальный анализатор диска и безопасная очистка" width="100%">
      <p><strong>Визуальное освобождение места на диске</strong><br>
      Наглядно смотрите, что занимает место на каждом диске, и безопасно очищайте гигабайты за один проход.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-network.webp" alt="Облака и сетевые серверы в одной боковой панели" width="100%">
      <p><strong>Все серверы в одной боковой панели</strong><br>
      Подключайте <strong>Google Drive, OneDrive, Dropbox</strong> и провайдеры rclone наряду с нативным <strong>SMB</strong> (<code>\\server\share</code>), <strong>SFTP, FTP</strong> и <strong>WebDAV</strong> — как локальные диски.</p>
    </td>
    <td width="50%" valign="top">
      <img src="../images/readme/3d-details.webp" alt="Цветные теги, папки под паролем и локальная конвертация" width="100%">
      <p><strong>Теги, пароли и офлайн-конвертация</strong><br>
      Организуйте файлы цветными тегами и профилями, защищайте приватные папки паролем и конвертируйте форматы локально без отправки в сеть.</p>
    </td>
  </tr>
</table>

<div align="center">
  <img src="../images/readme/bento-extras.png" alt="Контекстные меню с поиском, радиальный конвертер, живые темы и Drop Zone" width="100%">
  <p><sub><strong>Контекстные меню с поиском</strong> (включая нативное меню Windows), <strong>радиальный локальный конвертер</strong>, <strong>живые светлые/тёмные темы + наборы иконок VS Code</strong> и <strong>постоянная Drop Zone</strong>.</sub></p>
</div>

<details>
<summary><strong>Посмотреть реальные скриншоты на Windows 11 (2560×1440)</strong></summary>

<br>

<table>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-01-split.png" alt="Разделённые панели и вкладки" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-02-search.png" alt="Поиск по подпапкам и предпросмотр PDF" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-03-preview-img.png" alt="Панель предпросмотра изображений" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-04-convert.png" alt="Радиальный выбор формата для локальной конвертации" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-05-palette.png" alt="Палитра команд" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-06-tree.png" alt="Древовидный просмотр" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-07-archive.png" alt="Просмотр внутри ZIP-архива" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-08-cloud.png" alt="Добавление SFTP, SMB, WebDAV и облачных дисков" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="../images/screenshots/atlas-store-09-theme.png" alt="Живое переключение тем" width="100%"></td>
    <td width="50%"><img src="../images/screenshots/atlas-store-10-settings.png" alt="Настройки с поиском и интеграция Win+E" width="100%"></td>
  </tr>
</table>

</details>

<br>

## Установка

### Windows 10 / 11

- **Microsoft Store (рекомендуется):** [Установить Atlas из Microsoft Store](https://apps.microsoft.com/detail/9MX95D1GDMR3) — бесплатно, с автоматическими обновлениями. Опциональная интеграция <kbd>Win+E</kbd> аккуратно восстанавливает Проводник при удалении.

### Linux (`x86_64`)

Подписанные нативные репозитории для **APT, DNF, Pacman, Zypper**, а также **AUR**, **AppImage** и **Nix**:

```bash
# Универсальный установщик (APT · DNF · Pacman · Zypper)
curl -fsSL https://neondeex.github.io/atlas-filemanager/install-linux.sh | sudo bash
```

```bash
# Arch Linux (AUR)
paru -S atlas-filemanager-bin
```

- **AppImage и пакеты:** Скачать в [GitHub Releases](https://github.com/neondeex/atlas-filemanager/releases/latest)
- **Подписанные репозитории и GPG:** [neondeex.github.io/atlas-filemanager](https://neondeex.github.io/atlas-filemanager/)
- **Nix:** В корне репозитория доступен `flake.nix`.

> **Платформы:** Windows 10/11 и Linux доступны уже сейчас; macOS находится в планах.
>
> **Бесплатно и с открытым исходным кодом:** Atlas бесплатен навсегда и не требует аккаунта. Необязательная разовая **Founding License** снимает расширенные лимиты (больше панелей, профилей, облачных подключений, дневных конвертаций и пакетного переименования) и поддерживает независимую разработку — подробнее на [atlasnative.com/#pricing](https://atlasnative.com/#pricing).

<br>

## Горячие клавиши

Любое сочетание клавиш можно найти и переназначить в Настройках (<kbd>Ctrl+,</kbd>).

| Сочетание | Действие |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | Палитра команд |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | Перейти к папке (нечёткий поиск) |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Фокус и выделение адресной строки |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | Новая / закрыть / восстановить вкладку |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd>, <kbd>Ctrl</kbd>+<kbd>1</kbd>–<kbd>9</kbd> | Переключение вкладок |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | Разделить горизонтально / вертикально |
| <kbd>F6</kbd>, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>←</kbd><kbd>→</kbd><kbd>↑</kbd><kbd>↓</kbd> | Перемещение фокуса между панелями |
| <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> / <kbd>Alt</kbd>+<kbd>↑</kbd> | Назад / вперёд / родительская папка |
| <kbd>Ctrl</kbd>+<kbd>F</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Фильтр папки / поиск в подпапках |
| <kbd>Space</kbd>, <kbd>Ctrl</kbd>+<kbd>I</kbd> | Быстрый предпросмотр / инспектор |
| <kbd>F2</kbd> | Переименование / пакетное переименование |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | Отменить / повторить файловые операции |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> | Локальный конвертер форматов |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Настройки |

<br>

## Сборка из исходников

**Требования:** [Rust](https://rustup.rs/) (точная версия тулчейна закреплена в [`rust-toolchain.toml`](../../rust-toolchain.toml) и выбирается `cargo` автоматически).

- **Windows 10/11:** Visual Studio Build Tools (MSVC + Windows SDK).
- **Linux:** `clang`, `pkg-config`, Vulkan, X11/Wayland, OpenSSL, ALSA, Fontconfig, bzip2, lzma и dev-пакеты `ffmpeg` (точный список для `apt` — в [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml)).

```bash
git clone https://github.com/neondeex/atlas-filemanager.git
cd atlas-filemanager

cargo run --release          # собрать и запустить Atlas
cargo check --workspace      # проверить типы во всём workspace
cargo test --workspace       # запустить все тесты
```

Первая сборка компилирует GPUI и занимает несколько минут. Полезные алиасы находятся в [`.cargo/config.toml`](../../.cargo/config.toml). Чтобы протестировать опциональные ограничения Free-версии, см. [Build editions](../build-editions.md).

<br>

## Структура проекта

| Путь | Назначение |
|---|---|
| `crates/atlas-model` | Общие типы данных, настройки и состояние приложения |
| `crates/atlas-core` | Файловая система, поиск, предпросмотр, локальная конвертация, архивы, облако и сеть |
| `crates/atlas-ui` | Десктопный UI на GPUI: виды, оверлеи, drag &amp; drop, темы и локализация |
| `crates/atlas-win-space` | Движок анализа и очистки диска для Windows |
| `crates/atlas-search-service` | Фоновая служба индексированного поиска |
| `extensions/` | Официальные декларативные и sidecar-расширения |
| `vendor/` | Пропатченные форки GPUI и `gpui-component` (Apache-2.0) |
| `docs/` | Руководства по архитектуре, редакциям сборки и SDK расширений |

Подробности правил зависимостей см. в [ARCHITECTURE.md](../../ARCHITECTURE.md), а руководство по созданию расширений — в [docs/extensions.md](../extensions.md).

<br>

## Участие в разработке

Сообщения об ошибках, идеи, переводы и pull request'ы всегда приветствуются.

- Перед открытием PR ознакомьтесь с [CONTRIBUTING.md](../../CONTRIBUTING.md) и [Кодексом поведения](../../CODE_OF_CONDUCT.md).
- Создайте [issue](https://github.com/neondeex/atlas-filemanager/issues) для обсуждения крупных изменений или отчёта об ошибке.
- Присоединяйтесь к [Discord](https://discord.gg/aeAvQ27bgG), чтобы пообщаться с разработчиками и проголосовать за дорожную карту.
- О проблемах безопасности сообщайте приватно согласно [SECURITY.md](../../SECURITY.md).

## License

Atlas распространяется под лицензией **[GNU AGPL v3.0 или новее](../../LICENSE)**. Сторонние компоненты сохраняют собственные лицензии; см. [NOTICE](../../NOTICE) и [`legal/THIRD-PARTY-NOTICES.txt`](../../legal/THIRD-PARTY-NOTICES.txt).

Название и логотип Atlas не подпадают под действие лицензии AGPL.
