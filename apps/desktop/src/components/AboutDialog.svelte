<script lang="ts">
  import { onMount } from 'svelte';
  import retroIcon from '../assets/retro-icon.svg';
  import { t } from '../lib/i18n';

  interface Props {
    version: string;
    onClose: () => void;
  }

  let { version, onClose }: Props = $props();
  let dialog = $state<HTMLDialogElement>();
  let closeButton = $state<HTMLButtonElement>();

  onMount(() => {
    dialog?.showModal();
    closeButton?.focus();
  });
</script>

<dialog
  bind:this={dialog}
  class="about-dialog"
  aria-labelledby="about-title"
  onclose={onClose}
>
  <div class="about-dialog__panel neu-raised">
    <span class="brand-mark" aria-hidden="true">
      <img src={retroIcon} alt="" draggable="false" />
    </span>
    <h2 id="about-title">rusttorrentclient</h2>
    <p class="about-dialog__version">{$t('about.version', { version })}</p>
    <p class="about-dialog__text">{$t('about.description')}</p>
    <div class="about-dialog__actions">
      <button class="btn secondary" type="button" bind:this={closeButton} onclick={() => dialog?.close()}>
        {$t('about.close')}
      </button>
    </div>
  </div>
</dialog>

<style>
  .about-dialog {
    width: min(calc(100vw - 32px), 460px);
    padding: 0;
    margin: auto;
    color: var(--text);
    background: transparent;
    border: 0;
    overflow: visible;
  }

  .about-dialog::backdrop {
    background: var(--backdrop);
    backdrop-filter: blur(6px);
  }

  .about-dialog__panel {
    padding: 26px;
    border-radius: 28px;
    box-shadow:
      var(--shadow-raised),
      0 28px 80px var(--modal-shadow);
  }

  .brand-mark {
    display: block;
    width: 46px;
    height: 46px;
    margin-bottom: 16px;
  }

  .brand-mark img {
    display: block;
    width: 100%;
    height: 100%;
    image-rendering: pixelated;
  }

  .about-dialog h2 {
    margin: 0 0 4px;
    font-size: 21px;
    font-weight: 650;
    letter-spacing: -0.025em;
  }

  .about-dialog__version {
    margin: 0 0 14px;
    color: var(--accent-text);
    font-family: var(--font-mono);
    font-size: 12px;
  }

  .about-dialog__text {
    margin: 0 0 22px;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.6;
  }

  .about-dialog__actions {
    display: flex;
    justify-content: flex-end;
  }
</style>
