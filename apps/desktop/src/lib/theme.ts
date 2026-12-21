export type Theme = 'light' | 'dark';

export const THEME_STORAGE_KEY = 'rusttorrentclient.theme';
const LEGACY_THEME_STORAGE_KEY = 'rust-torrent.theme';

const DARK_MEDIA_QUERY = '(prefers-color-scheme: dark)';

export function readStoredTheme(): Theme | null {
  try {
    let stored = window.localStorage.getItem(THEME_STORAGE_KEY);
    if (stored === null) {
      stored = window.localStorage.getItem(LEGACY_THEME_STORAGE_KEY);
      if (stored === 'light' || stored === 'dark') {
        window.localStorage.setItem(THEME_STORAGE_KEY, stored);
      }
      window.localStorage.removeItem(LEGACY_THEME_STORAGE_KEY);
    }
    return stored === 'light' || stored === 'dark' ? stored : null;
  } catch {
    return null;
  }
}

export function systemTheme(): Theme {
  return window.matchMedia(DARK_MEDIA_QUERY).matches ? 'dark' : 'light';
}

export function initialTheme(): Theme {
  return readStoredTheme() ?? systemTheme();
}

export function applyTheme(theme: Theme): void {
  document.documentElement.dataset.theme = theme;
}

export function storeTheme(theme: Theme): void {
  try {
    window.localStorage.setItem(THEME_STORAGE_KEY, theme);
    window.localStorage.removeItem(LEGACY_THEME_STORAGE_KEY);
  } catch {
    // If storage is unavailable, the theme still works for the current run.
  }
}
