<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { api, errorMessage, type Snapshot, type TorrentView } from './lib/api';
  import { downloadCountLabel, formatSpeed } from './lib/format';
  import {
    categoryName,
    currentLocale,
    locale,
    setLocale,
    t,
    tr,
    type Locale,
  } from './lib/i18n';
  import retroIcon from './assets/retro-icon.svg';
  import {
    applyTheme,
    initialTheme,
    readStoredTheme,
    storeTheme,
    type Theme,
  } from './lib/theme';
  import {
    applyDesign,
    initialDesign,
    storeDesign,
    type Design,
  } from './lib/design';
  import AddTorrent from './components/AddTorrent.svelte';
  import AboutDialog from './components/AboutDialog.svelte';
  import CategorySidebar from './components/CategorySidebar.svelte';
  import CloseDialog from './components/CloseDialog.svelte';
  import CreateTorrentDialog from './components/CreateTorrentDialog.svelte';
  import TorrentTable from './components/TorrentTable.svelte';
  import RemoveDialog from './components/RemoveDialog.svelte';
  import ThirdPartyDialog from './components/ThirdPartyDialog.svelte';

  const POLL_INTERVAL_MS = 700;
  const SELECTED_CATEGORY_STORAGE_KEY = 'rusttorrentclient.selectedCategory';

  function readSelectedCategory(): string {
    try {
      return window.localStorage.getItem(SELECTED_CATEGORY_STORAGE_KEY) || 'all';
    } catch {
      return 'all';
    }
  }

  function storeSelectedCategory(categoryId: string) {
    try {
      window.localStorage.setItem(SELECTED_CATEGORY_STORAGE_KEY, categoryId);
    } catch {
      // The active category still works for the current run.
    }
  }

  let snapshot = $state<Snapshot | null>(null);
  let fatalError = $state<string | null>(null);
  let removing = $state<TorrentView[] | null>(null);
  let toast = $state<string | null>(null);
  let changingFolder = $state(false);
  let theme = $state<Theme>(initialTheme());
  let design = $state<Design>(initialDesign());
  let selectedId = $state<string | null>(null);
  let selectedIds = $state<string[]>([]);
  let multiSelectMode = $state(false);
  let selectedCategory = $state(readSelectedCategory());
  let searchQuery = $state('');
  let addDialogMode = $state<'file' | 'magnet' | 'url' | null>(null);
  let createDialogOpen = $state(false);
  let aboutOpen = $state(false);
  let thirdPartyOpen = $state(false);
  let closeDialogOpen = $state(false);
  let actionBusy = $state(false);
  let dropActive = $state(false);
  let dropSupported = $state(true);
  let dropBusy = $state(false);
  let movingPathId = $state<string | null>(null);

  let refreshing = false;
  let refreshAgain = false;
  let lastRefreshError: string | null = null;
  let pollTimer: number | undefined;
  let toastTimer: number | undefined;
  let mounted = false;

  let categories = $derived(snapshot?.categories ?? []);
  let allTorrents = $derived(snapshot?.torrents ?? []);
  $effect(() => {
    if (
      snapshot !== null &&
      selectedCategory !== 'all' &&
      !categories.some((category) => category.id === selectedCategory)
    ) {
      setSelectedCategory('all');
    }
  });
  let categoryTorrents = $derived.by(() => {
    if (selectedCategory === 'all') return allTorrents;
    return allTorrents.filter((torrent) => torrent.categoryId === selectedCategory);
  });
  let searchTerm = $derived(searchQuery.trim().toLowerCase());
  let visibleTorrents = $derived.by(() => {
    if (searchTerm.length === 0) return categoryTorrents;
    return categoryTorrents.filter((torrent) =>
      torrent.name.toLowerCase().includes(searchTerm),
    );
  });
  let selectedTorrent = $derived(
    visibleTorrents.find((torrent) => torrent.id === selectedId) ?? null,
  );
  let selectedTorrents = $derived.by(() => {
    if (selectedIds.length === 0) return [];
    const selected = new Set(selectedIds);
    return visibleTorrents.filter((torrent) => selected.has(torrent.id));
  });
  let actionTargets = $derived(
    multiSelectMode ? selectedTorrents : selectedTorrent ? [selectedTorrent] : [],
  );
  let canStart = $derived(
    !actionBusy && movingPathId === null && actionTargets.some(isStartable),
  );
  let canPause = $derived(
    !actionBusy && movingPathId === null && actionTargets.some(isPausable),
  );
  let canDelete = $derived(
    !actionBusy && movingPathId === null && actionTargets.length > 0,
  );
  let resultLabel = $derived.by(() => {
    if (searchQuery.trim().length > 0) {
      return $t('app.searchFound', {
        visible: visibleTorrents.length,
        total: categoryTorrents.length,
      });
    }
    return downloadCountLabel(visibleTorrents.length, $locale);
  });
  let totalPeers = $derived(
    allTorrents.reduce((total, torrent) => total + torrent.peers, 0),
  );
  let statusCounts = $derived.by(() => {
    const result = {
      total: allTorrents.length,
      active: 0,
      seeding: 0,
      paused: 0,
      errors: 0,
    };
    for (const torrent of allTorrents) {
      if (['metadata', 'checking', 'downloading'].includes(torrent.state)) {
        result.active += 1;
      } else if (torrent.state === 'seeding') {
        result.seeding += 1;
      } else if (torrent.state === 'paused') {
        result.paused += 1;
      } else if (torrent.state === 'error') {
        result.errors += 1;
      }
    }
    return result;
  });
  let emptyState = $derived.by(() => {
    if (allTorrents.length === 0) {
      return {
        title: $t('empty.noDownloads.title'),
        text: $t('empty.noDownloads.text'),
      };
    }
    if (searchQuery.trim().length > 0) {
      return {
        title: $t('empty.notFound.title'),
        text: $t('empty.notFound.text'),
      };
    }
    const category = categories.find((item) => item.id === selectedCategory);
    return {
      title: category
        ? $t('empty.category.title', {
            category: categoryName(category.id, category.name, $locale),
          })
        : $t('empty.categoryFallback.title'),
      text: $t('empty.category.text'),
    };
  });

  function notifyError(message: string) {
    toast = message;
    if (toastTimer !== undefined) {
      window.clearTimeout(toastTimer);
    }
    toastTimer = window.setTimeout(() => {
      toast = null;
      toastTimer = undefined;
    }, 7_000);
  }

  function isStartable(torrent: TorrentView): boolean {
    return (
      torrent.state === 'paused' ||
      (torrent.source === 'external' && torrent.state === 'error')
    );
  }

  function isPausable(torrent: TorrentView): boolean {
    return ['checking', 'downloading', 'seeding'].includes(torrent.state);
  }

  function clearMultiSelection() {
    if (selectedIds.length > 0) selectedIds = [];
  }

  function closeMenus() {
    document
      .querySelectorAll<HTMLDetailsElement>('details.menu[open], details.submenu[open]')
      .forEach((menu) => {
        menu.removeAttribute('open');
      });
  }

  function closeOtherMenus(event: MouseEvent) {
    const current = (event.currentTarget as HTMLElement | null)?.closest('details.menu');
    document.querySelectorAll<HTMLDetailsElement>('details.menu[open]').forEach((menu) => {
      if (menu !== current) {
        menu.removeAttribute('open');
      }
    });
    closeSubmenus();
  }

  function closeSubmenus() {
    document.querySelectorAll<HTMLDetailsElement>('details.submenu[open]').forEach((menu) => {
      menu.removeAttribute('open');
    });
  }

  function closeOtherSubmenus(event: MouseEvent) {
    const current = (event.currentTarget as HTMLElement | null)?.closest('details.submenu');
    document.querySelectorAll<HTMLDetailsElement>('details.submenu[open]').forEach((menu) => {
      if (menu !== current) {
        menu.removeAttribute('open');
      }
    });
  }

  function setTheme(next: Theme) {
    if (next === theme) return;
    theme = next;
    applyTheme(next);
    storeTheme(next);
  }

  function setDesign(next: Design) {
    if (next !== design) {
      design = next;
      applyDesign(next);
      storeDesign(next);
    }
    closeMenus();
  }

  function setLanguage(next: Locale) {
    setLocale(next);
    closeMenus();
    void api.setLanguage(next).catch((error) => {
      notifyError(errorMessage(error));
    });
  }

  async function refreshNow(): Promise<void> {
    if (refreshing) {
      refreshAgain = true;
      return;
    }

    refreshing = true;
    try {
      do {
        refreshAgain = false;
        try {
          const next = await api.getSnapshot();
          snapshot = next;
          if (
            selectedId !== null &&
            !next.torrents.some((torrent) => torrent.id === selectedId)
          ) {
            selectedId = null;
          }
          if (selectedIds.length > 0) {
            const existing = new Set(next.torrents.map((torrent) => torrent.id));
            selectedIds = selectedIds.filter((id) => existing.has(id));
          }
          fatalError = null;
          lastRefreshError = null;
        } catch (error) {
          const message = errorMessage(error);
          if (snapshot === null) {
            fatalError = message;
          } else if (lastRefreshError !== message) {
            lastRefreshError = message;
            notifyError(tr('app.refreshError', { message }));
          }
        }
      } while (refreshAgain);
    } finally {
      refreshing = false;
    }
  }

  function isTorrentFilePath(path: string): boolean {
    return path.toLowerCase().endsWith('.torrent');
  }

  function isDropPointInContent(position: { x: number; y: number }): boolean {
    const scale = window.devicePixelRatio || 1;
    const target = document.elementFromPoint(position.x / scale, position.y / scale);
    return target instanceof Element && target.closest('.content') !== null;
  }

  function hasOpenDialog(): boolean {
    return document.querySelector('dialog[open]') !== null;
  }

  async function addDroppedTorrents(paths: string[]): Promise<void> {
    if (dropBusy) return;
    const torrentPaths = paths.filter(isTorrentFilePath);
    if (torrentPaths.length === 0) {
      notifyError(tr('drop.onlyTorrents'));
      return;
    }

    dropBusy = true;
    const errors: string[] = [];
    let added = 0;
    try {
      for (const path of torrentPaths) {
        try {
          await api.addTorrentFile(path);
          added += 1;
        } catch (error) {
          errors.push(errorMessage(error));
        }
      }
      if (added > 0) {
        await handleAddChanged();
      }
    } finally {
      dropBusy = false;
    }

    if (errors.length === 1) {
      notifyError(errors[0]);
    } else if (errors.length > 1) {
      notifyError(tr('drop.addFailedMany', { count: errors.length, error: errors[0] }));
    }
  }

  onMount(() => {
    mounted = true;
    applyTheme(theme);
    applyDesign(design);
    void api.setLanguage(currentLocale()).catch((error) => {
      notifyError(errorMessage(error));
    });

    const mediaQuery = window.matchMedia('(prefers-color-scheme: dark)');
    const onSystemThemeChange = (event: MediaQueryListEvent) => {
      if (readStoredTheme() !== null) return;
      const next: Theme = event.matches ? 'dark' : 'light';
      theme = next;
      applyTheme(next);
    };
    mediaQuery.addEventListener('change', onSystemThemeChange);

    const onPointerDown = (event: PointerEvent) => {
      const target = event.target;
      if (target instanceof Element && target.closest('details.menu')) return;
      closeMenus();
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') closeMenus();
    };
    window.addEventListener('pointerdown', onPointerDown);
    window.addEventListener('keydown', onKeyDown);

    let unlistenClose: (() => void) | undefined;
    let unlistenDragDrop: (() => void) | undefined;
    void listen('close-requested', () => {
      closeDialogOpen = true;
    })
      .then((unlisten) => {
        if (!mounted) {
          unlisten();
          return;
        }
        unlistenClose = unlisten;
      })
      .catch((error) => {
        notifyError(tr('app.closeSetupError', { message: errorMessage(error) }));
      });

    void getCurrentWebview()
      .onDragDropEvent((event) => {
        const payload = event.payload;
        if (payload.type === 'enter') {
          dropSupported = payload.paths.some(isTorrentFilePath);
          dropActive =
            !dropBusy && !hasOpenDialog() && isDropPointInContent(payload.position);
          return;
        }
        if (payload.type === 'over') {
          dropActive =
            !dropBusy && !hasOpenDialog() && isDropPointInContent(payload.position);
          return;
        }
        if (payload.type === 'drop') {
          dropActive = false;
          if (dropBusy || hasOpenDialog()) return;
          if (!isDropPointInContent(payload.position)) {
            notifyError(tr('drop.outside'));
            return;
          }
          void addDroppedTorrents(payload.paths).catch((error) => {
            notifyError(errorMessage(error));
          });
          return;
        }
        dropActive = false;
      })
      .then((unlisten) => {
        if (!mounted) {
          unlisten();
          return;
        }
        unlistenDragDrop = unlisten;
      })
      .catch((error) => {
        notifyError(tr('app.dropSetupError', { message: errorMessage(error) }));
      });

    void refreshNow();
    pollTimer = window.setInterval(() => {
      if (mounted) {
        void refreshNow();
      }
    }, POLL_INTERVAL_MS);

    return () => {
      mounted = false;
      unlistenClose?.();
      unlistenDragDrop?.();
      mediaQuery.removeEventListener('change', onSystemThemeChange);
      window.removeEventListener('pointerdown', onPointerDown);
      window.removeEventListener('keydown', onKeyDown);
      if (pollTimer !== undefined) window.clearInterval(pollTimer);
      if (toastTimer !== undefined) window.clearTimeout(toastTimer);
    };
  });

  function openAddDialog(mode: 'file' | 'magnet' | 'url') {
    closeMenus();
    addDialogMode = mode;
  }

  function openCreateDialog() {
    closeMenus();
    createDialogOpen = true;
  }

  function selectCategory(categoryId: string) {
    closeMenus();
    setSelectedCategory(categoryId);
    clearMultiSelection();
  }

  function setSelectedCategory(categoryId: string) {
    selectedCategory = categoryId;
    storeSelectedCategory(categoryId);
  }

  function selectTorrent(id: string) {
    closeMenus();
    if (multiSelectMode) {
      selectedIds = selectedIds.includes(id)
        ? selectedIds.filter((selected) => selected !== id)
        : [...selectedIds, id];
    } else {
      selectedId = id;
    }
  }

  async function selectTorrentFromSidebar(torrent: TorrentView) {
    closeMenus();
    multiSelectMode = false;
    selectedIds = [];
    setSelectedCategory(torrent.categoryId);
    searchQuery = '';
    selectedId = torrent.id;
    await tick();
    document
      .querySelector<HTMLElement>(`[data-torrent-id="${CSS.escape(torrent.id)}"]`)
      ?.scrollIntoView({ block: 'nearest' });
  }

  async function openTorrentFolder(torrent: TorrentView) {
    closeMenus();
    if (!torrent.path) return;
    try {
      await api.openDownloadFolder(torrent.path);
    } catch (error) {
      notifyError(errorMessage(error));
    }
  }

  async function changeTorrentPath(torrent: TorrentView) {
    if (movingPathId !== null) return;
    closeMenus();
    try {
      const selected = await open({
        title: tr('path.chooseTitle', { name: torrent.name }),
        directory: true,
        multiple: false,
        defaultPath: torrent.path || undefined,
      });
      if (typeof selected !== 'string') return;
      if (selected === torrent.path) return;

      movingPathId = torrent.id;
      try {
        await api.changeTorrentPath(torrent.id, selected);
        await refreshNow();
      } catch (error) {
        notifyError(errorMessage(error));
        await refreshNow();
      } finally {
        movingPathId = null;
      }
    } catch (error) {
      notifyError(errorMessage(error));
    }
  }

  function toggleMultiSelect() {
    closeMenus();
    if (multiSelectMode) {
      multiSelectMode = false;
      selectedIds = [];
      return;
    }
    multiSelectMode = true;
    selectedIds =
      selectedId !== null && visibleTorrents.some((torrent) => torrent.id === selectedId)
        ? [selectedId]
        : [];
    selectedId = null;
  }

  function openAbout() {
    closeMenus();
    aboutOpen = true;
  }

  function openThirdParty() {
    closeMenus();
    thirdPartyOpen = true;
  }

  function openAboutFromHelp() {
    thirdPartyOpen = false;
    openAbout();
  }

  async function handleAddChanged() {
    setSelectedCategory('all');
    searchQuery = '';
    await refreshNow();
  }

  async function changeFolder() {
    if (changingFolder) return;
    changingFolder = true;

    try {
      const selected = await open({
        title: tr('folder.pickTitle'),
        directory: true,
        multiple: false,
      });

      if (typeof selected !== 'string') return;

      await api.setDownloadDir(selected);
      await refreshNow();
    } catch (error) {
      notifyError(errorMessage(error));
    } finally {
      changingFolder = false;
    }
  }

  async function runAction(action: 'start' | 'pause') {
    if (actionBusy) return;
    const targets = actionTargets.filter(action === 'start' ? isStartable : isPausable);
    if (targets.length === 0) return;

    closeMenus();
    actionBusy = true;
    const errors: string[] = [];
    try {
      for (const torrent of targets) {
        try {
          if (action === 'start') {
            await api.resumeTorrent(torrent.id);
          } else {
            await api.pauseTorrent(torrent.id);
          }
        } catch (error) {
          errors.push(`${torrent.name}: ${errorMessage(error)}`);
        }
      }
      await refreshNow();
    } finally {
      actionBusy = false;
    }
    if (errors.length > 0) {
      notifyError(
        errors.length === 1
          ? errors[0]
          : tr('app.actionFailedMany', { count: errors.length, error: errors[0] }),
      );
    }
  }

  async function setTorrentCategory(id: string, categoryId: string) {
    closeMenus();
    try {
      await api.setTorrentCategory(id, categoryId);
      await refreshNow();
    } catch (error) {
      notifyError(errorMessage(error));
      await refreshNow();
    }
  }

  function openRemoveDialog() {
    closeMenus();
    if (actionTargets.length === 0) return;
    removing = [...actionTargets];
  }

  async function confirmRemoval(deleteFiles: boolean) {
    const targets = removing;
    if (!targets || targets.length === 0) return;

    const removed = new Set<string>();
    const errors: string[] = [];
    for (const target of targets) {
      try {
        await api.removeTorrent(target.id, deleteFiles);
        removed.add(target.id);
      } catch (error) {
        errors.push(`${target.name}: ${errorMessage(error)}`);
      }
    }

    removing = null;
    if (selectedId !== null && removed.has(selectedId)) {
      selectedId = null;
    }
    if (selectedIds.length > 0 && removed.size > 0) {
      selectedIds = selectedIds.filter((id) => !removed.has(id));
    }
    await refreshNow();

    if (errors.length > 0) {
      notifyError(
        errors.length === 1
          ? errors[0]
          : tr('app.deleteFailedMany', { count: errors.length, error: errors[0] }),
      );
    }
  }

  async function exitApp() {
    closeMenus();
    try {
      await api.quitApp();
    } catch (error) {
      notifyError(errorMessage(error));
    }
  }

  async function resolveCloseDialog(action: 'tray' | 'quit', remember: boolean) {
    closeMenus();
    try {
      await api.resolveCloseAction(action, remember);
    } catch (error) {
      notifyError(errorMessage(error));
      throw error;
    }
  }

  function closeCloseDialog() {
    closeDialogOpen = false;
  }

  async function cancelCloseDialog() {
    closeDialogOpen = false;
    closeMenus();
    try {
      await api.resolveCloseAction('cancel', false);
    } catch (error) {
      notifyError(errorMessage(error));
    }
  }
</script>

<svelte:head>
  <title>rusttorrentclient</title>
</svelte:head>

<div class="app-shell">
  <header class="app-header neu-raised">
    <div class="brand">
      <span class="brand__mark" aria-hidden="true">
        <img src={retroIcon} alt="" draggable="false" />
      </span>
      <span class="brand__text">
        <span class="brand__name">rusttorrentclient</span>
        <span class="brand__meta">{$t('brand.meta')}</span>
      </span>
    </div>

    <nav class="menu-bar" aria-label={$t('menu.mainAria')}>
      <details class="menu">
        <summary onclick={closeOtherMenus}>{$t('menu.file')}</summary>
        <div class="menu-panel neu-raised">
          <button class="menu-item" type="button" onclick={() => openAddDialog('file')}>
            {$t('menu.addTorrent')}
          </button>
          <button class="menu-item" type="button" onclick={() => openAddDialog('magnet')}>
            {$t('menu.addMagnet')}
          </button>
          <button class="menu-item" type="button" onclick={() => openAddDialog('url')}>
            {$t('menu.addFileUrl')}
          </button>
          <button class="menu-item" type="button" onclick={openCreateDialog}>
            {$t('menu.createTorrent')}
          </button>
          <hr class="menu-separator" />
          <button class="menu-item" type="button" onclick={() => void exitApp()}>
            {$t('menu.exit')}
          </button>
        </div>
      </details>
      <details class="menu">
        <summary onclick={closeOtherMenus}>{$t('menu.settings')}</summary>
        <div class="menu-panel neu-raised">
          <details class="submenu">
            <summary class="menu-item submenu__summary" onclick={closeOtherSubmenus}>
              <span>{$t('menu.styles')}</span>
              <span class="submenu__chevron" aria-hidden="true">›</span>
            </summary>
            <div
              class="submenu-panel neu-raised"
              role="group"
              aria-label={$t('menu.designAria')}
            >
              <button
                class="menu-item submenu__choice"
                class:is-selected={design === 'flat'}
                type="button"
                aria-pressed={design === 'flat'}
                onclick={() => setDesign('flat')}
              >
                <span
                  class="menu-item__mark"
                  class:is-selected={design === 'flat'}
                  aria-hidden="true"
                ></span>
                <span>{$t('design.flat')}</span>
              </button>
              <button
                class="menu-item submenu__choice"
                class:is-selected={design === 'new-retro'}
                type="button"
                aria-pressed={design === 'new-retro'}
                onclick={() => setDesign('new-retro')}
              >
                <span
                  class="menu-item__mark"
                  class:is-selected={design === 'new-retro'}
                  aria-hidden="true"
                ></span>
                <span>{$t('design.newRetro')}</span>
              </button>
            </div>
          </details>
          <details class="submenu">
            <summary class="menu-item submenu__summary" onclick={closeOtherSubmenus}>
              <span>{$t('menu.language')}</span>
              <span class="submenu__chevron" aria-hidden="true">›</span>
            </summary>
            <div
              class="submenu-panel neu-raised"
              role="group"
              aria-label={$t('menu.languageAria')}
            >
              <button
                class="menu-item submenu__choice"
                class:is-selected={$locale === 'ru'}
                type="button"
                aria-pressed={$locale === 'ru'}
                onclick={() => setLanguage('ru')}
              >
                <span
                  class="menu-item__mark"
                  class:is-selected={$locale === 'ru'}
                  aria-hidden="true"
                ></span>
                <span>{$t('language.ru')}</span>
              </button>
              <button
                class="menu-item submenu__choice"
                class:is-selected={$locale === 'en'}
                type="button"
                aria-pressed={$locale === 'en'}
                onclick={() => setLanguage('en')}
              >
                <span
                  class="menu-item__mark"
                  class:is-selected={$locale === 'en'}
                  aria-hidden="true"
                ></span>
                <span>{$t('language.en')}</span>
              </button>
            </div>
          </details>
        </div>
      </details>
      <button class="menu-button" type="button" onclick={openThirdParty}>
        {$t('menu.help')}
      </button>
    </nav>

    <div class="header-tools">
      <div class="theme-switch neu-inset" role="group" aria-label={$t('menu.themeAria')}>
        <button
          class="theme-switch__btn"
          class:is-active={theme === 'light'}
          type="button"
          aria-label={$t('menu.lightTheme')}
          title={$t('menu.lightTheme')}
          aria-pressed={theme === 'light'}
          onclick={() => setTheme('light')}
        >
          <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <circle cx="12" cy="12" r="4" stroke="currentColor" stroke-width="1.7" />
            <path
              d="M12 2v2m0 16v2M4.93 4.93l1.41 1.41m11.32 11.32 1.41 1.41M2 12h2m16 0h2M4.93 19.07l1.41-1.41M17.66 6.34l1.41-1.41"
              stroke="currentColor"
              stroke-width="1.7"
              stroke-linecap="round"
            />
          </svg>
        </button>
        <button
          class="theme-switch__btn"
          class:is-active={theme === 'dark'}
          type="button"
          aria-label={$t('menu.darkTheme')}
          title={$t('menu.darkTheme')}
          aria-pressed={theme === 'dark'}
          onclick={() => setTheme('dark')}
        >
          <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <path
              d="M20.2 14.2A8.4 8.4 0 0 1 9.8 3.8 8.5 8.5 0 1 0 20.2 14.2Z"
              stroke="currentColor"
              stroke-width="1.7"
              stroke-linecap="round"
              stroke-linejoin="round"
            />
          </svg>
        </button>
      </div>
    </div>
  </header>

  <section class="toolbar-bar neu-raised" aria-label={$t('toolbar.aria')}>
    <div class="toolbar-actions">
      <button
        class="btn primary"
        type="button"
        aria-label={$t('toolbar.add')}
        title={$t('toolbar.add')}
        onclick={() => openAddDialog('file')}
      >
        <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path
            d="M12 5v14M5 12h14"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
          />
        </svg>
      </button>
      <button
        class="btn secondary"
        class:is-active={multiSelectMode}
        type="button"
        disabled={snapshot === null}
        aria-pressed={multiSelectMode}
        aria-label={multiSelectMode
          ? $t('toolbar.exitMultiSelect')
          : $t('toolbar.selectMultiple')}
        title={multiSelectMode
          ? $t('toolbar.exitMultiSelect')
          : $t('toolbar.selectMultiple')}
        onclick={toggleMultiSelect}
      >
        <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path
            d="m4 7 1.6 1.6L8.8 5.2M4 17l1.6 1.6 3.2-3.4M12 7h8M12 17h8"
            stroke="currentColor"
            stroke-width="1.7"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>
      </button>
      <button
        class="btn secondary"
        type="button"
        disabled={!canStart}
        aria-label={multiSelectMode ? $t('toolbar.resumeMany') : $t('toolbar.resumeOne')}
        title={multiSelectMode ? $t('toolbar.resumeMany') : $t('toolbar.resumeOne')}
        onclick={() => void runAction('start')}
      >
        <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path d="m8 5 11 7-11 7V5Z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" />
        </svg>
      </button>
      <button
        class="btn secondary"
        type="button"
        disabled={!canPause}
        aria-label={multiSelectMode ? $t('toolbar.pauseMany') : $t('toolbar.pauseOne')}
        title={multiSelectMode ? $t('toolbar.pauseMany') : $t('toolbar.pauseOne')}
        onclick={() => void runAction('pause')}
      >
        <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path d="M9 5v14M15 5v14" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" />
        </svg>
      </button>
      <button
        class="btn secondary toolbar-delete"
        type="button"
        disabled={!canDelete}
        aria-label={multiSelectMode ? $t('toolbar.deleteMany') : $t('toolbar.deleteOne')}
        title={multiSelectMode ? $t('toolbar.deleteMany') : $t('toolbar.deleteOne')}
        onclick={openRemoveDialog}
      >
        <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path
            d="M5 7h14M10 7V4h4v3m-7 0 1 13h8l1-13M10 11v5m4-5v5"
            stroke="currentColor"
            stroke-width="1.6"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>
      </button>
    </div>

    <div
      class="folder-control"
      title={snapshot ? `${snapshot.downloadDir}\n${$t('folder.changeTitle')}` : ''}
    >
      <span class="folder-control__label">{$t('folder.label')}</span>
      <span class="folder-control__path">{snapshot?.downloadDir ?? $t('folder.loading')}</span>
      <button
        class="btn secondary small"
        type="button"
        onclick={changeFolder}
        disabled={snapshot === null || changingFolder}
        title={$t('folder.changeTitle')}
        aria-label={$t('folder.label')}
      >
        {changingFolder ? $t('folder.choosing') : $t('folder.change')}
      </button>
    </div>
  </section>

  <main class="workspace">
  <CategorySidebar
    {categories}
    torrents={allTorrents}
    selected={selectedCategory}
    selectedTorrentId={selectedId}
    onSelect={selectCategory}
    onSelectTorrent={selectTorrentFromSidebar}
    onDropTorrent={setTorrentCategory}
  />

    <section class="content neu-raised" aria-label={$t('content.aria')}>
      {#if fatalError && snapshot === null}
        <div class="fatal-card" role="alert">
          <div>
            <span class="eyebrow">{$t('content.engineFailed')}</span>
            <p>{fatalError}</p>
          </div>
          <button class="btn secondary small" type="button" onclick={() => void refreshNow()}>
            {$t('content.retry')}
          </button>
        </div>
      {:else}
        <div class="content-head">
          <div class="content-title">
            <h2>{$t('content.title')}</h2>
            <span class="content-count">{resultLabel}</span>
            {#if multiSelectMode}
              <span class="content-count selection-count">
                {$t('content.selected', { count: selectedTorrents.length })}
              </span>
            {/if}
          </div>
          <div class="search">
            <svg class="search__icon" viewBox="0 0 24 24" fill="none" aria-hidden="true">
              <circle cx="11" cy="11" r="6.5" stroke="currentColor" stroke-width="1.6" />
              <path d="m16 16 4 4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />
            </svg>
    <input
              type="text"
              bind:value={searchQuery}
              oninput={clearMultiSelection}
              placeholder={$t('search.placeholder')}
              aria-label={$t('search.aria')}
              disabled={snapshot === null}
              autocomplete="off"
              spellcheck="false"
            />
            {#if searchQuery.length > 0}
              <button
                class="search__clear"
                type="button"
                aria-label={$t('search.clear')}
                title={$t('search.clear')}
                onclick={() => (searchQuery = '')}
              >
                ×
              </button>
            {/if}
          </div>
        </div>

        {#if snapshot === null}
          <p class="loading">{$t('content.loadingList')}</p>
        {:else if visibleTorrents.length === 0}
          <div class="empty">
            <span class="empty__icon" aria-hidden="true">
              <svg viewBox="0 0 24 24" fill="none">
                <path
                  d="M12 4v10m0 0 4-4m-4 4-4-4M5 19h14"
                  stroke="currentColor"
                  stroke-width="1.6"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                />
              </svg>
            </span>
            <div>
              <h3>{emptyState.title}</h3>
              <p>{emptyState.text}</p>
            </div>
          </div>
        {:else}
          <TorrentTable
            torrents={visibleTorrents}
            {categories}
            selectedId={multiSelectMode ? null : (selectedTorrent?.id ?? selectedId)}
    {selectedIds}
    multiSelect={multiSelectMode}
    {movingPathId}
    onSelect={selectTorrent}
    onChangeCategory={setTorrentCategory}
    onOpenFolder={openTorrentFolder}
    onChangePath={changeTorrentPath}
  />
        {/if}
      {/if}

      {#if dropActive}
        <div
          class="drop-overlay"
          class:drop-overlay--unsupported={!dropSupported}
          role="status"
          aria-live="polite"
        >
          <div class="drop-overlay__panel neu-raised">
            <span class="drop-overlay__icon" aria-hidden="true">
              <svg viewBox="0 0 24 24" fill="none">
                <path
                  d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8l-5-5Z"
                  stroke="currentColor"
                  stroke-width="1.6"
                  stroke-linejoin="round"
                />
                <path
                  d="M14 3v5h5M9 14h6M12 11v6"
                  stroke="currentColor"
                  stroke-width="1.6"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                />
              </svg>
            </span>
            <strong class="drop-overlay__title">
              {$t(dropSupported ? 'drop.title' : 'drop.unsupportedTitle')}
            </strong>
            <span class="drop-overlay__hint">
              {$t(dropSupported ? 'drop.hint' : 'drop.unsupportedHint')}
            </span>
          </div>
        </div>
      {/if}
    </section>
  </main>

  <footer class="status-bar neu-inset" aria-label={$t('statusbar.aria')}>
    <div class="status-group">
      <span class="status-item">{$t('statusbar.total')}: <strong>{statusCounts.total}</strong></span>
      <span class="status-item">{$t('statusbar.active')}: <strong>{statusCounts.active}</strong></span>
      <span class="status-item">{$t('statusbar.seeding')}: <strong>{statusCounts.seeding}</strong></span>
      <span class="status-item">{$t('statusbar.paused')}: <strong>{statusCounts.paused}</strong></span>
      <span class="status-item">{$t('statusbar.errors')}: <strong>{statusCounts.errors}</strong></span>
    </div>
    <div class="status-group status-group--right">
      <span class="status-item">{$t('statusbar.peers')}: <strong>{totalPeers}</strong></span>
      <span class="status-speed status-speed--down">
        ↓ {formatSpeed(snapshot?.totalDownloadSpeed ?? 0, $locale)}
      </span>
      <span class="status-speed status-speed--up">
        ↑ {formatSpeed(snapshot?.totalUploadSpeed ?? 0, $locale)}
      </span>
      {#if snapshot}
        <span class="status-version">v{snapshot.version}</span>
      {/if}
    </div>
  </footer>

  {#if addDialogMode}
    <AddTorrent
      initialFocus={addDialogMode}
      onChanged={handleAddChanged}
      onError={notifyError}
      onClose={() => (addDialogMode = null)}
    />
  {/if}

  {#if createDialogOpen}
    <CreateTorrentDialog
      onCreated={handleAddChanged}
      onClose={() => (createDialogOpen = false)}
    />
  {/if}

  {#if removing}
    <RemoveDialog
      torrents={removing}
      onCancel={() => (removing = null)}
      onConfirm={confirmRemoval}
    />
  {/if}

  {#if aboutOpen}
    <AboutDialog version={snapshot?.version ?? '0.1.0'} onClose={() => (aboutOpen = false)} />
  {/if}

  {#if thirdPartyOpen}
    <ThirdPartyDialog
      onClose={() => (thirdPartyOpen = false)}
      onAbout={openAboutFromHelp}
    />
  {/if}

  {#if closeDialogOpen}
    <CloseDialog
      onResolve={resolveCloseDialog}
      onClose={closeCloseDialog}
      onCancel={cancelCloseDialog}
    />
  {/if}

  {#if toast}
    <div class="toast" role="alert">
      <span>{toast}</span>
      <button
        type="button"
        aria-label={$t('toast.close')}
        onclick={() => {
          toast = null;
          if (toastTimer !== undefined) window.clearTimeout(toastTimer);
          toastTimer = undefined;
        }}
      >
        ×
      </button>
    </div>
  {/if}
</div>

<style>
  .app-shell {
    display: flex;
    flex-direction: column;
    gap: 12px;
    height: 100vh;
    padding: 16px 20px;
    overflow: hidden;
  }

  .app-header {
    z-index: 20;
    display: flex;
    flex: 0 0 auto;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px 20px;
    padding: 12px 18px;
    border-radius: 22px;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .brand__mark {
    display: block;
    flex: 0 0 auto;
    width: 42px;
    height: 42px;
  }

  .brand__mark img {
    display: block;
    width: 100%;
    height: 100%;
    image-rendering: pixelated;
  }

  .brand__text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .brand__name {
    font-size: 16px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .brand__meta {
    color: var(--faint);
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.15em;
    text-transform: uppercase;
  }

  .header-tools {
    display: flex;
    align-items: center;
    margin-left: auto;
  }

  .menu-bar {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .menu {
    position: relative;
  }

  .menu > summary,
  .menu-button {
    display: block;
    padding: 8px 12px;
    color: var(--muted);
    font-family: inherit;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    list-style: none;
    background: transparent;
    border: 0;
    border-radius: 10px;
    transition:
      background-color 140ms ease,
      color 140ms ease;
  }

  .menu > summary::-webkit-details-marker {
    display: none;
  }

  .menu > summary:hover,
  .menu-button:hover {
    color: var(--text);
    background: var(--surface-flat);
  }

  .menu[open] > summary {
    color: var(--accent-text);
    background: var(--accent-soft);
  }

  .menu > summary:focus-visible,
  .menu-button:focus-visible {
    outline: 2px solid var(--focus-outline);
    outline-offset: 2px;
  }

  .menu-panel {
    position: absolute;
    top: calc(100% + 8px);
    left: 0;
    z-index: 60;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 214px;
    padding: 8px;
    background: var(--surface-raised);
    border-radius: 16px;
    box-shadow: var(--shadow-raised-sm);
  }

  .menu-item {
    width: 100%;
    padding: 9px 10px;
    color: var(--text);
    font: inherit;
    font-size: 13px;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
    background: transparent;
    border: 0;
    border-radius: 10px;
    transition:
      background-color 140ms ease,
      color 140ms ease;
  }

  .menu-item:hover:not(:disabled) {
    color: var(--accent-text);
    background: var(--accent-soft);
  }

  .menu-item:disabled {
    cursor: not-allowed;
    opacity: 0.45;
  }

  .menu-item:focus-visible {
    outline: 2px solid var(--focus-outline);
    outline-offset: 2px;
  }

  .menu-separator {
    width: 100%;
    margin: 5px 0;
    border: 0;
    border-top: 1px solid var(--hairline);
  }

  .submenu {
    position: relative;
  }

  .submenu > summary {
    list-style: none;
  }

  .submenu > summary::-webkit-details-marker {
    display: none;
  }

  .submenu__summary {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
  }

  .submenu__chevron {
    color: var(--faint);
    font-size: 15px;
    line-height: 1;
    transition: transform 140ms ease;
  }

  .submenu[open] > .submenu__summary .submenu__chevron {
    color: var(--accent-text);
    transform: rotate(90deg);
  }

  .submenu-panel {
    position: absolute;
    top: -8px;
    left: calc(100% + 6px);
    z-index: 70;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 196px;
    padding: 8px;
    background: var(--surface-raised);
    border-radius: 16px;
    box-shadow: var(--shadow-raised-sm);
  }

  .submenu__choice {
    display: flex;
    align-items: center;
    gap: 9px;
  }

  .menu-item__mark {
    display: block;
    flex: 0 0 auto;
    width: 10px;
    height: 10px;
    background: var(--surface-flat);
    border: 1px solid var(--hairline);
    border-radius: 2px;
    box-shadow: var(--shadow-inset-xs);
  }

  .menu-item__mark.is-selected {
    background: var(--accent);
    border-color: var(--accent-deep);
    box-shadow: var(--shadow-raised-xs);
  }

  .submenu__choice.is-selected {
    color: var(--accent-text);
    background: var(--accent-soft);
  }

  .theme-switch {
    display: flex;
    align-items: center;
    gap: 3px;
    height: 38px;
    padding: 4px;
    border-radius: 999px;
  }

  .theme-switch__btn {
    display: grid;
    place-items: center;
    width: 31px;
    height: 30px;
    padding: 0;
    color: var(--faint);
    cursor: pointer;
    background: transparent;
    border: 0;
    border-radius: 999px;
    transition:
      background-color 160ms ease,
      box-shadow 160ms ease,
      color 160ms ease,
      transform 160ms ease;
  }

  .theme-switch__btn:hover {
    color: var(--text);
  }

  .theme-switch__btn:active {
    transform: translateY(1px);
  }

  .theme-switch__btn.is-active {
    color: var(--accent-text);
    background: var(--surface-raised);
    box-shadow: var(--shadow-raised-xs);
  }

  .theme-switch__btn:focus-visible {
    outline: 2px solid var(--focus-outline);
    outline-offset: 2px;
  }

  .theme-switch__btn svg {
    width: 15px;
    height: 15px;
  }

  .toolbar-bar {
    z-index: 5;
    display: flex;
    flex: 0 0 auto;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px 18px;
    padding: 10px 16px;
    border-radius: 20px;
    box-shadow: var(--shadow-raised-sm);
  }

  .toolbar-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .toolbar-actions .btn {
    width: 38px;
    height: 38px;
    padding: 0;
    gap: 0;
  }

  .toolbar-actions .btn svg {
    flex: 0 0 auto;
    width: 17px;
    height: 17px;
  }

  .toolbar-actions .btn.is-active {
    color: var(--accent-text);
    background: var(--accent-soft);
    box-shadow: inset 0 0 0 1px var(--accent-line);
  }

  .toolbar-delete:hover:not(:disabled) {
    color: var(--bad);
  }

  .folder-control {
    display: flex;
    flex: 1 1 300px;
    align-items: center;
    justify-content: flex-end;
    gap: 9px;
    min-width: 0;
  }

  .folder-control__label {
    color: var(--faint);
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    white-space: nowrap;
  }

  .folder-control__path {
    min-width: 0;
    max-width: 360px;
    padding: 6px 10px;
    overflow: hidden;
    color: var(--text);
    font-family: var(--font-mono);
    font-size: 11px;
    text-overflow: ellipsis;
    white-space: nowrap;
    background: var(--surface-flat);
    border-radius: 10px;
    box-shadow: var(--shadow-inset-sm);
  }

  .workspace {
    display: grid;
    flex: 1;
    grid-template-columns: 228px minmax(0, 1fr);
    gap: 12px;
    min-height: 0;
  }

  .content {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    padding: 16px 18px;
    overflow: hidden;
    isolation: isolate;
    border-radius: 24px;
  }

  .drop-overlay {
    position: absolute;
    inset: 0;
    z-index: 50;
    display: grid;
    padding: 22px;
    place-items: center;
    background: color-mix(in srgb, var(--surface-raised) 84%, transparent);
    border: 2px dashed var(--accent);
    border-radius: inherit;
    pointer-events: none;
    backdrop-filter: blur(2px);
  }

  .drop-overlay--unsupported {
    border-color: var(--bad-line);
  }

  .drop-overlay__panel {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 7px;
    max-width: 430px;
    padding: 22px 28px;
    color: var(--text);
    text-align: center;
    border-radius: 18px;
  }

  .drop-overlay__icon {
    display: grid;
    width: 52px;
    height: 52px;
    margin-bottom: 2px;
    place-items: center;
    color: var(--accent-text);
    background: var(--accent-soft);
    border: 1px solid var(--accent-line);
    border-radius: 16px;
  }

  .drop-overlay__icon svg {
    width: 26px;
    height: 26px;
  }

  .drop-overlay--unsupported .drop-overlay__icon {
    color: var(--bad);
    background: var(--bad-soft);
    border-color: var(--bad-line);
  }

  .drop-overlay__title {
    font-size: 17px;
    font-weight: 650;
    letter-spacing: -0.01em;
  }

  .drop-overlay__hint {
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.45;
  }

  .content-head {
    display: flex;
    flex: 0 0 auto;
    flex-wrap: wrap;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px 18px;
    margin-bottom: 12px;
  }

  .content-title {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }

  .content-title h2 {
    margin: 0;
    font-size: 19px;
    font-weight: 650;
    letter-spacing: -0.025em;
  }

  .content-count {
    padding: 5px 10px;
    color: var(--muted);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    background: var(--surface-flat);
    border-radius: 999px;
    box-shadow: var(--shadow-inset-xs);
  }

  .selection-count {
    color: var(--accent-text);
    background: var(--accent-soft);
    box-shadow: inset 0 0 0 1px var(--accent-line);
  }

  .search {
    position: relative;
    flex: 0 1 300px;
    min-width: 220px;
  }

  .search__icon {
    position: absolute;
    top: 50%;
    left: 12px;
    width: 15px;
    height: 15px;
    color: var(--faint);
    pointer-events: none;
    transform: translateY(-50%);
  }

  .search input {
    width: 100%;
    height: 38px;
    padding: 0 36px 0 36px;
    color: var(--text);
    font: inherit;
    font-size: 12.5px;
    background: var(--surface-flat);
    border: 0;
    border-radius: 12px;
    box-shadow: var(--shadow-inset-sm);
    outline: none;
    transition: box-shadow 160ms ease;
  }

  .search input::placeholder {
    color: var(--placeholder);
  }

  .search input:focus {
    box-shadow:
      var(--shadow-inset-sm),
      0 0 0 3px var(--focus-ring);
  }

  .search input:disabled {
    opacity: 0.55;
  }

  .search__clear {
    position: absolute;
    top: 50%;
    right: 8px;
    display: grid;
    width: 24px;
    height: 24px;
    padding: 0;
    place-items: center;
    color: var(--faint);
    font: inherit;
    font-size: 17px;
    line-height: 1;
    cursor: pointer;
    background: transparent;
    border: 0;
    border-radius: 50%;
    transform: translateY(-50%);
  }

  .search__clear:hover {
    color: var(--text);
    background: var(--surface-raised);
    box-shadow: var(--shadow-raised-xs);
  }

  .search__clear:focus-visible {
    outline: 2px solid var(--focus-outline);
    outline-offset: 2px;
  }

  .loading {
    margin: 0;
    padding: 18px 4px;
    color: var(--muted);
    font-size: 13px;
  }

  .empty {
    display: flex;
    flex: 1;
    align-items: center;
    justify-content: center;
    gap: 18px;
    min-height: 0;
    padding: 24px;
    color: var(--muted);
    text-align: left;
  }

  .empty__icon {
    display: grid;
    flex: 0 0 auto;
    width: 52px;
    height: 52px;
    place-items: center;
    color: var(--accent-text);
    background: var(--accent-soft);
    border: 1px solid var(--accent-line);
    border-radius: 16px;
    box-shadow: var(--shadow-raised-xs);
  }

  .empty__icon svg {
    width: 24px;
    height: 24px;
  }

  .empty h3 {
    margin: 0 0 4px;
    color: var(--text);
    font-size: 15px;
    font-weight: 650;
  }

  .empty p {
    margin: 0;
    font-size: 13px;
    line-height: 1.55;
  }

  .fatal-card {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 18px;
    color: var(--bad);
    background: var(--bad-soft);
    border: 1px solid var(--bad-line);
    border-radius: 16px;
  }

  .fatal-card .eyebrow {
    color: var(--bad);
  }

  .fatal-card p {
    margin: 6px 0 0;
    overflow-wrap: anywhere;
    color: var(--bad);
    font-size: 13px;
    line-height: 1.55;
  }

  .status-bar {
    display: flex;
    flex: 0 0 auto;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 18px;
    padding: 10px 16px;
    color: var(--muted);
    font-size: 11.5px;
    border-radius: 18px;
  }

  .status-group {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 14px;
  }

  .status-group--right {
    justify-content: flex-end;
  }

  .status-item {
    white-space: nowrap;
  }

  .status-item strong {
    color: var(--text);
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }

  .status-speed {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .status-speed--down {
    color: var(--download-text);
  }

  .status-speed--up {
    color: var(--ok);
  }

  .status-version {
    color: var(--faint);
    font-family: var(--font-mono);
    font-size: 10.5px;
  }

  .toast {
    position: fixed;
    right: 24px;
    bottom: 24px;
    z-index: 80;
    display: flex;
    align-items: flex-start;
    gap: 12px;
    width: min(480px, calc(100vw - 48px));
    padding: 14px 16px;
    color: var(--text);
    font-size: 13px;
    line-height: 1.45;
    background: var(--surface-raised);
    border: 1px solid var(--bad-line);
    border-radius: 18px;
    box-shadow:
      var(--shadow-raised-sm),
      0 18px 46px var(--modal-shadow);
  }

  .toast span {
    flex: 1;
    min-width: 0;
    padding-top: 2px;
    overflow-wrap: anywhere;
  }

  .toast button {
    display: grid;
    flex: 0 0 auto;
    width: 28px;
    height: 28px;
    padding: 0;
    place-items: center;
    color: var(--muted);
    font: inherit;
    font-size: 18px;
    line-height: 1;
    cursor: pointer;
    background: var(--surface-raised);
    border: 0;
    border-radius: 50%;
    box-shadow: var(--shadow-raised-xs);
  }

  .toast button:hover {
    color: var(--accent-text);
  }

  .toast button:active {
    box-shadow: var(--shadow-inset-sm);
  }

  .toast button:focus-visible {
    outline: 2px solid var(--focus-outline);
    outline-offset: 2px;
  }

  @media (max-width: 1040px) {
    .app-shell {
      padding: 12px;
    }

    .workspace {
      grid-template-columns: 220px minmax(0, 1fr);
    }

    .folder-control__path {
      max-width: 220px;
    }
  }

  @media (max-width: 880px) {
    .app-shell {
      gap: 10px;
    }

    .app-header {
      padding: 11px 14px;
    }

    .menu > summary {
      padding: 7px 9px;
    }

    .workspace {
      grid-template-columns: 220px minmax(0, 1fr);
      gap: 10px;
    }

    .content {
      padding: 12px;
    }

    .content-title h2 {
      font-size: 17px;
    }

    .folder-control__label {
      display: none;
    }

    .status-bar {
      padding: 8px 12px;
    }

    .search {
      flex-basis: 100%;
    }
  }
</style>
