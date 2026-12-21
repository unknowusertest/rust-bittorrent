<script lang="ts">
  import { onMount } from 'svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import { api, errorMessage } from '../lib/api';
  import { t, tr } from '../lib/i18n';

  interface Props {
    initialFocus?: 'file' | 'magnet' | 'url';
    onChanged: () => Promise<void>;
    onError: (message: string) => void;
    onClose: () => void;
  }

  let { initialFocus = 'file', onChanged, onError, onClose }: Props = $props();

  let dialog = $state<HTMLDialogElement>();
  let fileButton = $state<HTMLButtonElement>();
  let magnetInput = $state<HTMLInputElement>();
  let urlInput = $state<HTMLInputElement>();
  let magnet = $state('');
  let url = $state('');
  let customFolder = $state('');
  let busy = $state<'file' | 'magnet' | 'url' | null>(null);

  onMount(() => {
    dialog?.showModal();
    if (initialFocus === 'magnet') {
      magnetInput?.focus();
    } else if (initialFocus === 'url') {
      urlInput?.focus();
    } else {
      fileButton?.focus();
    }
  });

  function cancel() {
    if (busy === null) {
      dialog?.close();
    }
  }

  async function chooseCustomFolder() {
    if (busy !== null) return;
    try {
      const selected = await open({
        title: tr('add.chooseFolderTitle'),
        directory: true,
        multiple: false,
      });
      if (typeof selected === 'string') {
        customFolder = selected;
      }
    } catch (error) {
      onError(errorMessage(error));
    }
  }

  async function chooseTorrent() {
    if (busy !== null) return;
    busy = 'file';

    try {
      const selected = await open({
        title: tr('add.chooseTorrentTitle'),
        multiple: false,
        directory: false,
        filters: [{ name: 'Torrent', extensions: ['torrent'] }],
      });

      if (typeof selected !== 'string') return;

      await api.addTorrentFile(selected, customFolder.trim() || null);
      await onChanged();
      dialog?.close();
    } catch (error) {
      onError(errorMessage(error));
    } finally {
      busy = null;
    }
  }

  async function addMagnet() {
    if (busy !== null) return;

    const uri = magnet.trim();
    if (uri.length === 0) return;

    busy = 'magnet';

    try {
      await api.addMagnet(uri, customFolder.trim() || null);
      magnet = '';
      await onChanged();
      dialog?.close();
    } catch (error) {
      onError(errorMessage(error));
    } finally {
      busy = null;
    }
  }

  async function addUrl() {
    if (busy !== null) return;

    const address = url.trim();
    if (address.length === 0) return;

    busy = 'url';

    try {
      await api.addExternalDownload(address, customFolder.trim() || null);
      url = '';
      await onChanged();
      dialog?.close();
    } catch (error) {
      onError(errorMessage(error));
    } finally {
      busy = null;
    }
  }
</script>

<dialog
  bind:this={dialog}
  class="add-dialog"
  aria-labelledby="add-title"
  onclose={onClose}
  oncancel={(event) => {
    if (busy !== null) event.preventDefault();
  }}
>
  <div class="add-dialog__panel neu-raised">
    <div class="add-dialog__head">
      <div>
        <span class="eyebrow">{$t('add.eyebrow')}</span>
        <h2 id="add-title">{$t('add.title')}</h2>
      </div>
      <button
        class="btn ghost small add-dialog__close"
        type="button"
        aria-label={$t('add.closeDialogAria')}
        title={$t('add.closeTitle')}
        onclick={cancel}
        disabled={busy !== null}
      >
        ×
      </button>
    </div>

    <div class="add-dialog__section link-form">
      <label class="add-dialog__label" for="custom-folder-input">
        {$t('add.customFolderLabel')}
      </label>
      <div class="link-form__row">
        <input
          id="custom-folder-input"
          type="text"
          bind:value={customFolder}
          placeholder={$t('add.customFolderDefault')}
          title={customFolder}
          autocomplete="off"
          spellcheck="false"
          disabled={busy !== null}
        />
        <button
          class="btn secondary"
          type="button"
          onclick={() => void chooseCustomFolder()}
          disabled={busy !== null}
        >
          {$t(customFolder.trim().length > 0 ? 'add.changeFolder' : 'add.chooseFolder')}
        </button>
        {#if customFolder.trim().length > 0}
          <button
            class="btn ghost"
            type="button"
            onclick={() => (customFolder = '')}
            disabled={busy !== null}
          >
            {$t('add.clearFolder')}
          </button>
        {/if}
      </div>
      <p class="hint">{$t('add.folderHint')}</p>
    </div>

    <div class="add-dialog__divider" aria-hidden="true"></div>

    <div class="add-dialog__section">
      <span class="add-dialog__label">{$t('add.torrentLabel')}</span>
      <button
        class="btn secondary file-button"
        type="button"
        bind:this={fileButton}
        onclick={chooseTorrent}
        disabled={busy !== null}
      >
        <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path
            d="M12 16V5m0 0 4 4m-4-4-4 4M5 20h14"
            stroke="currentColor"
            stroke-width="1.7"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>
        <span>{busy === 'file' ? $t('add.opening') : $t('add.openTorrent')}</span>
      </button>
      <p class="hint">{$t('add.torrentHint')}</p>
    </div>

    <div class="add-dialog__divider" aria-hidden="true"></div>

    <form
      class="add-dialog__section link-form"
      onsubmit={(event) => {
        event.preventDefault();
        void addMagnet();
      }}
    >
      <label class="add-dialog__label" for="magnet-input">{$t('add.magnetLabel')}</label>
      <div class="link-form__row">
        <input
          id="magnet-input"
          type="text"
          bind:this={magnetInput}
          bind:value={magnet}
          placeholder="magnet:?xt=urn:btih:…"
          autocomplete="off"
          spellcheck="false"
          disabled={busy !== null}
        />
        <button
          class="btn primary"
          type="submit"
          disabled={busy !== null || magnet.trim().length === 0}
        >
          {busy === 'magnet' ? $t('add.adding') : $t('add.add')}
        </button>
      </div>
      <p class="hint">{$t('add.magnetHint')}</p>
    </form>

    <div class="add-dialog__divider" aria-hidden="true"></div>

    <form
      class="add-dialog__section link-form"
      onsubmit={(event) => {
        event.preventDefault();
        void addUrl();
      }}
    >
      <label class="add-dialog__label" for="url-input">{$t('add.urlLabel')}</label>
      <div class="link-form__row">
        <input
          id="url-input"
          type="text"
          bind:this={urlInput}
          bind:value={url}
          placeholder="https://example.com/file.bin?download=true"
          autocomplete="off"
          spellcheck="false"
          inputmode="url"
          disabled={busy !== null}
        />
        <button
          class="btn primary"
          type="submit"
          disabled={busy !== null || url.trim().length === 0}
        >
          {busy === 'url' ? $t('add.adding') : $t('add.add')}
        </button>
      </div>
      <p class="hint">
        {$t('add.urlHint')}
      </p>
    </form>
  </div>
</dialog>

<style>
  .add-dialog {
    width: min(calc(100vw - 32px), 620px);
    max-height: calc(100vh - 32px);
    padding: 0;
    margin: auto;
    color: var(--text);
    background: transparent;
    border: 0;
    overflow: visible;
  }

  .add-dialog::backdrop {
    background: var(--backdrop);
    backdrop-filter: blur(6px);
  }

  .add-dialog__panel {
    padding: 24px 26px;
    max-height: calc(100vh - 32px);
    overflow-y: auto;
    border-radius: 28px;
    box-shadow:
      var(--shadow-raised),
      0 28px 80px var(--modal-shadow);
  }

  .add-dialog__head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 18px;
    margin-bottom: 20px;
  }

  .add-dialog__head h2 {
    margin: 4px 0 0;
    font-size: 21px;
    font-weight: 650;
    letter-spacing: -0.025em;
  }

  .add-dialog__close {
    min-width: 34px;
    min-height: 34px;
    padding: 0;
    font-size: 20px;
    line-height: 1;
  }

  .add-dialog__section {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 10px;
  }

  .add-dialog__label {
    color: var(--faint);
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.15em;
    text-transform: uppercase;
  }

  .file-button {
    height: 44px;
  }

  .file-button svg {
    width: 16px;
    height: 16px;
    color: var(--accent-text);
  }

  .add-dialog__divider {
    height: 1px;
    margin: 22px 0;
    background: var(--hairline);
  }

  .link-form {
    width: 100%;
  }

  .link-form__row {
    display: flex;
    gap: 10px;
    width: 100%;
  }

  .link-form input {
    flex: 1;
    width: 100%;
    min-width: 0;
    height: 44px;
    padding: 0 15px;
    color: var(--text);
    font: inherit;
    font-size: 13px;
    background: var(--surface-flat);
    border: 0;
    border-radius: 14px;
    box-shadow: var(--shadow-inset-sm);
    outline: none;
    transition: box-shadow 160ms ease;
  }

  .link-form input::placeholder {
    color: var(--placeholder);
  }

  .link-form input:focus {
    box-shadow:
      var(--shadow-inset-sm),
      0 0 0 3px var(--focus-ring);
  }

  .link-form input:disabled {
    opacity: 0.55;
  }

  .link-form .btn {
    height: 44px;
    flex: 0 0 auto;
  }

  .hint {
    margin: 0;
    color: var(--faint);
    font-size: 11.5px;
    line-height: 1.5;
  }

  @media (max-width: 520px) {
    .add-dialog__panel {
      padding: 20px;
      border-radius: 24px;
    }

    .link-form__row {
      flex-direction: column;
    }

    .link-form .btn {
      width: 100%;
    }
  }
</style>
