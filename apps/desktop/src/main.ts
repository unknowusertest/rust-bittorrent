import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';
import './new-retro.css';
import './flat.css';
import { applyDesign, initialDesign } from './lib/design';
import { applyTheme, initialTheme } from './lib/theme';
import { tr } from './lib/i18n';

applyTheme(initialTheme());
applyDesign(initialDesign());

const target = document.getElementById('app');
if (!target) {
  throw new Error(tr('app.rootMissing'));
}

mount(App, { target });
