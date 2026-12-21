# rusttorrentclient

**BitTorrent for Windows, written in Rust.** A lightweight, portable client for `.torrent` files, magnet links and direct HTTP(S) downloads.

[Website · English](https://unknowusertest.github.io/rust-bittorrent/) · [Сайт · Русский](https://unknowusertest.github.io/rust-bittorrent/ru/) · [GitHub](https://github.com/unknowusertest/rust-bittorrent)

**Язык / Language:** [ru](#ru) · [en](#en)

![rusttorrentclient main window](screenshots/flat-dark.png)

---

## ru

### rusttorrentclient — лёгкий торрент-клиент для Windows на Rust

**Портативный BitTorrent-клиент и загрузчик файлов по прямым HTTP(S)-ссылкам для Windows.** Один `.exe`, без установки, без рекламы, без телеметрии и без встроенного каталога раздач. Внутри одного окна — интерфейс на Tauri 2 + Svelte 5, движок торрентов `librqbit` и HTTP-загрузчик `reqwest`.

[Сайт на русском](https://unknowusertest.github.io/rust-bittorrent/ru/) · [English version](#en)

#### Почему rusttorrentclient

- **Три источника загрузок в одном окне.** `.torrent`-файлы, magnet-ссылки и прямые HTTP(S)-ссылки на файлы. Можно создать `.torrent` и magnet-ссылку из файла или папки и сразу начать раздачу.
- **Нативное ядро на Rust.** Торрент-движок `librqbit` и HTTP-клиент `reqwest` работают под компактной оболочкой Tauri 2. Один портативный исполняемый файл, без установщика.
- **Перетаскивание `.torrent`.** Перетащите один или несколько файлов в область загрузок — они сразу добавляются и начинают скачиваться. Для неподходящих файлов и случайного drop показывается понятное сообщение.
- **Свои папки и перенос готовых загрузок.** У каждой новой загрузки своя папка. Можно выбрать собственную директорию, в том числе на другом диске. У существующего торрента путь меняется прямо из таблицы: обведённое поле открывает выбор пустой папки, файлы переносятся, а пауза или активное состояние сохраняются. Иконка папки открывает текущий каталог в Проводнике.
- **Докачка и восстановление.** Пауза и продолжение в любой момент. HTTP-загрузки используют `Range`/`If-Range` и продолжаются с сохранённого `.part`. Торренты сохраняют сессию и fastresume. После перезапуска или аварийного завершения процесса прерванные загрузки восстанавливаются; активные HTTP-загрузки возвращаются на паузе с фактическим размером `.part`.
- **Один экземпляр приложения.** Повторный запуск не создаёт второе окно и вторую сессию: он показывает уже открытое окно.
- **Удобная работа с большими списками.** Категории с раскрывающимся деревом загрузок (до 7 видимых строк с внутренней прокруткой), поиск по названию, выбор строки, мультивыбор и массовые действия «Старт» / «Пауза» / «Удалить». Выбранная категория и раскрытые ветки запоминаются между запусками.
- **Понятная таблица.** Сиды, пиры, прогресс, путь, размер в виде «общий / скачано» и скорость. Процент выводится с двумя знаками после разделителя и расположен над полосой прогресса. Заголовки и данные всех столбцов выровнены по центру. Ширины столбцов масштабируются вместе с окном, а за вертикальные разделители в шапке их можно менять вручную; двойной клик сбрасывает ширины, выбор запоминается. При наведении на обрезанный путь показывается полный адрес.
- **Категории без формы в таблице.** Категория показана компактным бейджем. Её можно изменить через меню по левому или правому клику, либо перетащить строку на категорию в боковой панели. Цветные бейджи не перегружают список, как выпадающие поля.
- **Единые бинарные единицы.** Размеры и скорости используют IEC-обозначения: `КиБ`, `МиБ`, `ГиБ` (EN: `KiB`, `MiB`, `GiB`). Значения делятся на 1024, поэтому десятичные `MB` и двоичные `MiB` больше не смешиваются.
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

- Windows 10 или Windows 11, x64.
- Microsoft Edge WebView2 Runtime — обычно уже установлен в Windows 10/11.
- Установка не требуется: запустите `rusttorrentclient.exe`.
- Настройки, категории, сессия, fastresume и DHT хранятся в `rust-torrent-data/` рядом с `.exe`; если туда нельзя писать, используется `%LOCALAPPDATA%\rust-torrent`.
- Незавершённые прямые загрузки хранятся в файлах с суффиксом `.part` рядом с итоговыми файлами.
- По умолчанию загрузки сохраняются в `%USERPROFILE%\Downloads\rusttorrentclient`; общую папку можно изменить в окне.

#### Сборка из исходников

Нужны Rust 1.94+ и Node.js 22.12+.

```powershell
git clone https://github.com/unknowusertest/rust-bittorrent.git
cd rust-bittorrent\apps\desktop
npm ci
npm run check
npm run build:exe
```

Готовая портативная сборка появится в `target\release\rusttorrentclient.exe`.

```powershell
# из корня репозитория
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Подробнее: [архитектура](docs/architecture.md), [заметки разработчика](docs/HANDOFF.md), [сторонние лицензии](docs/third-party-notices.md).

#### Ограничения версии 0.1

- Только Windows x64. Загрузки идут, пока приложение запущено, в том числе в трее.
- uTP и шифрование пиров не включены; v2-only magnet-ссылки не поддерживаются.
- Прямая HTTP(S)-загрузка — один файл без cookies и авторизации; имя берётся из URL. Докачка зависит от поддержки `Range` сервером.
- Создание торрента доступно из одного файла или папки; раздача идёт, пока приложение запущено и загрузка не удалена.
- Нет ограничения скорости, выбора отдельных файлов, сортировки таблицы и управления набором категорий.
- Путь можно менять у торрентов; прямые HTTP-загрузки пока не перемещаются между папками.

#### Лицензия

Проект распространяется по лицензии [Apache License 2.0](LICENSE). Сторонние компоненты и их лицензии перечислены в [docs/third-party-notices.md](docs/third-party-notices.md) и в папке [`licenses/`](licenses/).

Используйте приложение только для контента, который вы вправе скачивать и распространять.

---

## en

### rusttorrentclient — a lightweight BitTorrent client for Windows, written in Rust

**A portable BitTorrent client and direct HTTP(S) downloader for Windows.** One `.exe`, no installer, no ads, no telemetry and no bundled content catalog. A Tauri 2 + Svelte 5 interface sits over the `librqbit` BitTorrent engine and the `reqwest` HTTP client.

[English website](https://unknowusertest.github.io/rust-bittorrent/) · [Русская версия](#ru)

#### Why rusttorrentclient

- **Three download sources in one window.** `.torrent` files, magnet links and direct HTTP(S) file URLs. You can also create a `.torrent` and magnet link from a file or folder and start seeding right away.
- **A native Rust core.** The `librqbit` BitTorrent engine and `reqwest` HTTP client run inside a compact Tauri 2 shell. One portable executable, no installer.
- **Drag-and-drop `.torrent` files.** Drop one or several files onto the download area and they are added and started immediately. Unsupported files and accidental drops get a clear message.
- **Your folders and movable downloads.** Every new download gets its own folder. You can pick a custom directory, including one on another drive. For an existing torrent, change the path from the table: the outlined field opens an empty-folder picker, files are moved and the paused or active state is preserved. The folder icon opens the current directory in Explorer.
- **Resume and recovery.** Pause and resume any time. HTTP downloads use `Range`/`If-Range` and continue from saved `.part` bytes. Torrents keep their session and fastresume. After a restart or a forced shutdown, interrupted work is restored; active HTTP downloads come back paused with the actual `.part` size.
- **Single instance.** Launching the app again does not create a second window or session; it brings the existing window to the front.
- **Large lists stay manageable.** Categories with an expandable download tree (up to seven visible rows with inner scrolling), search by name, row selection, multi-select and bulk Start / Pause / Delete actions. The active category and expanded branches are remembered between launches.
- **A clear table.** Seeds, peers, progress, path, size as “total / downloaded”, and speed. The percentage has two decimal places and sits above the progress bar. Headers and every cell are centered. Column widths scale with the window, and visible separators in the header can be dragged to resize columns; double-click resets the widths and the layout is remembered. Hover over a truncated path to see its full value.
- **Category badges, not forms.** A download's category is a compact badge. Change it from the menu on click or right-click, or drag the row onto a category in the sidebar.
- **Consistent binary units.** Sizes and speeds use IEC labels: `KiB`, `MiB`, `GiB` (RU: `КиБ`, `МиБ`, `ГиБ`). Values are divided by 1024, so decimal `MB` and binary `MiB` are no longer mixed.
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

- Windows 10 or Windows 11, x64.
- Microsoft Edge WebView2 Runtime — normally already installed on Windows 10/11.
- No installation: run `rusttorrentclient.exe`.
- Settings, categories, session, fastresume and DHT state live in `rust-torrent-data/` beside the executable; if that directory is not writable, `%LOCALAPPDATA%\rust-torrent` is used.
- Unfinished direct downloads are stored as `.part` files next to their final destination.
- By default downloads go to `%USERPROFILE%\Downloads\rusttorrentclient`; the general download folder can be changed in the app.

#### Build from source

Requires Rust 1.94+ and Node.js 22.12+.

```powershell
git clone https://github.com/unknowusertest/rust-bittorrent.git
cd rust-bittorrent\apps\desktop
npm ci
npm run check
npm run build:exe
```

The portable build is written to `target\release\rusttorrentclient.exe`.

```powershell
# from the repository root
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Read more: [architecture](docs/architecture.md), [developer notes](docs/HANDOFF.md), [third-party notices](docs/third-party-notices.md).

#### Version 0.1 limitations

- Windows x64 only. Downloads run while the app is open, including in the tray.
- uTP and peer encryption are not enabled; v2-only magnet links are not supported.
- A direct HTTP(S) download is one file without cookies or authentication; its name comes from the URL. Resume depends on server support for `Range`.
- Torrent creation works from one file or folder; seeding runs while the app is open and the download is not removed.
- No speed limits, per-file selection, table sorting or custom category management.
- Existing torrents can be moved; direct HTTP downloads cannot be relocated between folders yet.

#### License

This project is licensed under the [Apache License 2.0](LICENSE). Third-party components and their licenses are listed in [docs/third-party-notices.md](docs/third-party-notices.md) and in [`licenses/`](licenses/).

Use the application only for content you have the right to download and distribute.
