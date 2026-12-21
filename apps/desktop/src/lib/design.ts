export type Design = 'new-retro' | 'flat';

export const DESIGN_STORAGE_KEY = 'rusttorrentclient.design';
const LEGACY_DESIGN_STORAGE_KEY = 'rust-torrent.design';

export function readStoredDesign(): Design | null {
  try {
    let stored = window.localStorage.getItem(DESIGN_STORAGE_KEY);
    if (stored === null) {
      stored = window.localStorage.getItem(LEGACY_DESIGN_STORAGE_KEY);
      if (stored === 'new-retro' || stored === 'flat') {
        window.localStorage.setItem(DESIGN_STORAGE_KEY, stored);
      }
      window.localStorage.removeItem(LEGACY_DESIGN_STORAGE_KEY);
    }
    return stored === 'new-retro' || stored === 'flat' ? stored : null;
  } catch {
    return null;
  }
}

export function initialDesign(): Design {
  return readStoredDesign() ?? 'flat';
}

export function applyDesign(design: Design): void {
  document.documentElement.dataset.design = design;
}

export function storeDesign(design: Design): void {
  try {
    window.localStorage.setItem(DESIGN_STORAGE_KEY, design);
    window.localStorage.removeItem(LEGACY_DESIGN_STORAGE_KEY);
  } catch {
    // If storage is unavailable, the design still works for the current run.
  }
}
