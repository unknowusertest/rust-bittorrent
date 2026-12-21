import { invoke } from '@tauri-apps/api/core';
import { tr } from './i18n';

export type TorrentState =
  | 'metadata'
  | 'checking'
  | 'downloading'
  | 'seeding'
  | 'paused'
  | 'error'
  | 'completed';

export type DownloadSource = 'torrent' | 'external';

export type CloseAction = 'cancel' | 'tray' | 'quit';

export interface TorrentView {
  id: string;
  name: string;
  path: string;
  infoHash: string;
  categoryId: string;
  state: TorrentState;
  progress: number;
  downloaded: number;
  uploaded: number;
  total: number;
  downloadSpeed: number;
  uploadSpeed: number;
  peers: number;
  seeds: number;
  error: string | null;
  source: DownloadSource;
}

export interface CategoryView {
  id: string;
  name: string;
}

export interface Snapshot {
  version: string;
  downloadDir: string;
  torrents: TorrentView[];
  categories: CategoryView[];
  totalDownloadSpeed: number;
  totalUploadSpeed: number;
}

export interface CreatedTorrent {
  name: string;
  infoHash: string;
  magnet: string;
  torrentPath: string;
  sourcePath: string;
}

export const api = {
  getSnapshot: () => invoke<Snapshot>('get_snapshot'),
  addTorrentFile: (path: string, outputFolder: string | null = null) =>
    invoke<void>('add_torrent_file', { path, outputFolder }),
  addMagnet: (uri: string, outputFolder: string | null = null) =>
    invoke<void>('add_magnet', { uri, outputFolder }),
  addExternalDownload: (url: string, outputFolder: string | null = null) =>
    invoke<void>('add_external_download', { url, outputFolder }),
  createTorrent: (source: string, outputPath: string, trackers: string[]) =>
    invoke<CreatedTorrent>('create_torrent', { source, outputPath, trackers }),
  pauseTorrent: (id: string) => invoke<void>('pause_torrent', { id }),
  resumeTorrent: (id: string) => invoke<void>('resume_torrent', { id }),
  removeTorrent: (id: string, deleteFiles: boolean) =>
    invoke<void>('remove_torrent', { id, deleteFiles }),
  setDownloadDir: (path: string) => invoke<void>('set_download_dir', { path }),
  changeTorrentPath: (id: string, newOutputFolder: string) =>
    invoke<void>('change_torrent_path', { id, newOutputFolder }),
  openDownloadFolder: (path: string) =>
    invoke<void>('open_download_folder', { path }),
  setTorrentCategory: (id: string, categoryId: string) =>
    invoke<void>('set_torrent_category', { id, categoryId }),
  setLanguage: (language: 'ru' | 'en') =>
    invoke<void>('set_language', { language }),
  quitApp: () => invoke<void>('quit_app'),
  resolveCloseAction: (action: CloseAction, remember: boolean) =>
    invoke<void>('resolve_close', { action, remember }),
};

export function errorMessage(error: unknown): string {
  if (typeof error === 'string' && error.trim().length > 0) {
    return error;
  }
  if (error instanceof Error && error.message.trim().length > 0) {
    return error.message;
  }
  if (
    typeof error === 'object' &&
    error !== null &&
    'message' in error &&
    typeof error.message === 'string'
  ) {
    return error.message;
  }
  return tr('error.unknown');
}
