<script lang="ts">
  import type { CategoryView, TorrentView } from '../lib/api';
  import { categoryName, locale, t } from '../lib/i18n';

  interface Props {
    categories: CategoryView[];
    torrents: TorrentView[];
    selected: string;
    selectedTorrentId: string | null;
    onSelect: (categoryId: string) => void;
    onSelectTorrent: (torrent: TorrentView) => void;
  }

  let { categories, torrents, selected, selectedTorrentId, onSelect, onSelectTorrent }: Props =
    $props();

  const TREE_ROW_HEIGHT = 30;
  const MAX_VISIBLE_TREE_ITEMS = 7;
  const TREE_LIST_PADDING = 2;
  const TREE_MAX_HEIGHT = `${TREE_ROW_HEIGHT * MAX_VISIBLE_TREE_ITEMS + TREE_LIST_PADDING * 2}px`;

  let expanded = $state<Record<string, boolean>>({});

  const counts = $derived.by(() => {
    const result: Record<string, number> = { all: torrents.length };
    for (const category of categories) {
      result[category.id] = 0;
    }
    for (const torrent of torrents) {
      result[torrent.categoryId] = (result[torrent.categoryId] ?? 0) + 1;
    }
    return result;
  });

  let torrentsByCategory = $derived.by(() => {
    const groups: Record<string, TorrentView[]> = {};
    for (const category of categories) {
      groups[category.id] = [];
    }
    for (const torrent of torrents) {
      (groups[torrent.categoryId] ??= []).push(torrent);
    }
    return groups;
  });

  function toggleCategory(categoryId: string, hasChildren: boolean) {
    onSelect(categoryId);
    if (hasChildren) {
      expanded = { ...expanded, [categoryId]: !expanded[categoryId] };
    }
  }
</script>

<aside
  class="sidebar neu-raised"
  aria-label={$t('sidebar.aria')}
  style={`--tree-max-height: ${TREE_MAX_HEIGHT}; --tree-row-height: ${TREE_ROW_HEIGHT}px;`}
>
  <div class="sidebar__head">
    <span class="eyebrow">{$t('sidebar.navigation')}</span>
    <h2>{$t('sidebar.categories')}</h2>
  </div>

  <nav class="category-nav" aria-label={$t('sidebar.filterAria')}>
    <button
      class="category-row"
      class:is-active={selected === 'all'}
      type="button"
      aria-pressed={selected === 'all'}
      title={$t('sidebar.showAllTitle')}
      onclick={() => onSelect('all')}
    >
      <span class="category-row__icon" aria-hidden="true">
        <svg viewBox="0 0 24 24" fill="none">
          <path
            d="M4 8.5 12 4l8 4.5v7L12 20l-8-4.5v-7Z"
            stroke="currentColor"
            stroke-width="1.5"
            stroke-linejoin="round"
          />
          <path
            d="M4 8.5 12 13l8-4.5M12 13v7"
            stroke="currentColor"
            stroke-width="1.5"
            stroke-linejoin="round"
          />
        </svg>
      </span>
      <span class="category-row__name">{$t('sidebar.allDownloads')}</span>
      <span class="category-row__count">{counts.all}</span>
    </button>

    <div class="category-group">
      {#each categories as category (category.id)}
        {@const children = torrentsByCategory[category.id] ?? []}
        {@const hasChildren = children.length > 0}
        {@const isExpanded = hasChildren && Boolean(expanded[category.id])}
        <div class="category-branch">
          <button
            class="category-row category-row--nested"
            class:is-active={selected === category.id}
            class:is-expanded={isExpanded}
            type="button"
            aria-pressed={selected === category.id}
            aria-expanded={hasChildren ? isExpanded : false}
            aria-controls={hasChildren ? `category-tree-${category.id}` : undefined}
            title={$t('sidebar.showCategoryTitle', {
              category: categoryName(category.id, category.name, $locale),
            })}
            onclick={() => toggleCategory(category.id, hasChildren)}
          >
            <span
              class="category-row__chevron"
              class:is-expanded={isExpanded}
              class:is-hidden={!hasChildren}
              aria-hidden="true"
            >
              <svg viewBox="0 0 24 24" fill="none">
                <path
                  d="m9 6 6 6-6 6"
                  stroke="currentColor"
                  stroke-width="1.8"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                />
              </svg>
            </span>
            <span class="category-row__icon" aria-hidden="true">
              <svg viewBox="0 0 24 24" fill="none">
                <path
                  d="M3.5 7.5A1.5 1.5 0 0 1 5 6h4.2l1.8 2H19a1.5 1.5 0 0 1 1.5 1.5v8A1.5 1.5 0 0 1 19 19H5a1.5 1.5 0 0 1-1.5-1.5v-10Z"
                  stroke="currentColor"
                  stroke-width="1.5"
                  stroke-linejoin="round"
                />
              </svg>
            </span>
            <span class="category-row__name">
              {categoryName(category.id, category.name, $locale)}
            </span>
            <span class="category-row__count">{children.length}</span>
          </button>

          {#if isExpanded}
            <ul class="category-tree" id={`category-tree-${category.id}`}>
              {#each children as torrent (torrent.id)}
                <li class="category-tree__item">
                  <button
                    class="tree-row"
                    class:is-selected={selectedTorrentId === torrent.id}
                    type="button"
                    aria-pressed={selectedTorrentId === torrent.id}
                    title={torrent.name}
                    onclick={() => onSelectTorrent(torrent)}
                  >
                    <span class="tree-row__icon" aria-hidden="true">
                      <svg viewBox="0 0 24 24" fill="none">
                        <path
                          d="M13.5 3.5H7.8A1.8 1.8 0 0 0 6 5.3v13.4a1.8 1.8 0 0 0 1.8 1.8h8.4a1.8 1.8 0 0 0 1.8-1.8V7.8l-4.5-4.3Z"
                          stroke="currentColor"
                          stroke-width="1.5"
                          stroke-linejoin="round"
                        />
                        <path
                          d="M13.5 3.5V8H18"
                          stroke="currentColor"
                          stroke-width="1.5"
                          stroke-linejoin="round"
                        />
                      </svg>
                    </span>
                    <span class="tree-row__name">{torrent.name}</span>
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      {/each}
    </div>
  </nav>
</aside>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
    padding: 18px 14px;
    overflow: hidden;
    border-radius: 24px;
  }

  .sidebar__head {
    padding: 4px 8px 14px;
  }

  .sidebar__head h2 {
    margin: 4px 0 0;
    font-size: 17px;
    font-weight: 650;
    letter-spacing: -0.02em;
  }

  .category-nav {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 4px;
    min-height: 0;
    overflow-y: auto;
    padding-right: 2px;
  }

  .category-group {
    display: flex;
    flex-direction: column;
    gap: 3px;
    margin-top: 14px;
  }

  .category-branch {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .category-row {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 10px 10px;
    color: var(--muted);
    font: inherit;
    font-size: 13px;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
    background: transparent;
    border: 0;
    border-radius: 12px;
    transition:
      background-color 160ms ease,
      box-shadow 160ms ease,
      color 160ms ease;
  }

  .category-row:hover {
    color: var(--text);
    background: var(--surface-flat);
  }

  .category-row:focus-visible {
    outline: 2px solid var(--focus-outline);
    outline-offset: 2px;
  }

  .category-row.is-active {
    color: var(--accent-text);
    background: var(--accent-soft);
    box-shadow: var(--shadow-inset-xs);
  }

  .category-row--nested {
    padding-left: 18px;
  }

  .category-row__chevron {
    display: grid;
    flex: 0 0 auto;
    width: 12px;
    height: 18px;
    place-items: center;
    color: var(--faint);
    transition:
      transform 150ms ease,
      color 150ms ease;
  }

  .category-row__chevron svg {
    width: 12px;
    height: 12px;
  }

  .category-row__chevron.is-expanded {
    color: var(--accent-text);
    transform: rotate(90deg);
  }

  .category-row__chevron.is-hidden {
    visibility: hidden;
  }

  .category-row__icon {
    display: grid;
    flex: 0 0 auto;
    width: 18px;
    height: 18px;
    place-items: center;
  }

  .category-row__icon svg {
    width: 17px;
    height: 17px;
  }

  .category-row__name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .category-row__count {
    flex: 0 0 auto;
    min-width: 24px;
    color: var(--faint);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  .category-row.is-active .category-row__count {
    color: var(--accent-text);
  }

  .category-tree {
    box-sizing: border-box;
    max-height: var(--tree-max-height);
    margin: 2px 0 4px 28px;
    padding: 2px 2px 2px 7px;
    overflow-y: auto;
    overscroll-behavior: contain;
    list-style: none;
    border-left: 1px solid var(--accent-line);
    scrollbar-width: thin;
    scrollbar-color: var(--accent-line) transparent;
  }

  .category-tree::-webkit-scrollbar {
    width: 6px;
  }

  .category-tree::-webkit-scrollbar-track {
    background: transparent;
  }

  .category-tree::-webkit-scrollbar-thumb {
    background: var(--accent-line);
    border-radius: 999px;
  }

  .category-tree__item {
    height: var(--tree-row-height);
  }

  .tree-row {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    height: 100%;
    padding: 0 7px;
    color: var(--muted);
    font: inherit;
    font-size: 11.5px;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
    background: transparent;
    border: 0;
    border-radius: 9px;
    transition:
      background-color 140ms ease,
      color 140ms ease,
      box-shadow 140ms ease;
  }

  .tree-row:hover {
    color: var(--text);
    background: var(--surface-flat);
  }

  .tree-row:focus-visible {
    outline: 2px solid var(--focus-outline);
    outline-offset: -2px;
  }

  .tree-row.is-selected {
    color: var(--accent-text);
    background: var(--accent-soft);
    box-shadow:
      inset 2px 0 0 var(--accent),
      var(--shadow-inset-xs);
  }

  .tree-row__icon {
    display: grid;
    flex: 0 0 auto;
    width: 14px;
    height: 14px;
    place-items: center;
    color: var(--faint);
  }

  .tree-row__icon svg {
    width: 14px;
    height: 14px;
  }

  .tree-row.is-selected .tree-row__icon {
    color: var(--accent-text);
  }

  .tree-row__name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
