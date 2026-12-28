# rusttorrentclient

**BitTorrent for desktop, written in Rust.** A lightweight, portable client for `.torrent` files, magnet links and direct HTTP(S) downloads — with Windows, Linux and macOS builds.

[Website · English](https://unknowusertest.github.io/rust-bittorrent/) · [Сайт · Русский](https://unknowusertest.github.io/rust-bittorrent/ru/) · [GitHub](https://github.com/unknowusertest/rust-bittorrent)

## Скачать / Download

- [Windows x64 — rusttorrentclient-windows-x64.exe](https://github.com/unknowusertest/rust-bittorrent/releases/download/v0.1.0/rusttorrentclient-windows-x64.exe)
- [Linux x64 — rusttorrentclient-linux-x64](https://github.com/unknowusertest/rust-bittorrent/releases/download/v0.1.0/rusttorrentclient-linux-x64)
- [macOS arm64 — rusttorrentclient-macos-arm64](https://github.com/unknowusertest/rust-bittorrent/releases/download/v0.1.0/rusttorrentclient-macos-arm64)

Linux/macOS: after downloading, run `chmod +x <file>` if the executable bit was not preserved.

**Язык / Language:** [ru](#ru) · [en](#en)

![rusttorrentclient main window](screenshots/flat-dark.png)

---

## ru

### rusttorrentclient — лёгкий торрент-клиент для Windows, Linux и macOS на Rust

**Портативный BitTorrent-клиент и загрузчик файлов по прямым HTTP(S)-ссылкам для Windows, Linux и macOS.** Один исполняемый файл, без установки, без рекламы, без телеметрии и без встроенного каталога раздач. Внутри одного окна — интерфейс на Tauri 2 + Svelte 5, движок торрентов `librqbit` и HTTP-загрузчик `reqwest`.

[Сайт на русском](https://unknowusertest.github.io/rust-bittorrent/ru/) · [English version](#en)

#### Почему rusttorrentclient

- **Три источника загрузок в одном окне.** `.torrent`-файлы, magnet-ссылки и прямые HTTP(S)-ссылки на файлы. Можно создать `.torrent` и magnet-ссылку из файла или папки и сразу начать раздачу.
- **Нативное ядро на Rust.** Торрент-движок `librqbit` и HTTP-клиент `reqwest` работают под компактной оболочкой Tauri 2. Один портативный исполняемый файл, без установщика.
- **TCP и uTP.** Пиры принимаются и подключаются по TCP и uTP на одном порту; исходящие соединения отдают приоритет TCP и переключаются на uTP, если TCP не успел подключиться.
- **Перетаскивание `.torrent`.** Перетащите один или несколько файлов в область загрузок — они сразу добавляются и начинают скачиваться. Для неподходящих файлов и случайного drop показывается понятное сообщение.
- **Свои папки и перенос готовых загрузок.** У каждой новой загрузки своя папка. Можно выбрать собственную директорию, в том числе на другом диске. У существующего торрента путь меняется прямо из таблицы: обведённое поле открывает выбор пустой папки, файлы переносятся, а пауза или активное состояние сохраняются. Иконка папки открывает текущий каталог в системном файловом менеджере.
- **Докачка и восстановление.** Пауза и продолжение в любой момент. HTTP-загрузки используют `Range`/`If-Range` и продолжаются с сохранённого `.part`. Торренты сохраняют сессию и fastresume. После перезапуска или аварийного завершения процесса прерванные загрузки восстанавливаются; активные HTTP-загрузки возвращаются на паузе с фактическим размером `.part`.
- **Один экземпляр приложения.** Повторный запуск не создаёт второе окно и вторую сессию: он показывает уже открытое окно.
- **Удобная работа с большими списками.** Категории с раскрывающимся деревом загрузок (до 7 видимых строк с внутренней прокруткой), поиск по названию, выбор строки, мультивыбор и массовые действия «Старт» / «Пауза» / «Удалить». Выбранная категория и раскрытые ветки запоминаются между запусками.
- **Понятная таблица.** Сиды, пиры, прогресс, путь, размер в виде «скачано / общий» и скорость. Процент выводится с двумя знаками после разделителя и расположен над полосой прогресса. Заголовки и данные всех столбцов выровнены по центру. Ширины столбцов масштабируются вместе с окном, а за вертикальные разделители в шапке их можно менять вручную; двойной клик сбрасывает ширины, выбор запоминается. В тёмном ретро-оформлении границы столбцов используют тот же контрастный цвет, что и в светлом. При наведении на обрезанный путь показывается полный адрес.
- **Категории без формы в таблице.** Категория показана компактным бейджем. Её можно изменить через меню по левому или правому клику, либо перетащить строку на категорию в боковой панели. Цветные бейджи не перегружают список, как выпадающие поля.
- **Единицы СИ.** Размеры показываются в десятичных байтах: `B`, `KB`, `MB`, `GB`, `TB`, `PB` (заглавная `B` — байт). Скорости пересчитываются в биты в секунду и подписываются строчной `b`: `b/s`, `Kb/s`, `Mb/s`, `Gb/s`, `Tb/s`, `Pb/s`. И размеры, и скорости делятся на 1000.
- **General Directory.** «Общая директория» — папка по умолчанию для новых загрузок: если для торрента не указана своя директория, он сохраняется в отдельную папку с его именем внутри неё. Название и пояснение видны в верхней панели.
- **Свой значок у `.torrent`-файлов.** В Проводнике связанные с приложением `.torrent` показываются с отдельной картинкой документа, а не с основным значком rusttorrentclient. Многоразмерный значок (16–256 px) лежит рядом с портативными данными; приложение прописывает его своему пользовательскому ProgID в HKCU и уведомляет Проводник. Ярлык, exe и значок в трее не меняются.
- **Справка со сторонними компонентами.** Нажатие «Справка» открывает таблицу основных сторонних компонентов с версиями, лицензиями, авторами и источниками. Содержимое доступно на русском и английском языках.
- **Два языка и четыре оформления.** Английский интерфейс по умолчанию, русский переключается в «Настройки» → «Язык». Flat design и New Retro, у каждого светлая и тёмная тема; выбор сохраняется.
- **Трей и аккуратное закрытие.** Окно можно свернуть в трей, не останавливая загрузки. При закрытии приложение спрашивает, свернуть его или завершить полностью; выбор можно запомнить. Активные загрузки при полном закрытии ставятся на паузу.
- **Без рекламы, аккаунтов и телеметрии.** Приложение не содержит встроенного поиска или каталога раздач, не показывает рекламу и не собирает аналитику. Оно подключается только к трекерам, DHT, пирам и серверам, необходимым для ваших загрузок.

#### Скриншоты

- [Flat Dark — главное окно](screenshots/flat-dark.png)
- [New Retro Dark](screenshots/new-retro-dark.png)
- [Дерево категорий](screenshots/category-tree.png)
- [Drag-and-drop `.torrent`](screenshots/drag-drop.png)
- [Редактирование пути](screenshots/path-editing.png)
- [Ещё скриншоты](screenshots/)

#### Системные требования и данные

- Windows 10 или Windows 11, x64 — сборка проверена локально. Сборки для Linux и macOS проходят в GitHub Actions.
- Windows: Microsoft Edge WebView2 Runtime. Linux: WebKitGTK 4.1 и Ayatana AppIndicator. macOS: встроенный WKWebView.
- Установка не требуется: запустите `rusttorrentclient.exe` в Windows или `rusttorrentclient` в Linux/macOS.
- Настройки, категории, сессия, fastresume и DHT хранятся в `rust-torrent-data/` рядом с исполняемым файлом; если туда нельзя писать, используется системный каталог данных (`%LOCALAPPDATA%\rust-torrent` в Windows, `$XDG_DATA_HOME/rust-torrent` или `~/.local/share/rust-torrent` в Linux, `~/Library/Application Support/rust-torrent` в macOS).
- Незавершённые прямые загрузки хранятся в файлах с суффиксом `.part` рядом с итоговыми файлами.
- По умолчанию загрузки сохраняются в системную папку загрузок (`Downloads/rusttorrentclient`); общую папку можно изменить в окне.

#### Сборка из исходников

Нужны Rust 1.94+ и Node.js 22.12+.

```text
git clone https://github.com/unknowusertest/rust-bittorrent.git
cd rust-bittorrent/apps/desktop
npm ci
npm run check
npm run build:exe
```

Готовая портативная сборка появится в `target/release/rusttorrentclient.exe` (Windows) или `target/release/rusttorrentclient` (Linux/macOS).

Для сборки в Linux заранее установите зависимости Tauri: `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `patchelf`, `libssl-dev`, `libxdo-dev`. CI-матрица `.github/workflows/cross-platform.yml` собирает приложение в Windows, Linux и macOS.

```powershell
# из корня репозитория
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Подробнее: [архитектура](docs/architecture.md), [заметки разработчика](docs/HANDOFF.md), [сторонние лицензии](docs/third-party-notices.md).

#### Ограничения версии 0.1

- Проверенная платформа — Windows x64. Сборки Linux и macOS проходят в CI, но ручное тестирование этих ОС ещё предстоит. Загрузки идут, пока приложение запущено, в том числе в трее.
- Транспорт — TCP + uTP. Шифрования пиров MSE/PE в librqbit 9.1.0 пока нет: [апстрим-пул-реквест #633](https://github.com/ikatson/rqbit/pull/633) ещё открыт, поэтому собственный патч движка не добавлялся. v2-only magnet-ссылки не поддерживаются.
- Прямая HTTP(S)-загрузка — один файл без cookies и авторизации; имя берётся из URL. Докачка зависит от поддержки `Range` сервером.
- Создание торрента доступно из одного файла или папки; раздача идёт, пока приложение запущено и загрузка не удалена.
- Нет ограничения скорости, выбора отдельных файлов, сортировки таблицы и управления набором категорий.
- Путь можно менять у торрентов; прямые HTTP-загрузки пока не перемещаются между папками.

#### Лицензия

Проект распространяется по лицензии [Apache License 2.0](LICENSE). Сторонние компоненты и их лицензии перечислены в [docs/third-party-notices.md](docs/third-party-notices.md) и в папке [`licenses/`](licenses/).

Используйте приложение только для контента, который вы вправе скачивать и распространять.

---

## en

### rusttorrentclient — a lightweight BitTorrent client for Windows, Linux and macOS, written in Rust

**A portable BitTorrent client and direct HTTP(S) downloader for Windows, Linux and macOS.** One executable, no installer, no ads, no telemetry and no bundled content catalog. A Tauri 2 + Svelte 5 interface sits over the `librqbit` BitTorrent engine and the `reqwest` HTTP client.

[English website](https://unknowusertest.github.io/rust-bittorrent/) · [Русская версия](#ru)

#### Why rusttorrentclient

- **Three download sources in one window.** `.torrent` files, magnet links and direct HTTP(S) file URLs. You can also create a `.torrent` and magnet link from a file or folder and start seeding right away.
- **A native Rust core.** The `librqbit` BitTorrent engine and `reqwest` HTTP client run inside a compact Tauri 2 shell. One portable executable, no installer.
- **TCP and uTP.** Peers are accepted and dialed over TCP and uTP on the same port; outgoing connections prefer TCP and fall back to uTP when TCP does not connect in time.
- **Drag-and-drop `.torrent` files.** Drop one or several files onto the download area and they are added and started immediately. Unsupported files and accidental drops get a clear message.
- **Your folders and movable downloads.** Every new download gets its own folder. You can pick a custom directory, including one on another drive. For an existing torrent, change the path from the table: the outlined field opens an empty-folder picker, files are moved and the paused or active state is preserved. The folder icon opens the current directory in the system file manager.
- **Resume and recovery.** Pause and resume any time. HTTP downloads use `Range`/`If-Range` and continue from saved `.part` bytes. Torrents keep their session and fastresume. After a restart or a forced shutdown, interrupted work is restored; active HTTP downloads come back paused with the actual `.part` size.
- **Single instance.** Launching the app again does not create a second window or session; it brings the existing window to the front.
- **Large lists stay manageable.** Categories with an expandable download tree (up to seven visible rows with inner scrolling), search by name, row selection, multi-select and bulk Start / Pause / Delete actions. The active category and expanded branches are remembered between launches.
- **A clear table.** Seeds, peers, progress, path, size as “downloaded / total”, and speed. The percentage has two decimal places and sits above the progress bar. Headers and every cell are centered. Column widths scale with the window, and visible separators in the header can be dragged to resize columns; double-click resets the widths and the layout is remembered. In New Retro Dark the column borders use the same contrasting color as in the light theme. Hover over a truncated path to see its full value.
- **Category badges, not forms.** A download's category is a compact badge. Change it from the menu on click or right-click, or drag the row onto a category in the sidebar.
- **SI units.** Sizes use decimal bytes: `B`, `KB`, `MB`, `GB`, `TB`, `PB` (uppercase `B` means bytes). Speeds are converted to bits per second and use lowercase `b`: `b/s`, `Kb/s`, `Mb/s`, `Gb/s`, `Tb/s`, `Pb/s`. Both sizes and rates are divided by 1000.
- **General Directory.** The default directory for new downloads: when a torrent has no directory of its own, it is saved in a separate folder named after it inside the general directory. The label and explanation are visible in the top bar.
- **A dedicated `.torrent` file icon.** In Explorer, `.torrent` files associated with the app show a separate document illustration instead of the main rusttorrentclient icon. The multi-size icon (16–256 px) lives beside the portable runtime data; the app registers it on its per-user ProgID in HKCU and notifies Explorer. The shortcut, executable and tray icon stay unchanged.
- **Third-party components in Help.** Clicking Help opens a table of the main third-party components with versions, licenses, authors and sources. The dialog is available in Russian and English.
- **Two languages and four looks.** English by default, Russian available in Settings → Language. Flat design and New Retro, each with light and dark themes; your choice is saved.
- **Tray and careful closing.** Hide the window to the tray without stopping downloads. On close, the app asks whether to minimize to tray or quit fully, and can remember the answer. Quitting pauses active downloads.
- **No ads, accounts or telemetry.** There is no built-in torrent search or catalog, no advertising and no analytics. The app connects only to the trackers, DHT, peers and servers needed for the downloads you add.

#### Screenshots

- [Flat Dark — main window](screenshots/flat-dark.png)
- [New Retro Dark](screenshots/new-retro-dark.png)
- [Category tree](screenshots/category-tree.png)
- [Drag-and-drop `.torrent`](screenshots/drag-drop.png)
- [Path editing](screenshots/path-editing.png)
- [More screenshots](screenshots/)

#### Requirements and local data

- Windows 10 or Windows 11, x64 — the build is verified locally. Linux and macOS builds run in GitHub Actions.
- Windows: Microsoft Edge WebView2 Runtime. Linux: WebKitGTK 4.1 and Ayatana AppIndicator. macOS: system WKWebView.
- No installation: run `rusttorrentclient.exe` on Windows or `rusttorrentclient` on Linux/macOS.
- Settings, categories, session, fastresume and DHT state live in `rust-torrent-data/` beside the executable; if that directory is not writable, the system data directory is used (`%LOCALAPPDATA%\rust-torrent` on Windows, `$XDG_DATA_HOME/rust-torrent` or `~/.local/share/rust-torrent` on Linux, `~/Library/Application Support/rust-torrent` on macOS).
- Unfinished direct downloads are stored as `.part` files next to their final destination.
- By default downloads go to the system Downloads folder (`Downloads/rusttorrentclient`); the general download folder can be changed in the app.

#### Build from source

Requires Rust 1.94+ and Node.js 22.12+.

```text
git clone https://github.com/unknowusertest/rust-bittorrent.git
cd rust-bittorrent/apps/desktop
npm ci
npm run check
npm run build:exe
```

The portable build is written to `target/release/rusttorrentclient.exe` (Windows) or `target/release/rusttorrentclient` (Linux/macOS).

On Linux, install the Tauri prerequisites first: `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `patchelf`, `libssl-dev`, `libxdo-dev`. The `.github/workflows/cross-platform.yml` CI matrix builds the app on Windows, Linux and macOS.

```powershell
# from the repository root
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Read more: [architecture](docs/architecture.md), [developer notes](docs/HANDOFF.md), [third-party notices](docs/third-party-notices.md).

#### Version 0.1 limitations

- The verified platform is Windows x64. Linux and macOS builds pass CI, but hands-on runtime testing on those systems is still pending. Downloads run while the app is open, including in the tray.
- Transport is TCP + uTP. Peer encryption (MSE/PE) is not available in librqbit 9.1.0 yet: [upstream pull request #633](https://github.com/ikatson/rqbit/pull/633) is still open, so no custom engine patch was added. v2-only magnet links are not supported.
- A direct HTTP(S) download is one file without cookies or authentication; its name comes from the URL. Resume depends on server support for `Range`.
- Torrent creation works from one file or folder; seeding runs while the app is open and the download is not removed.
- No speed limits, per-file selection, table sorting or custom category management.
- Existing torrents can be moved; direct HTTP downloads cannot be relocated between folders yet.

#### License

This project is licensed under the [Apache License 2.0](LICENSE). Third-party components and their licenses are listed in [docs/third-party-notices.md](docs/third-party-notices.md) and in [`licenses/`](licenses/).

Use the application only for content you have the right to download and distribute.
