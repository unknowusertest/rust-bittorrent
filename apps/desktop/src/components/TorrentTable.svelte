<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { CategoryView, TorrentView } from '../lib/api';
  import { cubicOut } from 'svelte/easing';
  import { fade } from 'svelte/transition';
  import {
    statusLabel,
    downloadStatus,
    formatSizePair,
    formatPercent,
    formatSpeed,
  } from '../lib/format';
  import { categoryName, locale, t, type MessageKey } from '../lib/i18n';

  interface ColumnDefinition {
    labelKey: MessageKey;
    defaultWeight: number;
    minWeight: number;
  }

  const COLUMN_STORAGE_KEY = 'rusttorrentclient.tableColumns';
  const COLUMNS: readonly ColumnDefinition[] = [
    { labelKey: 'table.name', defaultWeight: 180, minWeight: 100 },
    { labelKey: 'table.category', defaultWeight: 94, minWeight: 72 },
    { labelKey: 'table.status', defaultWeight: 94, minWeight: 72 },
    { labelKey: 'table.seeds', defaultWeight: 44, minWeight: 32 },
    { labelKey: 'table.peers', defaultWeight: 44, minWeight: 32 },
    { labelKey: 'table.progress', defaultWeight: 92, minWeight: 72 },
    { labelKey: 'table.path', defaultWeight: 180, minWeight: 110 },
    { labelKey: 'table.size', defaultWeight: 106, minWeight: 80 },
    { labelKey: 'table.speed', defaultWeight: 90, minWeight: 60 },
  ];

  function loadColumnWeights(): number[] {
    try {
      const raw = window.localStorage.getItem(COLUMN_STORAGE_KEY);
      if (raw) {
        const parsed: unknown = JSON.parse(raw);
        if (
          Array.isArray(parsed) &&
          parsed.length === COLUMNS.length &&
          parsed.every(
            (value, index) =>
              typeof value === 'number' &&
              Number.isFinite(value) &&
              value >= COLUMNS[index].minWeight,
          )
        ) {
          return parsed;
        }
      }
    } catch {
      // Fall back to the default proportional column widths.
    }
    return COLUMNS.map((column) => column.defaultWeight);
  }

  interface Props {
    torrents: TorrentView[];
    categories: CategoryView[];
    selectedId: string | null;
    selectedIds: string[];
    multiSelect: boolean;
    movingPathId: string | null;
    onSelect: (id: string) => void;
    onChangeCategory: (id: string, categoryId: string) => void | Promise<void>;
    onOpenFolder: (torrent: TorrentView) => void | Promise<void>;
    onChangePath: (torrent: TorrentView) => void | Promise<void>;
  }

  let {
    torrents,
    categories,
    selectedId,
    selectedIds,
    multiSelect,
    movingPathId,
    onSelect,
    onChangeCategory,
    onOpenFolder,
    onChangePath,
  }: Props = $props();

  let selectedSet = $derived(new Set(selectedIds));
  let columnWeights = $state<number[]>(loadColumnWeights());
  let totalColumnWeight = $derived(
    columnWeights.reduce((total, weight) => total + weight, 0),
  );
  let tableElement = $state<HTMLTableElement>();
  let resizingColumn = $state<number | null>(null);
  let dragStartX = 0;
  let dragStartWeights: number[] = [];
  let dragTableWidth = 0;
  let dragTotalWeight = 0;

  function saveColumnWeights() {
    try {
      window.localStorage.setItem(COLUMN_STORAGE_KEY, JSON.stringify(columnWeights));
    } catch {
      // Column widths still work for the current run if storage is unavailable.
    }
  }

  function startColumnResize(event: PointerEvent, index: number) {
    if (event.button !== 0) return;
    event.preventDefault();
    event.stopPropagation();
    if (!tableElement) return;
    const width = tableElement.getBoundingClientRect().width;
    if (!(width > 0)) return;

    resizingColumn = index;
    dragStartX = event.clientX;
    dragStartWeights = [...columnWeights];
    dragTableWidth = width;
    dragTotalWeight = totalColumnWeight;
    window.addEventListener('pointermove', handleColumnResizeMove);
    window.addEventListener('pointerup', finishColumnResize);
    window.addEventListener('pointercancel', finishColumnResize);
    document.body.style.cursor = 'col-resize';
    document.body.style.userSelect = 'none';
  }

  function handleColumnResizeMove(event: PointerEvent) {
    if (resizingColumn === null) return;
    const left = resizingColumn;
    const right = left + 1;
    const delta = ((event.clientX - dragStartX) / dragTableWidth) * dragTotalWeight;
    const pairTotal = dragStartWeights[left] + dragStartWeights[right];
    const nextLeft = Math.min(
      pairTotal - COLUMNS[right].minWeight,
      Math.max(COLUMNS[left].minWeight, dragStartWeights[left] + delta),
    );
    if (nextLeft === columnWeights[left]) return;
    const next = [...columnWeights];
    next[left] = nextLeft;
    next[right] = pairTotal - nextLeft;
    columnWeights = next;
  }

  function finishColumnResize() {
    window.removeEventListener('pointermove', handleColumnResizeMove);
    window.removeEventListener('pointerup', finishColumnResize);
    window.removeEventListener('pointercancel', finishColumnResize);
    if (resizingColumn !== null) saveColumnWeights();
    resizingColumn = null;
    document.body.style.cursor = '';
    document.body.style.userSelect = '';
  }

  function resetColumnWidths() {
    columnWeights = COLUMNS.map((column) => column.defaultWeight);
    saveColumnWeights();
  }

  function resizeColumnByKeyboard(event: KeyboardEvent, index: number) {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    event.preventDefault();
    event.stopPropagation();
    const direction = event.key === 'ArrowRight' ? 1 : -1;
    const step = direction * (event.shiftKey ? 24 : 8);
    const left = index;
    const right = index + 1;
    const pairTotal = columnWeights[left] + columnWeights[right];
    const nextLeft = Math.min(
      pairTotal - COLUMNS[right].minWeight,
      Math.max(COLUMNS[left].minWeight, columnWeights[left] + step),
    );
    const next = [...columnWeights];
    next[left] = nextLeft;
    next[right] = pairTotal - nextLeft;
    columnWeights = next;
    saveColumnWeights();
  }

  onDestroy(finishColumnResize);

  function handleRowKeydown(event: KeyboardEvent, id: string) {
    if (event.target !== event.currentTarget) return;
    if (event.key !== 'Enter' && event.key !== ' ') return;
    event.preventDefault();
    onSelect(id);
  }

  function handleCategoryChange(torrent: TorrentView, event: Event) {
    const categoryId = (event.currentTarget as HTMLSelectElement).value;
    if (categoryId === torrent.categoryId) return;
    void onChangeCategory(torrent.id, categoryId);
  }

  function hasSpeed(torrent: TorrentView): boolean {
    return (
      torrent.state === 'downloading' ||
      torrent.state === 'seeding' ||
      torrent.downloadSpeed > 0 ||
      torrent.uploadSpeed > 0
    );
  }

  function hasLivePeerInfo(torrent: TorrentView): boolean {
    return torrent.source === 'torrent' && (torrent.state === 'downloading' || torrent.state === 'seeding');
  }
</script>

<div class="table-scroll">
  <table class="torrent-table" aria-label={$t('table.aria')} bind:this={tableElement}>
    <colgroup>
      {#each COLUMNS as column, index (column.labelKey)}
        <col style={`width: ${(columnWeights[index] / totalColumnWeight) * 100}%`} />
      {/each}
    </colgroup>
    <thead>
      <tr>
        {#each COLUMNS as column, index (column.labelKey)}
          <th scope="col" class:cell-status={column.labelKey === 'table.status'}>
            {$t(column.labelKey)}
            {#if index < COLUMNS.length - 1}
              <button
                type="button"
                class="col-resizer"
                class:is-active={resizingColumn === index}
                aria-label={$t('table.resizeColumnAria', {
                  column: $t(column.labelKey),
                })}
                title={$t('table.resizeHint')}
                onpointerdown={(event) => startColumnResize(event, index)}
                onkeydown={(event) => resizeColumnByKeyboard(event, index)}
                ondblclick={(event) => {
                  event.preventDefault();
                  event.stopPropagation();
                  resetColumnWidths();
                }}
              ></button>
            {/if}
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each torrents as torrent (torrent.id)}
        {@const status = downloadStatus(torrent)}
        {@const waiting = status === 'waiting'}
        {@const statusText = statusLabel(status, $locale)}
        {@const isSelected = multiSelect ? selectedSet.has(torrent.id) : torrent.id === selectedId}
        <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_noninteractive_element_interactions -->
  <tr
  data-torrent-id={torrent.id}
  class:is-selected={isSelected}
          tabindex="0"
          aria-selected={isSelected}
          onclick={() => onSelect(torrent.id)}
          onkeydown={(event) => handleRowKeydown(event, torrent.id)}
        >
          <td class="cell-name">
            <div class="name-line">
              <div class="name-row">
                {#if multiSelect}
                  <input
                    class="row-checkbox"
                    type="checkbox"
                    checked={selectedSet.has(torrent.id)}
                    aria-label={$t('table.selectDownload', { name: torrent.name })}
                    onclick={(event) => event.stopPropagation()}
                    onchange={() => onSelect(torrent.id)}
                  />
                {/if}
                <span class="torrent-name" title={torrent.name}>{torrent.name}</span>
                {#if torrent.source === 'external'}
                  <span class="source-chip" title={$t('table.externalChipTitle')}>
                    {$t('table.externalChip')}
                  </span>
                {/if}
              </div>
              {#if torrent.error}
                <span class="row-error" title={torrent.error}>{torrent.error}</span>
              {/if}
            </div>
          </td>
          <td>
            <select
              class="category-select"
              value={torrent.categoryId}
              aria-label={$t('table.categoryAria', { name: torrent.name })}
              title={torrent.state === 'metadata'
                ? $t('table.categoryMetadataTitle')
                : $t('table.categoryChangeTitle')}
              disabled={torrent.state === 'metadata'}
              onclick={(event) => event.stopPropagation()}
              onkeydown={(event) => event.stopPropagation()}
              onchange={(event) => handleCategoryChange(torrent, event)}
            >
              {#each categories as category (category.id)}
                <option value={category.id}>
                  {categoryName(category.id, category.name, $locale)}
                </option>
              {/each}
            </select>
          </td>
          <td class="cell-status">
            <span class="state-text-wrap">
              {#key status}
                <span
                  class="state-text state-text--{status}"
                  title={statusText}
                  transition:fade={{ duration: 180, easing: cubicOut }}
                >
                  {statusText}
                </span>
              {/key}
            </span>
          </td>
          <td
            class="cell-number"
            title={torrent.source === 'external'
              ? $t('table.seedsExternalTitle')
              : $t('table.seedsTitle')}
          >
            {hasLivePeerInfo(torrent) ? torrent.seeds : '—'}
          </td>
          <td
            class="cell-number"
            title={torrent.source === 'external'
              ? $t('table.peersExternalTitle')
              : $t('table.peersTitle')}
          >
            {hasLivePeerInfo(torrent) ? torrent.peers : '—'}
          </td>
          <td>
            <div class="progress-cell">
              {#if torrent.state === 'metadata'}
                <span class="percent cell-muted">—</span>
                <div class="progress-wrap" class:is-waiting={waiting}>
                  <div
                    class="progress"
                    role="progressbar"
                    aria-label={$t('table.metadataProgress')}
                    aria-busy={waiting}
                  >
                    <span class="progress__bar progress__bar--indeterminate"></span>
                  </div>
                  <span class="progress-pulse" aria-hidden="true"></span>
                </div>
              {:else if torrent.total > 0 || torrent.state === 'completed'}
                <span class="percent">
                  {formatPercent(torrent.progress, $locale)}
                </span>
                <div class="progress-wrap" class:is-waiting={waiting}>
                  <div
                    class="progress"
                    role="progressbar"
                    aria-label={$t('table.progressAria')}
                    aria-busy={waiting}
                    aria-valuemin="0"
                    aria-valuemax="100"
                    aria-valuenow={Math.min(100, Math.max(0, Math.round(torrent.progress * 100)))}
                    aria-valuetext={formatPercent(torrent.progress, $locale)}
                  >
                    <span
                      class="progress__bar progress__bar--{torrent.state}"
                      style={`width: ${Math.min(100, Math.max(0, torrent.progress * 100))}%`}
                    ></span>
                  </div>
                  <span class="progress-pulse" aria-hidden="true"></span>
                </div>
              {:else if torrent.source === 'external' && torrent.state === 'downloading'}
                <span class="percent cell-muted">—</span>
                <div class="progress-wrap" class:is-waiting={waiting}>
                  <div
                    class="progress"
                    role="progressbar"
                    aria-label={$t('table.externalUnknownSizeProgress')}
                    aria-busy={waiting}
                  >
                    <span class="progress__bar progress__bar--indeterminate"></span>
                  </div>
                  <span class="progress-pulse" aria-hidden="true"></span>
                </div>
              {:else}
                <span class="cell-muted">—</span>
              {/if}
            </div>
          </td>
          <td class="cell-path">
            {#if torrent.path}
              <div class="path-cell">
                <button
                  class="path-open"
                  type="button"
                  title={$t('table.pathOpenTitle')}
                  aria-label={$t('table.pathOpenAria', { name: torrent.name })}
                  disabled={movingPathId !== null}
                  onclick={(event) => {
                    event.stopPropagation();
                    void onOpenFolder(torrent);
                  }}
                >
                  <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
                    <path
                      d="M3.5 7.5A1.5 1.5 0 0 1 5 6h4.2l1.8 2H19a1.5 1.5 0 0 1 1.5 1.5v8A1.5 1.5 0 0 1 19 19H5a1.5 1.5 0 0 1-1.5-1.5v-10Z"
                      stroke="currentColor"
                      stroke-width="1.5"
                      stroke-linejoin="round"
                    />
                  </svg>
                </button>
                {#if torrent.source === 'torrent'}
                  <button
                    class="path-edit"
                    class:is-busy={movingPathId === torrent.id}
                    type="button"
                    title={`${torrent.path} — ${$t('table.pathEditTitle')}`}
                    aria-label={$t('table.pathEditAria', { name: torrent.name })}
                    aria-busy={movingPathId === torrent.id}
                    disabled={movingPathId !== null}
                    onclick={(event) => {
                      event.stopPropagation();
                      void onChangePath(torrent);
                    }}
                  >
                    <span class="path-edit__text">
                      {movingPathId === torrent.id ? $t('table.pathMoving') : torrent.path}
                    </span>
                  </button>
                {:else}
                  <span class="path-readonly" title={torrent.path}>{torrent.path}</span>
                {/if}
              </div>
            {:else}
              <span class="cell-muted">—</span>
            {/if}
          </td>
          <td class="cell-number">
            {formatSizePair(torrent.total, torrent.downloaded, $locale)}
          </td>
          <td>
            <div class="speed-cell">
              {#if hasSpeed(torrent)}
                <span title={$t('table.downloadSpeed')}>
                  ↓ {formatSpeed(torrent.downloadSpeed, $locale)}
                </span>
                {#if torrent.source === 'torrent'}
                  <span title={$t('table.uploadSpeed')}>
                    ↑ {formatSpeed(torrent.uploadSpeed, $locale)}
                  </span>
                {/if}
              {:else}
                <span class="cell-muted">—</span>
              {/if}
            </div>
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .table-scroll {
    flex: 1;
    min-height: 0;
    overflow: auto;
    border-radius: 16px;
  }

  .torrent-table {
    width: 100%;
    min-width: 900px;
    border-collapse: separate;
    border-spacing: 0;
    table-layout: fixed;
    font-size: 12px;
  }

  .torrent-table th {
    position: sticky;
    top: 0;
    z-index: 1;
    padding: 9px 8px;
    color: var(--faint);
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-align: center;
    text-transform: uppercase;
    white-space: nowrap;
    background: var(--surface-flat);
    border-bottom: 1px solid var(--hairline);
  }

  .torrent-table th:first-child {
    border-top-left-radius: 12px;
  }

  .torrent-table th:last-child {
    border-top-right-radius: 12px;
  }

  .col-resizer {
    position: absolute;
    top: 0;
    right: -4px;
    bottom: 0;
    z-index: 3;
    width: 9px;
    padding: 0;
    background: transparent;
    border: 0;
    cursor: col-resize;
    touch-action: none;
  }

  .col-resizer::before {
    position: absolute;
    top: 7px;
    bottom: 7px;
    left: 4px;
    width: 1px;
    content: '';
    background: var(--accent-line);
    transition:
      background-color 140ms ease,
      box-shadow 140ms ease;
  }

  .col-resizer:hover::before,
  .col-resizer.is-active::before,
  .col-resizer:focus-visible::before {
    background: var(--accent);
    box-shadow: 0 0 0 1px var(--accent-soft);
  }

  .col-resizer:focus-visible {
    outline: 2px solid var(--focus-outline);
    outline-offset: -2px;
    border-radius: 4px;
  }

  .torrent-table td {
    padding: 10px 8px;
    color: var(--muted);
    text-align: center;
    vertical-align: middle;
    border-bottom: 1px solid var(--hairline);
    transition: background-color 140ms ease;
  }

  .torrent-table tbody tr:last-child td {
    border-bottom: 0;
  }

  .torrent-table tbody tr {
    cursor: pointer;
    outline: none;
    transition: background-color 140ms ease;
  }

  .torrent-table tbody tr:hover td {
    background: var(--surface-flat);
  }

  .torrent-table tbody tr.is-selected td {
    background: var(--accent-soft);
  }

  .torrent-table tbody tr.is-selected td:first-child {
    box-shadow: inset 3px 0 0 var(--accent);
  }

  .torrent-table tbody tr:focus-visible td {
    box-shadow: inset 0 1px 0 var(--focus-outline), inset 0 -1px 0 var(--focus-outline);
  }

  .torrent-table tbody tr.is-selected:focus-visible td:first-child {
    box-shadow: inset 3px 0 0 var(--accent), inset 0 1px 0 var(--focus-outline), inset 0 -1px 0 var(--focus-outline);
  }

  .torrent-name {
    display: block;
    flex: 1 1 auto;
    min-width: 0;
    overflow: hidden;
    color: var(--text);
    font-weight: 650;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name-row {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-width: 0;
  }

  .row-checkbox {
    flex: 0 0 auto;
    width: 15px;
    height: 15px;
    margin: 0 2px 0 0;
    accent-color: var(--accent);
    cursor: pointer;
  }

  .row-checkbox:focus-visible {
    outline: 2px solid var(--focus-outline);
    outline-offset: 2px;
  }

  .source-chip {
    flex: 0 0 auto;
    padding: 1px 5px;
    color: var(--info-text);
    font-size: 9px;
    font-weight: 700;
    line-height: 1.5;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    white-space: nowrap;
    background: var(--info-soft);
    border: 1px solid var(--info-line);
    border-radius: 999px;
  }

  .row-error {
    display: block;
    margin-top: 2px;
    overflow: hidden;
    color: var(--bad);
    font-size: 10.5px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .category-select {
    width: 100%;
    height: 28px;
    padding: 0 6px;
    overflow: hidden;
    color: var(--text);
    font: inherit;
    font-size: 11px;
    text-overflow: ellipsis;
    text-align: center;
    text-align-last: center;
    background: var(--surface-raised);
    border: 0;
    border-radius: 9px;
    box-shadow: var(--shadow-raised-xs);
    outline: none;
    cursor: pointer;
  }

  .category-select:focus-visible {
    box-shadow: var(--shadow-raised-xs), 0 0 0 2px var(--focus-ring);
  }

  .category-select:disabled {
    cursor: default;
    opacity: 0.55;
  }

  .torrent-table .cell-status {
    text-align: center;
  }

  .state-text-wrap {
    display: grid;
    place-items: center;
    min-width: 0;
    min-height: 24px;
    text-align: center;
  }

  .state-text {
    grid-area: 1 / 1;
    min-width: 0;
    color: var(--muted);
    font-size: 10.5px;
    font-weight: 600;
    line-height: 1.15;
    overflow-wrap: anywhere;
  }

  .state-text--downloading {
    color: var(--download-text);
  }

  .state-text--waiting {
    color: var(--info-text);
  }

  .state-text--paused {
    color: var(--muted);
  }

  .state-text--completed {
    color: var(--ok);
  }

  .state-text--checking {
    color: var(--warn);
  }

  .state-text--seeding {
    color: var(--ok);
  }

  .state-text--error {
    color: var(--bad);
  }

  .progress-cell {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    min-width: 0;
  }

  .progress-wrap {
    position: relative;
    display: flex;
    width: 100%;
    min-width: 0;
  }

  .progress {
    position: relative;
    flex: 1;
    min-width: 0;
    height: 7px;
    overflow: hidden;
    background: var(--surface-flat);
    border-radius: 999px;
    box-shadow: var(--shadow-inset-xs);
  }

  .progress-pulse {
    position: absolute;
    inset: -4px;
    pointer-events: none;
    opacity: 0;
    border-radius: 999px;
    outline: 2px solid transparent;
    box-shadow: 0 0 0 0 transparent;
    transition: opacity 320ms ease;
    animation: waiting-pulse 1.15s ease-in-out infinite;
  }

  .progress-wrap.is-waiting .progress-pulse {
    opacity: 1;
  }

  .progress__bar {
    display: block;
    height: 100%;
    background: linear-gradient(90deg, var(--accent-bright), var(--accent));
    border-radius: inherit;
    box-shadow: inset 0 1px 1px var(--bevel-light);
    transition: width 450ms linear;
  }

  .progress__bar--downloading {
    background: linear-gradient(90deg, var(--download-bright), var(--download));
  }

  .progress__bar--seeding {
    background: linear-gradient(90deg, var(--ok-bright), var(--ok));
  }

  .progress__bar--paused {
    background: var(--paused-fill);
  }

  .progress__bar--checking {
    background: linear-gradient(90deg, var(--warn-bright), var(--warn));
  }

  .progress__bar--error {
    background: linear-gradient(90deg, var(--bad-bright), var(--bad));
  }

  .progress__bar--indeterminate {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    width: 38%;
    background: linear-gradient(90deg, transparent, var(--info-bright), transparent);
    animation: indeterminate 1.25s ease-in-out infinite;
  }

  @keyframes waiting-pulse {
    0%,
    100% {
      outline-color: transparent;
      box-shadow: 0 0 0 0 transparent;
    }

    50% {
      outline-color: var(--waiting-outline, var(--accent));
      box-shadow: 0 0 0 3px var(--waiting-glow, var(--accent-soft));
    }
  }

  .percent {
    flex: 0 0 auto;
    min-width: 0;
    color: var(--text);
    font-size: 10.5px;
    font-variant-numeric: tabular-nums;
    line-height: 1.1;
    text-align: center;
    white-space: nowrap;
  }

  .cell-number {
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .cell-path {
    overflow: visible;
  }

  .path-cell {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    min-width: 0;
    font-family: var(--font-mono);
    font-size: 10px;
  }

  .path-open {
    display: grid;
    flex: 0 0 auto;
    width: 25px;
    height: 28px;
    padding: 0;
    place-items: center;
    color: var(--accent-text);
    cursor: pointer;
    background: var(--accent-soft);
    border: 1px solid var(--accent-line);
    border-radius: 8px;
    transition:
      color 140ms ease,
      background-color 140ms ease,
      border-color 140ms ease;
  }

  .path-open svg {
    width: 15px;
    height: 15px;
  }

  .path-open:hover {
    color: var(--accent-text);
    background: var(--surface-raised);
    border-color: var(--accent);
  }

  .path-open:focus-visible,
  .path-edit:focus-visible {
    outline: 2px solid var(--focus-outline);
    outline-offset: 2px;
  }

  .path-open:disabled {
    cursor: default;
    opacity: 0.45;
  }

  .path-edit,
  .path-readonly {
    min-width: 0;
    height: 28px;
    flex: 1 1 auto;
    padding: 0 8px;
    overflow: hidden;
    color: var(--text);
    font: inherit;
    font-size: 10px;
    line-height: 26px;
    text-align: center;
    text-overflow: ellipsis;
    white-space: nowrap;
    background: var(--surface-flat);
    border: 1px solid var(--accent-line);
    border-radius: 8px;
  }

  .path-edit {
    cursor: pointer;
    transition:
      border-color 140ms ease,
      box-shadow 140ms ease,
      background-color 140ms ease;
  }

  .path-edit:hover:not(:disabled) {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--focus-ring);
  }

  .path-edit:disabled {
    cursor: default;
    opacity: 0.6;
  }

  .path-edit.is-busy {
    color: var(--accent-text);
  }

  .path-edit__text {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .path-readonly {
    display: block;
    color: var(--muted);
    border-color: transparent;
    background: transparent;
  }

  .path-open:disabled + .path-readonly {
    opacity: 0.6;
  }

  .speed-cell {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .cell-muted {
    color: var(--faint);
  }

  @keyframes indeterminate {
    from {
      transform: translateX(-110%);
    }

    to {
      transform: translateX(300%);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .progress__bar {
      transition: none;
    }

    .progress__bar--indeterminate {
      animation: none;
    }

    .progress-pulse {
      animation: none;
    }

    .progress-wrap.is-waiting .progress-pulse {
      outline: 2px solid var(--waiting-outline, var(--accent));
      box-shadow: 0 0 0 3px var(--waiting-glow, var(--accent-soft));
    }
  }
</style>
