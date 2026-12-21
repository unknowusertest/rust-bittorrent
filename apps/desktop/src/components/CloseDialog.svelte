<script lang="ts">
  import { onMount } from 'svelte';
  import { t } from '../lib/i18n';

  interface Props {
    onResolve: (action: 'tray' | 'quit', remember: boolean) => Promise<void>;
    onClose: () => void;
    onCancel: () => void;
  }

  let { onResolve, onClose, onCancel }: Props = $props();

  let dialog = $state<HTMLDialogElement>();
  let trayButton = $state<HTMLButtonElement>();
  let remember = $state(false);
  let busy = $state<'tray' | 'quit' | null>(null);
  let settled = false;

  onMount(() => {
    dialog?.showModal();
    trayButton?.focus();
  });

  async function choose(action: 'tray' | 'quit') {
    if (busy !== null) return;
    busy = action;
    try {
      await onResolve(action, remember);
      settled = true;
      dialog?.close();
      onClose();
    } catch {
      // The parent already showed the error; keep the dialog open so the user can retry.
    } finally {
      busy = null;
    }
  }

  function cancel() {
    if (busy !== null) return;
    settled = true;
    dialog?.close();
    onCancel();
  }

  function handleClose() {
    if (!settled) {
      onCancel();
    }
  }
</script>

<dialog
  bind:this={dialog}
  class="close-dialog"
  aria-labelledby="close-title"
  onclose={handleClose}
  oncancel={(event) => {
    if (busy !== null) event.preventDefault();
  }}
>
  <div class="close-dialog__panel neu-raised">
    <div class="close-dialog__head">
      <div>
        <span class="eyebrow">{$t('close.eyebrow')}</span>
        <h2 id="close-title">{$t('close.title', { app: 'rusttorrentclient' })}</h2>
      </div>
      <button
        class="btn ghost small close-dialog__close"
        type="button"
        aria-label={$t('close.cancelAria')}
        title={$t('close.cancelAria')}
        onclick={cancel}
        disabled={busy !== null}
      >
        ×
      </button>
    </div>

    <p class="close-dialog__text">
      {$t('close.description')}
    </p>

    <label class="close-dialog__remember">
      <input type="checkbox" bind:checked={remember} disabled={busy !== null} />
      <span>
        <strong>{$t('close.remember')}</strong>
        <small>{$t('close.rememberHint')}</small>
      </span>
    </label>

    <div class="close-dialog__actions">
      <button
        class="btn primary close-dialog__tray"
        type="button"
        bind:this={trayButton}
        onclick={() => void choose('tray')}
        disabled={busy !== null}
      >
        <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path
            d="M12 4v10m0 0 4-4m-4 4-4-4M5 19h14"
            stroke="currentColor"
            stroke-width="1.6"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>
        {busy === 'tray' ? $t('close.minimizing') : $t('close.minimizeToTray')}
      </button>
      <button
        class="btn danger-solid"
        type="button"
        onclick={() => void choose('quit')}
        disabled={busy !== null}
      >
        {busy === 'quit' ? $t('close.closing') : $t('close.closeCompletely')}
      </button>
    </div>

    <p class="close-dialog__hint">
      {$t('close.trayHint')}
    </p>
  </div>
</dialog>

<style>
  .close-dialog {
    width: min(calc(100vw - 32px), 560px);
    padding: 0;
    margin: auto;
    color: var(--text);
    background: transparent;
    border: 0;
    overflow: visible;
  }

  .close-dialog::backdrop {
    background: var(--backdrop);
    backdrop-filter: blur(6px);
  }

  .close-dialog__panel {
    padding: 24px 26px;
    border-radius: 28px;
    box-shadow:
      var(--shadow-raised),
      0 28px 80px var(--modal-shadow);
  }

  .close-dialog__head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 18px;
    margin-bottom: 14px;
  }

  .close-dialog__head h2 {
    margin: 4px 0 0;
    font-size: 21px;
    font-weight: 650;
    letter-spacing: -0.025em;
  }

  .close-dialog__close {
    min-width: 34px;
    min-height: 34px;
    padding: 0;
    font-size: 20px;
    line-height: 1;
  }

  .close-dialog__text {
    margin: 0 0 18px;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.6;
  }

  .close-dialog__remember {
    display: flex;
    align-items: flex-start;
    gap: 11px;
    padding: 12px 14px;
    cursor: pointer;
    background: var(--surface-flat);
    border-radius: 14px;
    box-shadow: var(--shadow-inset-sm);
  }

  .close-dialog__remember input {
    display: grid;
    flex: 0 0 auto;
    width: 18px;
    height: 18px;
    margin: 2px 0 0;
    appearance: none;
    cursor: pointer;
    background: var(--surface-raised);
    border: 0;
    border-radius: 6px;
    box-shadow: var(--shadow-raised-xs);
    outline: none;
  }

  .close-dialog__remember input:checked {
    background: linear-gradient(145deg, var(--accent-bright), var(--accent) 55%, var(--accent-deep));
    box-shadow: var(--shadow-raised-xs);
  }

  .close-dialog__remember input:checked::after {
    width: 9px;
    height: 5px;
    margin: 4px 0 0 4px;
    content: "";
    border-bottom: 2px solid var(--accent-contrast);
    border-left: 2px solid var(--accent-contrast);
    transform: rotate(-45deg);
  }

  .close-dialog__remember input:focus-visible {
    outline: 2px solid var(--focus-outline);
    outline-offset: 2px;
  }

  .close-dialog__remember input:disabled {
    opacity: 0.55;
    cursor: default;
  }

  .close-dialog__remember span {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .close-dialog__remember strong {
    color: var(--text);
    font-size: 13px;
    font-weight: 650;
  }

  .close-dialog__remember small {
    color: var(--faint);
    font-size: 11.5px;
    line-height: 1.45;
  }

  .close-dialog__actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 9px;
    margin-top: 20px;
  }

  .close-dialog__actions .btn {
    min-height: 42px;
  }

  .close-dialog__tray svg {
    width: 16px;
    height: 16px;
  }

  .close-dialog__hint {
    margin: 14px 0 0;
    color: var(--faint);
    font-size: 11.5px;
    line-height: 1.5;
  }

  @media (max-width: 520px) {
    .close-dialog__panel {
      padding: 20px;
      border-radius: 24px;
    }

    .close-dialog__actions {
      flex-direction: column;
    }

    .close-dialog__actions .btn {
      width: 100%;
    }
  }
</style>
