<script lang="ts">
  import { onMount } from 'svelte';
  import { open, save } from '@tauri-apps/plugin-dialog';
  import { api, errorMessage, type CreatedTorrent } from '../lib/api';
  import { t, tr } from '../lib/i18n';

  interface Props {
    onCreated: () => Promise<void>;
    onClose: () => void;
  }

  let { onCreated, onClose }: Props = $props();

  let dialog = $state<HTMLDialogElement>();
  let magnetInput = $state<HTMLInputElement>();
  let source = $state('');
  let torrentPath = $state('');
  let trackers = $state('');
  let busy = $state(false);
  let error = $state('');
  let copied = $state(false);
  let result = $state<CreatedTorrent | null>(null);

  let canCreate = $derived(
    !busy && source.trim().length > 0 && torrentPath.trim().length > 0,
  );

  let copyTimer: number | undefined;

  onMount(() => {
    dialog?.showModal();
    return () => {
      if (copyTimer !== undefined) window.clearTimeout(copyTimer);
    };
  });

  function close() {
    if (!busy) dialog?.close();
  }

  function ensureExtension(path: string): string {
    return path.toLowerCase().endsWith('.torrent') ? path : `${path}.torrent`;
  }

  function setSource(path: string) {
    source = path;
    torrentPath = ensureExtension(path);
    result = null;
    error = '';
    copied = false;
  }

  async function pickSource(directory: boolean) {
    if (busy) return;
    error = '';
    try {
      const selected = await open({
        title: directory ? tr('create.pickFolderTitle') : tr('create.pickFileTitle'),
        multiple: false,
        directory,
      });
      if (typeof selected === 'string') setSource(selected);
    } catch (cause) {
      error = errorMessage(cause);
    }
  }

  async function chooseOutput() {
    if (busy || source.trim().length === 0) return;
    error = '';
    try {
      const selected = await save({
        title: tr('create.saveTitle'),
        defaultPath: torrentPath || ensureExtension(source),
        filters: [{ name: 'Torrent', extensions: ['torrent'] }],
      });
      if (typeof selected === 'string') {
        torrentPath = ensureExtension(selected);
        result = null;
      }
    } catch (cause) {
      error = errorMessage(cause);
    }
  }

  async function create() {
    if (!canCreate) return;
    busy = true;
    error = '';
    copied = false;
    try {
      const trackerList = trackers
        .split(/[\n,;]+/)
        .map((tracker) => tracker.trim())
        .filter(Boolean);
      result = await api.createTorrent(source, torrentPath, trackerList);
      await onCreated();
    } catch (cause) {
      error = errorMessage(cause);
    } finally {
      busy = false;
    }
  }

  async function copyMagnet() {
    if (!result) return;
    try {
      await navigator.clipboard.writeText(result.magnet);
    } catch {
      magnetInput?.select();
      document.execCommand('copy');
    }
    copied = true;
    if (copyTimer !== undefined) window.clearTimeout(copyTimer);
    copyTimer = window.setTimeout(() => {
      copied = false;
      copyTimer = undefined;
    }, 2000);
  }
</script>

<dialog
  bind:this={dialog}
  class="create-dialog"
  aria-labelledby="create-torrent-title"
  onclose={onClose}
  oncancel={(event) => {
    if (busy) event.preventDefault();
  }}
>
  <div class="create-dialog__panel neu-raised">
    <div class="create-dialog__head">
      <div>
        <span class="eyebrow">{$t('create.eyebrow')}</span>
        <h2 id="create-torrent-title">{$t(result ? 'create.created' : 'create.title')}</h2>
      </div>
      <button
        class="btn ghost small create-dialog__close"
        type="button"
        aria-label={$t('create.closeAria')}
        onclick={close}
        disabled={busy}
      >
        ×
      </button>
    </div>

    {#if result}
      <p class="create-dialog__text">
        {$t('create.savedText')}
      </p>
      <dl class="create-dialog__meta">
        <div>
          <dt>{$t('create.name')}</dt>
          <dd>{result.name}</dd>
        </div>
        <div>
          <dt>{$t('create.infoHash')}</dt>
          <dd><code>{result.infoHash}</code></dd>
        </div>
        <div>
          <dt>{$t('create.torrentFile')}</dt>
          <dd><code>{result.torrentPath}</code></dd>
        </div>
      </dl>
      <label class="create-dialog__label" for="created-magnet">{$t('create.magnetLabel')}</label>
      <div class="create-dialog__magnet-row">
        <input
          id="created-magnet"
          class="create-dialog__magnet"
          type="text"
          readonly
          bind:this={magnetInput}
          value={result.magnet}
          onclick={(event) => event.currentTarget.select()}
        />
        <button class="btn secondary" type="button" onclick={copyMagnet}>
          {copied ? $t('create.copied') : $t('create.copy')}
        </button>
      </div>
      <p class="create-dialog__hint">
        {$t('create.seedingHint')}
      </p>
      <div class="create-dialog__actions">
        <button class="btn primary" type="button" onclick={close}>{$t('create.done')}</button>
      </div>
    {:else}
      <p class="create-dialog__text">
        {$t('create.chooseHint')}
      </p>

      <div class="create-dialog__section">
        <span class="create-dialog__label">{$t('create.source')}</span>
        <div class="create-dialog__buttons">
          <button
            class="btn secondary"
            type="button"
            onclick={() => pickSource(false)}
            disabled={busy}
          >
            {$t('create.chooseFile')}
          </button>
          <button
            class="btn secondary"
            type="button"
            onclick={() => pickSource(true)}
            disabled={busy}
          >
            {$t('create.chooseFolder')}
          </button>
        </div>
        <div class="create-dialog__path" title={source}>
          {source || $t('create.noSource')}
        </div>
      </div>

      <div class="create-dialog__section">
        <span class="create-dialog__label">{$t('create.torrentFileLabel')}</span>
        <div class="create-dialog__path-row">
          <div class="create-dialog__path" title={torrentPath}>
            {torrentPath || $t('create.pathPlaceholder')}
          </div>
          <button
            class="btn secondary small"
            type="button"
            onclick={chooseOutput}
            disabled={busy || source.trim().length === 0}
          >
            {$t('create.change')}
          </button>
        </div>
      </div>

      <div class="create-dialog__section">
        <label class="create-dialog__label" for="create-trackers">
          {$t('create.trackersLabel')}
        </label>
        <textarea
          id="create-trackers"
          class="create-dialog__trackers"
          bind:value={trackers}
          placeholder={$t('create.trackersPlaceholder')}
          disabled={busy}
        ></textarea>
      </div>

      {#if error}
        <p class="create-dialog__error" role="alert">{error}</p>
      {/if}

      <div class="create-dialog__actions">
        <button class="btn ghost" type="button" onclick={close} disabled={busy}>
          {$t('create.cancel')}
        </button>
        <button class="btn primary" type="button" onclick={create} disabled={!canCreate}>
          {busy ? $t('create.creating') : $t('create.createAndSeed')}
        </button>
      </div>
    {/if}
  </div>
</dialog>

<style>
  .create-dialog {
    width: min(calc(100vw - 32px), 620px);
    max-height: calc(100vh - 32px);
    padding: 0;
    margin: auto;
    color: var(--text);
    background: transparent;
    border: 0;
    overflow: visible;
  }

  .create-dialog::backdrop {
    background: var(--backdrop);
    backdrop-filter: blur(6px);
  }

  .create-dialog__panel {
    max-height: calc(100vh - 32px);
    padding: 24px 26px;
    overflow-y: auto;
    border-radius: 28px;
    box-shadow:
      var(--shadow-raised),
      0 28px 80px var(--modal-shadow);
  }

  .create-dialog__head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 18px;
    margin-bottom: 16px;
  }

  .create-dialog__head h2 {
    margin: 4px 0 0;
    font-size: 21px;
    font-weight: 650;
    letter-spacing: -0.025em;
  }

  .create-dialog__close {
    min-width: 34px;
    min-height: 34px;
    padding: 0;
    font-size: 20px;
    line-height: 1;
  }

  .create-dialog__text {
    margin: 0 0 18px;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.55;
  }

  .create-dialog__section {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 9px;
    margin-bottom: 16px;
  }

  .create-dialog__label {
    color: var(--faint);
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.15em;
    text-transform: uppercase;
  }

  .create-dialog__buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .create-dialog__path-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .create-dialog__path {
    flex: 1;
    min-width: 0;
    padding: 10px 12px;
    overflow-wrap: anywhere;
    color: var(--text);
    font-family: var(--font-mono);
    font-size: 11px;
    line-height: 1.45;
    background: var(--surface-flat);
    border: 0;
    border-radius: 12px;
    box-shadow: var(--shadow-inset-sm);
  }

  .create-dialog__trackers {
    width: 100%;
    min-height: 72px;
    padding: 10px 12px;
    resize: vertical;
    color: var(--text);
    font: inherit;
    font-size: 12px;
    line-height: 1.45;
    background: var(--surface-flat);
    border: 0;
    border-radius: 12px;
    box-shadow: var(--shadow-inset-sm);
    outline: none;
  }

  .create-dialog__trackers:focus,
  .create-dialog__magnet:focus {
    box-shadow:
      var(--shadow-inset-sm),
      0 0 0 3px var(--focus-ring);
  }

  .create-dialog__trackers:disabled {
    opacity: 0.55;
  }

  .create-dialog__error {
    margin: 0 0 16px;
    color: var(--bad);
    font-size: 12.5px;
    line-height: 1.5;
  }

  .create-dialog__meta {
    display: grid;
    gap: 10px;
    margin: 0 0 18px;
  }

  .create-dialog__meta div {
    display: grid;
    gap: 3px;
  }

  .create-dialog__meta dt {
    color: var(--faint);
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }

  .create-dialog__meta dd {
    margin: 0;
    overflow-wrap: anywhere;
    color: var(--text);
    font-size: 12px;
    line-height: 1.45;
  }

  .create-dialog__meta code {
    font-family: var(--font-mono);
    font-size: 11px;
  }

  .create-dialog__magnet-row {
    display: flex;
    align-items: stretch;
    gap: 10px;
    margin: 8px 0 14px;
  }

  .create-dialog__magnet {
    flex: 1;
    min-width: 0;
    height: 44px;
    padding: 0 12px;
    color: var(--text);
    font-family: var(--font-mono);
    font-size: 11px;
    background: var(--surface-flat);
    border: 0;
    border-radius: 12px;
    box-shadow: var(--shadow-inset-sm);
    outline: none;
  }

  .create-dialog__hint {
    margin: 0 0 18px;
    color: var(--faint);
    font-size: 11.5px;
    line-height: 1.5;
  }

  .create-dialog__actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 8px;
  }

  @media (max-width: 620px) {
    .create-dialog__panel {
      padding: 20px;
    }

    .create-dialog__path-row,
    .create-dialog__magnet-row {
      flex-wrap: wrap;
    }
  }
</style>
