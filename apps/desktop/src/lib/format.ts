import type { TorrentView } from './api';
import { translate, type Locale, type MessageKey } from './i18n';

export type DownloadStatus =
  | 'downloading'
  | 'waiting'
  | 'paused'
  | 'completed'
  | 'checking'
  | 'seeding'
  | 'error';

const STATUS_KEYS: Record<DownloadStatus, MessageKey> = {
  downloading: 'status.downloading',
  waiting: 'status.waiting',
  paused: 'status.paused',
  completed: 'status.completed',
  checking: 'status.checking',
  seeding: 'status.seeding',
  error: 'status.error',
};

export function statusLabel(status: DownloadStatus, locale: Locale): string {
  return translate(locale, STATUS_KEYS[status]);
}

export function downloadStatus(torrent: TorrentView): DownloadStatus {
  switch (torrent.state) {
    case 'metadata':
      return 'waiting';
    case 'downloading':
      return torrent.downloadSpeed > 0 ? 'downloading' : 'waiting';
    default:
      return torrent.state;
  }
}

// Decimal SI units. Uppercase B means bytes for sizes; lowercase b means bits per second.
const BYTE_UNITS = ['B', 'KB', 'MB', 'GB', 'TB', 'PB'];
const BIT_RATE_UNITS = ['b/s', 'Kb/s', 'Mb/s', 'Gb/s', 'Tb/s', 'Pb/s'];

const numberFormats = new Map<string, Intl.NumberFormat>();

function numberFormat(locale: Locale, fractionDigits: number): Intl.NumberFormat {
  const cacheKey = `${locale}:${fractionDigits}`;
  let format = numberFormats.get(cacheKey);
  if (!format) {
    format = new Intl.NumberFormat(locale === 'ru' ? 'ru-RU' : 'en-US', {
      minimumFractionDigits: 0,
      maximumFractionDigits: fractionDigits,
    });
    numberFormats.set(cacheKey, format);
  }
  return format;
}

export function formatBytes(bytes: number, locale: Locale = 'ru'): string {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return `0${BYTE_UNITS[0]}`;
  }

  let value = bytes;
  let unit = 0;
  while (value >= 1000 && unit < BYTE_UNITS.length - 1) {
    value /= 1000;
    unit += 1;
  }

  const digits = unit === 0 ? 0 : 1;
  return `${numberFormat(locale, digits).format(value)}${BYTE_UNITS[unit]}`;
}

export function formatSpeed(bytesPerSecond: number, locale: Locale = 'ru'): string {
  if (!Number.isFinite(bytesPerSecond) || bytesPerSecond <= 0) {
    return `0${BIT_RATE_UNITS[0]}`;
  }

  let value = bytesPerSecond * 8;
  let unit = 0;
  while (value >= 1000 && unit < BIT_RATE_UNITS.length - 1) {
    value /= 1000;
    unit += 1;
  }

  const digits = unit === 0 ? 0 : 1;
  return `${numberFormat(locale, digits).format(value)}${BIT_RATE_UNITS[unit]}`;
}

export function formatSizePair(
  total: number,
  downloaded: number,
  locale: Locale = 'ru',
): string {
  const totalText =
    Number.isFinite(total) && total > 0 ? formatBytes(total, locale) : '—';
  const downloadedText =
    Number.isFinite(downloaded) && (total > 0 || downloaded > 0)
      ? formatBytes(downloaded, locale)
      : '—';
  return `${downloadedText} / ${totalText}`;
}

const percentFormats = new Map<Locale, Intl.NumberFormat>();

function percentFormat(locale: Locale): Intl.NumberFormat {
  let format = percentFormats.get(locale);
  if (!format) {
    format = new Intl.NumberFormat(locale === 'ru' ? 'ru-RU' : 'en-US', {
      minimumFractionDigits: 2,
      maximumFractionDigits: 2,
    });
    percentFormats.set(locale, format);
  }
  return format;
}

export function formatPercent(progress: number, locale: Locale = 'ru'): string {
  const bounded = Number.isFinite(progress) ? Math.min(1, Math.max(0, progress)) : 0;
  const percent = Math.floor(bounded * 10000 + 1e-7) / 100;
  return `${percentFormat(locale).format(percent)}%`;
}

export function pluralRu(
  count: number,
  [one, few, many]: readonly [string, string, string],
): string {
  const mod100 = Math.abs(count) % 100;
  const mod10 = mod100 % 10;

  if (mod100 >= 11 && mod100 <= 19) {
    return many;
  }
  if (mod10 === 1) {
    return one;
  }
  if (mod10 >= 2 && mod10 <= 4) {
    return few;
  }
  return many;
}

export function downloadCountLabel(count: number, locale: Locale = 'ru'): string {
  if (locale === 'en') {
    return `${count} ${count === 1 ? 'download' : 'downloads'}`;
  }
  return `${count} ${pluralRu(count, ['загрузка', 'загрузки', 'загрузок'])}`;
}
