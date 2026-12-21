export const CATEGORY_DRAG_MIME = 'application/x-rusttorrent-torrent-id';

export function hasCategoryDrag(dataTransfer: DataTransfer | null): boolean {
  if (!dataTransfer) return false;
  return Array.from(dataTransfer.types).includes(CATEGORY_DRAG_MIME);
}
