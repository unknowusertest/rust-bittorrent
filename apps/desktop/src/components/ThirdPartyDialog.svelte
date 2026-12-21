<script lang="ts">
  import { onMount } from 'svelte';
  import { t, type MessageKey } from '../lib/i18n';

  interface Props {
    onClose: () => void;
    onAbout: () => void;
  }

  interface ComponentRow {
    nameKey: MessageKey;
    version?: string;
    versionKey?: MessageKey;
    license?: string;
    licenseKey?: MessageKey;
    author: string;
    url: string;
  }

  const COMPONENTS: readonly ComponentRow[] = [
    {
      nameKey: 'help.componentLibrqbit',
      version: '9.1.0',
      license: 'Apache-2.0',
      author: 'Igor Katson',
      url: 'https://github.com/ikatson/rqbit',
    },
    {
      nameKey: 'help.componentTauri',
      version: '2.13.x / 2.8.x / 2.9.0',
      license: 'Apache-2.0 OR MIT',
      author: 'Tauri Programme within The Commons Conservancy',
      url: 'https://tauri.app',
    },
    {
      nameKey: 'help.componentTray',
      version: '0.27.0 / 0.22.2',
      license: 'Apache-2.0 OR MIT',
      author: 'Tauri Programme within The Commons Conservancy',
      url: 'https://tauri.app',
    },
    {
      nameKey: 'help.componentReqwest',
      version: '0.13.5',
      license: 'Apache-2.0 OR MIT',
      author: 'Sean McArthur',
      url: 'https://github.com/seanmonstar/reqwest',
    },
    {
      nameKey: 'help.componentTokio',
      version: '1.54.2',
      license: 'MIT',
      author: 'Tokio Contributors',
      url: 'https://tokio.rs',
    },
    {
      nameKey: 'help.componentTiny5',
      version: '2022–2024',
      license: 'SIL OFL 1.1',
      author: 'The Tiny5 Project Authors',
      url: 'https://github.com/Gissio/font_tiny5',
    },
    {
      nameKey: 'help.componentSvelte',
      version: '5.61.0',
      license: 'MIT',
      author: 'Svelte Contributors',
      url: 'https://svelte.dev',
    },
    {
      nameKey: 'help.componentVite',
      version: '8.4.3',
      license: 'MIT',
      author: 'VoidZero Inc. and Vite contributors',
      url: 'https://vite.dev',
    },
    {
      nameKey: 'help.componentWebview2',
      versionKey: 'help.versionSystem',
      licenseKey: 'help.licenseMicrosoft',
      author: 'Microsoft',
      url: 'https://developer.microsoft.com/microsoft-edge/webview2/',
    },
  ];

  let { onClose, onAbout }: Props = $props();
  let dialog = $state<HTMLDialogElement>();
  let closeButton = $state<HTMLButtonElement>();

  onMount(() => {
    dialog?.showModal();
    closeButton?.focus();
  });

  function handleClose() {
    if (dialog?.returnValue === 'about') {
      onAbout();
    } else {
      onClose();
    }
  }
</script>

<dialog
  bind:this={dialog}
  class="third-party-dialog"
  aria-labelledby="third-party-title"
  aria-describedby="third-party-intro"
  onclose={handleClose}
>
  <div class="third-party-dialog__panel neu-raised">
    <div class="third-party-dialog__head">
      <div>
        <span class="eyebrow">{$t('menu.help')}</span>
        <h2 id="third-party-title">{$t('help.componentsTitle')}</h2>
      </div>
      <button
        class="btn ghost small third-party-dialog__close"
        type="button"
        aria-label={$t('about.close')}
        title={$t('about.close')}
        onclick={() => dialog?.close()}
      >
        ×
      </button>
    </div>

    <p id="third-party-intro" class="third-party-dialog__intro">
      {$t('help.componentsIntro')}
    </p>

    <div class="third-party-table-wrap">
      <table class="third-party-table" aria-label={$t('help.tableAria')}>
        <thead>
          <tr>
            <th scope="col">{$t('help.componentColumn')}</th>
            <th scope="col">{$t('help.versionColumn')}</th>
            <th scope="col">{$t('help.licenseColumn')}</th>
            <th scope="col">{$t('help.sourceColumn')}</th>
          </tr>
        </thead>
        <tbody>
          {#each COMPONENTS as component (component.nameKey)}
            <tr>
              <td class="third-party-table__component">{$t(component.nameKey)}</td>
              <td class="third-party-table__version">
                {component.versionKey ? $t(component.versionKey) : component.version}
              </td>
              <td class="third-party-table__license">
                {component.licenseKey ? $t(component.licenseKey) : component.license}
              </td>
              <td class="third-party-table__source">
                <span>{component.author}, </span>
                <span class="third-party-table__url">{component.url}</span>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>

    <div class="third-party-dialog__actions">
      <button class="btn ghost" type="button" onclick={() => dialog?.close('about')}>
        {$t('menu.about')}
      </button>
      <button
        class="btn secondary"
        type="button"
        bind:this={closeButton}
        onclick={() => dialog?.close()}
      >
        {$t('about.close')}
      </button>
    </div>
  </div>
</dialog>

<style>
  .third-party-dialog {
    width: min(calc(100vw - 32px), 1040px);
    max-height: calc(100vh - 32px);
    padding: 0;
    margin: auto;
    color: var(--text);
    background: transparent;
    border: 0;
    overflow: visible;
  }

  .third-party-dialog::backdrop {
    background: var(--backdrop);
    backdrop-filter: blur(6px);
  }

  .third-party-dialog__panel {
    max-height: calc(100vh - 32px);
    padding: 24px 26px;
    overflow-y: auto;
    border-radius: 28px;
    box-shadow:
      var(--shadow-raised),
      0 28px 80px var(--modal-shadow);
  }

  .third-party-dialog__head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 18px;
    margin-bottom: 10px;
  }

  .third-party-dialog__head h2 {
    margin: 4px 0 0;
    font-size: 21px;
    font-weight: 650;
    letter-spacing: -0.025em;
  }

  .third-party-dialog__close {
    min-width: 34px;
    min-height: 34px;
    padding: 0;
    font-size: 20px;
    line-height: 1;
  }

  .third-party-dialog__intro {
    margin: 0 0 16px;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.6;
  }

  .third-party-table-wrap {
    overflow-x: auto;
    border: 1px solid var(--hairline);
    border-radius: 16px;
    background: var(--surface-flat);
  }

  .third-party-table {
    width: 100%;
    min-width: 660px;
    border-collapse: collapse;
    font-size: 12px;
    line-height: 1.5;
  }

  .third-party-table th {
    padding: 10px 12px;
    color: var(--faint);
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.09em;
    text-align: left;
    text-transform: uppercase;
    white-space: nowrap;
    background: var(--surface-raised);
    border-bottom: 1px solid var(--hairline);
  }

  .third-party-table th:nth-child(1) {
    width: 26%;
  }

  .third-party-table th:nth-child(2) {
    width: 21%;
  }

  .third-party-table th:nth-child(3) {
    width: 15%;
  }

  .third-party-table th:nth-child(4) {
    width: 38%;
  }

  .third-party-table td {
    padding: 10px 12px;
    color: var(--muted);
    vertical-align: top;
    border-bottom: 1px solid var(--hairline);
  }

  .third-party-table tbody tr:last-child td {
    border-bottom: 0;
  }

  .third-party-table tbody tr:nth-child(even) td {
    background: color-mix(in srgb, var(--surface-raised) 42%, transparent);
  }

  .third-party-table__component {
    color: var(--text);
    font-weight: 600;
  }

  .third-party-table__version,
  .third-party-table__license {
    font-family: var(--font-mono);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }

  .third-party-table__license {
    white-space: nowrap;
  }

  .third-party-table__source {
    overflow-wrap: anywhere;
  }

  .third-party-table__url {
    color: var(--accent-text);
    font-family: var(--font-mono);
    font-size: 11px;
  }

  .third-party-dialog__actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 10px;
    margin-top: 20px;
  }

  @media (max-width: 720px) {
    .third-party-dialog__panel {
      padding: 20px;
    }

    .third-party-table {
      min-width: 620px;
    }
  }
</style>
