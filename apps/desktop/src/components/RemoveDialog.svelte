<script lang="ts">
  import { onMount } from 'svelte';
  import type { TorrentView } from '../lib/api';
  import { t } from '../lib/i18n';

  interface Props {
    torrents: TorrentView[];
    onCancel: () => void;
    onConfirm: (deleteFiles: boolean) => Promise<void>;
  }

  let { torrents, onCancel, onConfirm }: Props = $props();

  let title = $derived(
    torrents.length > 1
      ? $t('remove.titleMultiple')
      : torrents[0]?.source === 'external'
        ? $t('remove.titleExternal')
        : $t('remove.titleTorrent'),
  );
  let nameText = $derived.by(() => {
    if (torrents.length <= 1) return torrents[0]?.name ?? '';
    const preview = torrents
      .slice(0, 3)
      .map((torrent) => torrent.name)
      .join(', ');
    const rest =
      torrents.length > 3
        ? ` ${$t('remove.more', { count: torrents.length - 3 })}`
        : '';
    return $t('remove.selected', { count: torrents.length, preview: `${preview}${rest}` });
  });

  let dialog = $state<HTMLDialogElement>();
  let cancelButton = $state<HTMLButtonElement>();
  let busy = $state(false);

  onMount(() => {
    dialog?.showModal();
    cancelButton?.focus();
  });

  function cancel() {
    if (!busy) {
      dialog?.close();
    }
  }

  async function confirm(deleteFiles: boolean) {
    busy = true;
    await onConfirm(deleteFiles);
  }
</script>

<dialog
  bind:this={dialog}
  class="remove-dialog"
  aria-labelledby="remove-title"
  onclose={onCancel}
  oncancel={(event) => {
    if (busy) event.preventDefault();
  }}
>
  <div class="remove-dialog__icon" aria-hidden="true">
    <svg viewBox="0 0 24 24" fill="none">
      <path
        d="M12 8v5m0 3.5v.1M10.3 4.6 3.2 17a2 2 0 0 0 1.7 3h14.2a2 2 0 0 0 1.7-3L13.7 4.6a2 2 0 0 0-3.4 0Z"
        stroke="currentColor"
        stroke-width="1.6"
        stroke-linecap="round"
        stroke-linejoin="round"
      />
    </svg>
  </div>

  <h2 id="remove-title">{title}</h2>
  <p class="remove-dialog__name">{nameText}</p>
  <p class="remove-dialog__text">
    {$t('remove.description')}
  </p>

  <div class="remove-dialog__actions">
    <button
      class="btn ghost"
      type="button"
      bind:this={cancelButton}
      onclick={cancel}
      disabled={busy}
    >
      {$t('remove.cancel')}
    </button>
    <button class="btn secondary" type="button" onclick={() => confirm(false)} disabled={busy}>
      {$t('remove.removeFromList')}
    </button>
    <button class="btn danger-solid" type="button" onclick={() => confirm(true)} disabled={busy}>
      {$t('remove.deleteFiles')}
    </button>
  </div>
</dialog>

<style>
  .remove-dialog {
    width: min(calc(100vw - 32px), 500px);
    padding: 26px;
    margin: auto;
    color: var(--text);
    background: var(--surface-raised);
    border: 1px solid var(--hairline);
    border-radius: 28px;
    box-shadow:
      var(--shadow-raised),
      0 28px 80px var(--modal-shadow);
  }

  .remove-dialog::backdrop {
    background: var(--backdrop);
    backdrop-filter: blur(6px);
  }

  .remove-dialog__icon {
    display: grid;
    place-items: center;
    width: 46px;
    height: 46px;
    margin-bottom: 16px;
    color: var(--bad);
    background: var(--bad-soft);
    border: 1px solid var(--bad-line);
    border-radius: 15px;
    box-shadow: var(--shadow-raised-xs);
  }

  .remove-dialog__icon svg {
    width: 23px;
    height: 23px;
  }

  .remove-dialog h2 {
    margin: 0 0 6px;
    font-size: 21px;
    font-weight: 650;
    letter-spacing: -0.025em;
  }

  .remove-dialog__name {
    margin: 0 0 10px;
    overflow-wrap: anywhere;
    color: var(--text);
    font-size: 14px;
    font-weight: 650;
    line-height: 1.45;
  }

  .remove-dialog__text {
    margin: 0 0 22px;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.6;
  }

  .remove-dialog__actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
