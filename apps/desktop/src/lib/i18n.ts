import { derived, get, writable } from 'svelte/store';

export type Locale = 'ru' | 'en';
export type MessageVars = Record<string, string | number>;

const ru = {
  'brand.meta': 'торрент-клиент',
  'error.unknown': 'Неизвестная ошибка',
  'app.rootMissing': 'Не найден корневой элемент #app',
  'app.refreshError': 'Не удалось обновить список: {message}',
  'app.closeSetupError': 'Не удалось подготовить окно закрытия: {message}',
  'app.actionFailedMany': 'Не удалось выполнить действие для {count} загрузок. {error}',
  'app.deleteFailedMany': 'Не удалось удалить выбранные загрузки ({count}). {error}',
  'app.searchFound': 'Найдено {visible} из {total}',
  'empty.noDownloads.title': 'Пока нет загрузок',
  'empty.noDownloads.text':
    'Откройте или перетащите сюда .torrent, вставьте magnet-ссылку или укажите ссылку на файл — загрузка появится здесь.',
  'empty.notFound.title': 'Ничего не найдено',
  'empty.notFound.text':
    'Попробуйте изменить поисковый запрос или выбрать другую категорию.',
  'empty.category.title': 'В категории «{category}» пусто',
  'empty.categoryFallback.title': 'В категории пусто',
  'empty.category.text': 'Выберите другую категорию или добавьте загрузку.',
  'menu.file': 'Файл',
  'menu.addTorrent': 'Добавить .torrent',
  'menu.addMagnet': 'Добавить magnet',
  'menu.addFileUrl': 'Добавить ссылку на файл',
  'menu.createTorrent': 'Создать торрент…',
  'menu.exit': 'Выход',
  'menu.settings': 'Настройки',
  'menu.styles': 'Стили',
  'menu.language': 'Язык',
  'menu.help': 'Справка',
  'menu.about': 'О программе',
  'menu.designAria': 'Дизайн-система',
  'menu.languageAria': 'Язык интерфейса',
  'menu.themeAria': 'Тема оформления',
  'menu.lightTheme': 'Светлая тема',
  'menu.darkTheme': 'Тёмная тема',
  'menu.mainAria': 'Главное меню',
  'design.flat': 'Flat design',
  'design.newRetro': 'Нью ретро стайл',
  'language.ru': 'Русский',
  'language.en': 'English',
  'toolbar.aria': 'Панель инструментов',
  'toolbar.add': 'Добавить загрузку',
  'toolbar.selectMultiple': 'Выбрать несколько загрузок',
  'toolbar.exitMultiSelect': 'Выйти из выбора нескольких загрузок',
  'toolbar.resumeOne': 'Продолжить выбранную загрузку',
  'toolbar.resumeMany': 'Продолжить выбранные загрузки',
  'toolbar.pauseOne': 'Поставить выбранную загрузку на паузу',
  'toolbar.pauseMany': 'Поставить выбранные загрузки на паузу',
  'toolbar.deleteOne': 'Удалить выбранную загрузку',
  'toolbar.deleteMany': 'Удалить выбранные загрузки',
  'folder.label': 'Общая директория загрузки',
  'folder.loading': 'Загрузка…',
  'folder.change': 'Изменить',
  'folder.choosing': 'Выбираем…',
  'folder.changeTitle':
    'Выбранная папка; каждая новая загрузка без своей папки сохраняется в отдельную папку с именем загрузки',
  'folder.pickTitle': 'Общая директория загрузки',
  'content.aria': 'Загрузки',
  'content.engineFailed': 'Движок не запустился',
  'content.retry': 'Повторить',
  'content.title': 'Загрузки',
  'content.selected': 'Выбрано: {count}',
  'content.loadingList': 'Загружаем список…',
  'search.placeholder': 'Поиск по названию…',
  'search.aria': 'Поиск загрузок по названию',
  'search.clear': 'Очистить поиск',
  'statusbar.aria': 'Сводка',
  'statusbar.total': 'Всего',
  'statusbar.active': 'В работе',
  'statusbar.seeding': 'Раздаётся',
  'statusbar.paused': 'Пауза',
  'statusbar.errors': 'Ошибки',
  'statusbar.peers': 'Пиры',
  'toast.close': 'Закрыть уведомление',
  'sidebar.aria': 'Категории и фильтры',
  'sidebar.navigation': 'Навигация',
  'sidebar.categories': 'Категории',
  'sidebar.filterAria': 'Фильтр по категориям',
  'sidebar.showAllTitle': 'Показать все загрузки',
  'sidebar.allDownloads': 'Все загрузки',
  'sidebar.showCategoryTitle': 'Показать категорию «{category}»',
  'close.eyebrow': 'Закрытие окна',
  'close.title': 'Закрыть {app}?',
  'close.cancelAria': 'Отмена',
  'close.description':
    'Сверните приложение в трей — загрузки продолжат работать в фоне. Или закройте его полностью: активные загрузки встанут на паузу и сохранятся.',
  'close.remember': 'Запомнить выбор',
  'close.rememberHint': 'Если снять галочку, вопрос появится снова при следующем закрытии.',
  'close.minimizing': 'Сворачиваем…',
  'close.minimizeToTray': 'Свернуть в трей',
  'close.closing': 'Закрываем…',
  'close.closeCompletely': 'Закрыть полностью',
  'close.trayHint':
    'В трее: двойной клик по значку — развернуть; правая кнопка — «Развернуть» или «Закрыть».',
  'add.eyebrow': 'Добавить',
  'add.title': 'Новая загрузка',
  'add.closeDialogAria': 'Закрыть диалог',
  'add.closeTitle': 'Закрыть',
  'add.folderHint':
    'Без своей папки загрузка сохраняется в отдельную папку с её именем внутри общей директории; недопустимые для Windows символы в имени папки пропускаются.',
  'add.customFolderLabel': 'Своя папка загрузки',
  'add.customFolderDefault':
    'Не выбрана — будет создана папка с именем загрузки внутри общей директории',
  'add.chooseFolder': 'Выбрать',
  'add.changeFolder': 'Изменить',
  'add.clearFolder': 'Сбросить',
  'add.chooseFolderTitle': 'Выберите папку для этой загрузки',
  'add.torrentLabel': 'Файл .torrent',
  'add.openTorrent': 'Открыть .torrent',
  'add.opening': 'Открываем…',
  'add.torrentHint': 'Файл выбирается через системный диалог Windows.',
  'add.magnetLabel': 'Magnet-ссылка',
  'add.magnetHint': 'Ссылку можно вставить из буфера обмена.',
  'add.urlLabel': 'Ссылка на файл',
  'add.urlHint':
    'Прямая ссылка http(s):// на файл. Загрузка идёт с внешней сети; сиды и пиры для неё не используются.',
  'add.add': 'Добавить',
  'add.adding': 'Добавляем…',
  'add.chooseTorrentTitle': 'Выберите .torrent',
  'create.eyebrow': 'Раздача',
  'create.title': 'Создать торрент',
  'create.created': 'Торрент создан',
  'create.closeAria': 'Закрыть',
  'create.pickFolderTitle': 'Выберите папку для раздачи',
  'create.pickFileTitle': 'Выберите файл для раздачи',
  'create.saveTitle': 'Сохранить .torrent',
  'create.savedText': 'Файл .torrent сохранён, загрузка добавлена в список и раздаётся.',
  'create.name': 'Имя',
  'create.infoHash': 'Info-hash',
  'create.torrentFile': 'Файл .torrent',
  'create.magnetLabel': 'Магнет-ссылка',
  'create.copied': 'Скопировано',
  'create.copy': 'Копировать',
  'create.seedingHint':
    'Файлы раздаются, пока приложение запущено, а загрузка не удалена.',
  'create.done': 'Готово',
  'create.chooseHint':
    'Выберите файл или папку. Они останутся на месте и будут раздаваться.',
  'create.source': 'Источник',
  'create.chooseFile': 'Выбрать файл',
  'create.chooseFolder': 'Выбрать папку',
  'create.noSource': 'Файл или папка не выбраны',
  'create.torrentFileLabel': 'Файл .torrent',
  'create.pathPlaceholder': 'Путь появится после выбора источника',
  'create.change': 'Изменить',
  'create.trackersLabel': 'Трекеры (необязательно)',
  'create.trackersPlaceholder': 'https://tracker.example/announce, udp://...',
  'create.cancel': 'Отмена',
  'create.creating': 'Создаём…',
  'create.createAndSeed': 'Создать и раздавать',
  'remove.titleMultiple': 'Удалить выбранные загрузки?',
  'remove.titleExternal': 'Удалить загрузку?',
  'remove.titleTorrent': 'Удалить торрент?',
  'remove.selected': 'Выбрано: {count}. {preview}',
  'remove.more': 'и ещё {count}',
  'remove.description':
    '«Убрать из списка» оставит скачанные файлы на диске. «Удалить файлы» удалит и их.',
  'remove.cancel': 'Отмена',
  'remove.removeFromList': 'Убрать из списка',
  'remove.deleteFiles': 'Удалить файлы',
  'about.version': 'Версия {version}',
  'about.description':
    'Портативный BitTorrent-клиент для Windows. Локальная сессия, докачка после перезапуска, загрузка файлов по прямым HTTP(S)-ссылкам. Разработано на базе библиотек "librqbit". По всем вопросам и предложениям просьба писать на почту: example@mail.com',
  'about.close': 'Закрыть',
  'table.aria': 'Список загрузок',
  'table.name': 'Название',
  'table.category': 'Категория',
  'table.status': 'Статус',
  'table.seeds': 'Сиды',
  'table.peers': 'Пиры',
  'table.progress': 'Прогресс',
  'table.path': 'Путь',
  'table.pathEditTitle': 'Изменить путь загрузки',
  'table.pathEditAria': 'Изменить путь загрузки «{name}»',
  'table.pathOpenTitle': 'Открыть папку загрузки',
  'table.pathOpenAria': 'Открыть папку загрузки «{name}»',
  'table.pathMoving': 'Перемещение…',
  'table.size': 'Размер',
  'table.speed': 'Скорость',
  'table.resizeColumnAria': 'Изменить ширину столбца «{column}»',
  'table.resizeHint': 'Потяните, чтобы изменить ширину; двойной клик — сбросить',
  'table.selectDownload': 'Выбрать загрузку {name}',
  'table.externalChip': 'Внешняя сеть',
  'table.externalChipTitle':
    'Внешняя сеть: файл скачивается по прямой HTTP(S)-ссылке; сиды и пиры не используются',
  'table.categoryAria': 'Категория загрузки {name}',
  'table.categoryMetadataTitle': 'Доступно после получения метаданных',
  'table.categoryChangeTitle': 'Изменить категорию',
  'table.seedsExternalTitle': 'Для внешних загрузок сиды не используются',
  'table.seedsTitle': 'Подключённые сиды',
  'table.peersExternalTitle': 'Для внешних загрузок пиры не используются',
  'table.peersTitle': 'Подключённые пиры (включая сидов)',
  'table.metadataProgress': 'Получаем метаданные',
  'table.progressAria': 'Прогресс загрузки',
  'table.externalUnknownSizeProgress': 'Загрузка с внешней сети, размер ещё не известен',
  'table.downloadSpeed': 'Скорость загрузки',
  'table.uploadSpeed': 'Скорость отдачи',
  'status.downloading': 'загрузка',
  'status.waiting': 'ожидание подключения',
  'status.paused': 'пауза',
  'status.completed': 'загружено',
  'status.checking': 'проверка',
  'status.seeding': 'раздача',
  'status.error': 'ошибка',
  'drop.title': 'Отпустите файл .torrent',
  'drop.hint': 'Загрузка начнётся автоматически',
  'drop.unsupportedTitle': 'Это не файл .torrent',
  'drop.unsupportedHint': 'Перетащите сюда один или несколько файлов .torrent',
  'drop.onlyTorrents': 'Можно перетаскивать только файлы .torrent.',
  'drop.outside': 'Перетащите файл .torrent в область загрузок.',
  'drop.addFailedMany': 'Не удалось добавить файлы ({count}). {error}',
  'app.dropSetupError': 'Не удалось включить перетаскивание файлов: {message}',
  'path.chooseTitle': 'Выберите новую папку для загрузки «{name}»',
} as const;

export type MessageKey = keyof typeof ru;

const en: Record<MessageKey, string> = {
  'brand.meta': 'torrent client',
  'error.unknown': 'Unknown error',
  'app.rootMissing': 'Root element #app was not found',
  'app.refreshError': 'Failed to refresh the list: {message}',
  'app.closeSetupError': 'Failed to prepare the close dialog: {message}',
  'app.actionFailedMany': 'Failed to apply the action to {count} downloads. {error}',
  'app.deleteFailedMany': 'Failed to delete the selected downloads ({count}). {error}',
  'app.searchFound': 'Found {visible} of {total}',
  'empty.noDownloads.title': 'No downloads yet',
  'empty.noDownloads.text':
    'Open or drop a .torrent file here, paste a magnet link, or enter a file URL — the download will appear here.',
  'empty.notFound.title': 'Nothing found',
  'empty.notFound.text': 'Try changing the search query or choosing another category.',
  'empty.category.title': 'Category "{category}" is empty',
  'empty.categoryFallback.title': 'Category is empty',
  'empty.category.text': 'Choose another category or add a download.',
  'menu.file': 'File',
  'menu.addTorrent': 'Add .torrent',
  'menu.addMagnet': 'Add magnet',
  'menu.addFileUrl': 'Add file URL',
  'menu.createTorrent': 'Create torrent…',
  'menu.exit': 'Exit',
  'menu.settings': 'Settings',
  'menu.styles': 'Styles',
  'menu.language': 'Language',
  'menu.help': 'Help',
  'menu.about': 'About',
  'menu.designAria': 'Design system',
  'menu.languageAria': 'Interface language',
  'menu.themeAria': 'Theme',
  'menu.lightTheme': 'Light theme',
  'menu.darkTheme': 'Dark theme',
  'menu.mainAria': 'Main menu',
  'design.flat': 'Flat design',
  'design.newRetro': 'New retro style',
  'language.ru': 'Русский',
  'language.en': 'English',
  'toolbar.aria': 'Toolbar',
  'toolbar.add': 'Add download',
  'toolbar.selectMultiple': 'Select multiple downloads',
  'toolbar.exitMultiSelect': 'Exit multiple selection',
  'toolbar.resumeOne': 'Resume selected download',
  'toolbar.resumeMany': 'Resume selected downloads',
  'toolbar.pauseOne': 'Pause selected download',
  'toolbar.pauseMany': 'Pause selected downloads',
  'toolbar.deleteOne': 'Delete selected download',
  'toolbar.deleteMany': 'Delete selected downloads',
  'folder.label': 'General download directory',
  'folder.loading': 'Loading…',
  'folder.change': 'Change',
  'folder.choosing': 'Choosing…',
  'folder.changeTitle':
    'Selected folder; each new download without its own folder is saved in a separate folder named after the download',
  'folder.pickTitle': 'General download directory',
  'content.aria': 'Downloads',
  'content.engineFailed': 'Engine failed to start',
  'content.retry': 'Retry',
  'content.title': 'Downloads',
  'content.selected': 'Selected: {count}',
  'content.loadingList': 'Loading downloads…',
  'search.placeholder': 'Search by name…',
  'search.aria': 'Search downloads by name',
  'search.clear': 'Clear search',
  'statusbar.aria': 'Summary',
  'statusbar.total': 'Total',
  'statusbar.active': 'Active',
  'statusbar.seeding': 'Seeding',
  'statusbar.paused': 'Paused',
  'statusbar.errors': 'Errors',
  'statusbar.peers': 'Peers',
  'toast.close': 'Close notification',
  'sidebar.aria': 'Categories and filters',
  'sidebar.navigation': 'Navigation',
  'sidebar.categories': 'Categories',
  'sidebar.filterAria': 'Filter by category',
  'sidebar.showAllTitle': 'Show all downloads',
  'sidebar.allDownloads': 'All downloads',
  'sidebar.showCategoryTitle': 'Show category "{category}"',
  'close.eyebrow': 'Closing window',
  'close.title': 'Close {app}?',
  'close.cancelAria': 'Cancel',
  'close.description':
    'Minimize the app to the tray — downloads keep running in the background. Or close it completely: active downloads will be paused and saved.',
  'close.remember': 'Remember this choice',
  'close.rememberHint': 'If unchecked, the question will appear again next time.',
  'close.minimizing': 'Minimizing…',
  'close.minimizeToTray': 'Minimize to tray',
  'close.closing': 'Closing…',
  'close.closeCompletely': 'Close completely',
  'close.trayHint':
    'In the tray: double-click the icon to restore; right-click for “Restore” or “Close”.',
  'add.eyebrow': 'Add',
  'add.title': 'New download',
  'add.closeDialogAria': 'Close dialog',
  'add.closeTitle': 'Close',
  'add.folderHint':
    'Without a custom folder, each download is saved in a separate folder named after it inside the general directory; invalid Windows filename characters are skipped.',
  'add.customFolderLabel': 'Custom download folder',
  'add.customFolderDefault':
    'Not selected — a folder named after the download will be created inside the general directory',
  'add.chooseFolder': 'Choose',
  'add.changeFolder': 'Change',
  'add.clearFolder': 'Clear',
  'add.chooseFolderTitle': 'Choose a folder for this download',
  'add.torrentLabel': '.torrent file',
  'add.openTorrent': 'Open .torrent',
  'add.opening': 'Opening…',
  'add.torrentHint': 'The file is selected through the system Windows dialog.',
  'add.magnetLabel': 'Magnet link',
  'add.magnetHint': 'You can paste the link from the clipboard.',
  'add.urlLabel': 'File URL',
  'add.urlHint':
    'Direct http(s):// link to a file. The download comes from the external network; seeds and peers are not used.',
  'add.add': 'Add',
  'add.adding': 'Adding…',
  'add.chooseTorrentTitle': 'Choose .torrent',
  'create.eyebrow': 'Sharing',
  'create.title': 'Create torrent',
  'create.created': 'Torrent created',
  'create.closeAria': 'Close',
  'create.pickFolderTitle': 'Choose a folder to share',
  'create.pickFileTitle': 'Choose a file to share',
  'create.saveTitle': 'Save .torrent',
  'create.savedText': 'The .torrent file is saved, the download is added to the list and is seeding.',
  'create.name': 'Name',
  'create.infoHash': 'Info-hash',
  'create.torrentFile': '.torrent file',
  'create.magnetLabel': 'Magnet link',
  'create.copied': 'Copied',
  'create.copy': 'Copy',
  'create.seedingHint':
    'Files are seeded while the app is running and the download is not removed.',
  'create.done': 'Done',
  'create.chooseHint':
    'Choose a file or folder. They stay in place and will be seeded.',
  'create.source': 'Source',
  'create.chooseFile': 'Choose file',
  'create.chooseFolder': 'Choose folder',
  'create.noSource': 'No file or folder selected',
  'create.torrentFileLabel': '.torrent file',
  'create.pathPlaceholder': 'The path will appear after choosing a source',
  'create.change': 'Change',
  'create.trackersLabel': 'Trackers (optional)',
  'create.trackersPlaceholder': 'https://tracker.example/announce, udp://...',
  'create.cancel': 'Cancel',
  'create.creating': 'Creating…',
  'create.createAndSeed': 'Create and seed',
  'remove.titleMultiple': 'Delete selected downloads?',
  'remove.titleExternal': 'Delete download?',
  'remove.titleTorrent': 'Delete torrent?',
  'remove.selected': 'Selected: {count}. {preview}',
  'remove.more': 'and {count} more',
  'remove.description':
    '"Remove from list" keeps the downloaded files on disk. "Delete files" removes them too.',
  'remove.cancel': 'Cancel',
  'remove.removeFromList': 'Remove from list',
  'remove.deleteFiles': 'Delete files',
  'about.version': 'Version {version}',
  'about.description':
    'Portable BitTorrent client for Windows. Local session, resume after restart, downloads from direct HTTP(S) links. Developed using the "librqbit" libraries. For any questions or suggestions, please email: example@mail.com',
  'about.close': 'Close',
  'table.aria': 'Download list',
  'table.name': 'Name',
  'table.category': 'Category',
  'table.status': 'Status',
  'table.seeds': 'Seeds',
  'table.peers': 'Peers',
  'table.progress': 'Progress',
  'table.path': 'Path',
  'table.pathEditTitle': 'Change download path',
  'table.pathEditAria': 'Change download path for {name}',
  'table.pathOpenTitle': 'Open download folder',
  'table.pathOpenAria': 'Open download folder for {name}',
  'table.pathMoving': 'Moving…',
  'table.size': 'Size',
  'table.speed': 'Speed',
  'table.resizeColumnAria': 'Resize column {column}',
  'table.resizeHint': 'Drag to resize; double-click to reset',
  'table.selectDownload': 'Select download {name}',
  'table.externalChip': 'External network',
  'table.externalChipTitle':
    'External network: the file is downloaded from a direct HTTP(S) link; seeds and peers are not used',
  'table.categoryAria': 'Download category {name}',
  'table.categoryMetadataTitle': 'Available after metadata is received',
  'table.categoryChangeTitle': 'Change category',
  'table.seedsExternalTitle': 'Seeds are not used for external downloads',
  'table.seedsTitle': 'Connected seeds',
  'table.peersExternalTitle': 'Peers are not used for external downloads',
  'table.peersTitle': 'Connected peers (including seeds)',
  'table.metadataProgress': 'Downloading metadata',
  'table.progressAria': 'Download progress',
  'table.externalUnknownSizeProgress': 'External download, size is not known yet',
  'table.downloadSpeed': 'Download speed',
  'table.uploadSpeed': 'Upload speed',
  'status.downloading': 'downloading',
  'status.waiting': 'waiting for connection',
  'status.paused': 'paused',
  'status.completed': 'completed',
  'status.checking': 'checking',
  'status.seeding': 'seeding',
  'status.error': 'error',
  'drop.title': 'Drop the .torrent file',
  'drop.hint': 'The download will start automatically',
  'drop.unsupportedTitle': 'This is not a .torrent file',
  'drop.unsupportedHint': 'Drag one or more .torrent files here',
  'drop.onlyTorrents': 'Only .torrent files can be dropped here.',
  'drop.outside': 'Drop the .torrent file onto the downloads area.',
  'drop.addFailedMany': 'Could not add {count} files. {error}',
  'app.dropSetupError': 'Failed to enable file drag and drop: {message}',
  'path.chooseTitle': 'Choose a new folder for {name}',
};

const messages: Record<Locale, Record<MessageKey, string>> = { ru, en };

const CATEGORY_NAMES: Record<Locale, Record<string, string>> = {
  ru: {
    movies: 'Фильмы',
    music: 'Музыка',
    games: 'Игры',
    software: 'Программы',
    documents: 'Документы',
    other: 'Другое',
  },
  en: {
    movies: 'Movies',
    music: 'Music',
    games: 'Games',
    software: 'Programs',
    documents: 'Documents',
    other: 'Other',
  },
};

export const LANGUAGE_STORAGE_KEY = 'rusttorrentclient.language';

function initialLocale(): Locale {
  try {
    return window.localStorage.getItem(LANGUAGE_STORAGE_KEY) === 'ru' ? 'ru' : 'en';
  } catch {
    return 'en';
  }
}

export const locale = writable<Locale>(initialLocale());

function applyDocumentLanguage(next: Locale) {
  if (typeof document !== 'undefined') {
    document.documentElement.lang = next;
  }
}

applyDocumentLanguage(get(locale));

export function setLocale(next: Locale): void {
  locale.set(next);
  applyDocumentLanguage(next);
  try {
    window.localStorage.setItem(LANGUAGE_STORAGE_KEY, next);
  } catch {
    // The language still works for the current run if storage is unavailable.
  }
}

export function currentLocale(): Locale {
  return get(locale);
}

function formatMessage(template: string, vars?: MessageVars): string {
  if (!vars) return template;
  return template.replace(/\{(\w+)\}/g, (match, name: string) => {
    const value = vars[name];
    return value === undefined ? match : String(value);
  });
}

export function translate(localeValue: Locale, key: MessageKey, vars?: MessageVars): string {
  return formatMessage(messages[localeValue][key] ?? messages.en[key] ?? key, vars);
}

export function tr(key: MessageKey, vars?: MessageVars): string {
  return translate(get(locale), key, vars);
}

export type Translator = (key: MessageKey, vars?: MessageVars) => string;

export const t = derived(locale, ($locale): Translator => {
  return (key, vars) => translate($locale, key, vars);
});

export function categoryName(categoryId: string, fallback: string, localeValue: Locale): string {
  return CATEGORY_NAMES[localeValue][categoryId] ?? fallback;
}
