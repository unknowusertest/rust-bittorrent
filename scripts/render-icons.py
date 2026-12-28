#!/usr/bin/env python3
"""Render the rusttorrentclient app/tray/site icons and header logo.

The source artwork is ``apps/desktop/src-tauri/icons/rust-bt-logo-source.png``:
a dark-green hexagon with an orange gear and a green ``RbT`` + download mark.
The white area outside the hexagon becomes transparent, the artwork is cropped
to its silhouette, and a square transparent canvas becomes the app icon master.

Outputs:
  apps/desktop/src-tauri/icons/{32x32.png,128x128.png,128x128@2x.png,icon.ico,tray-32.rgba}
  apps/desktop/src/assets/rust-bt-logo.png
  site/assets/icon.png and site/assets/icon.ico

Requirements: Python 3, Pillow and NumPy.
Usage:
    python scripts/render-icons.py
"""

from __future__ import annotations

from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image


ROOT = Path(__file__).resolve().parent.parent
ICON_DIR = ROOT / "apps" / "desktop" / "src-tauri" / "icons"
SOURCE = ICON_DIR / "rust-bt-logo-source.png"
UI_LOGO = ROOT / "apps" / "desktop" / "src" / "assets" / "rust-bt-logo.png"
SITE_ASSETS = ROOT / "site" / "assets"
ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)


def remove_white_exterior(source: Image.Image) -> Image.Image:
    """Make only the white region connected to the image edge transparent."""
    rgba = np.array(source.convert("RGBA"))
    rgb = rgba[:, :, :3].astype(np.int16)
    height, width = rgb.shape[:2]
    light = rgb.min(axis=2) >= 238
    outside = np.zeros((height, width), dtype=bool)
    queue: deque[tuple[int, int]] = deque()
    seeds = ((0, 0), (0, width - 1), (height - 1, 0), (height - 1, width - 1))
    for y, x in seeds:
        if light[y, x] and not outside[y, x]:
            outside[y, x] = True
            queue.append((y, x))
    while queue:
        y, x = queue.popleft()
        for ny, nx in ((y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)):
            if 0 <= ny < height and 0 <= nx < width and light[ny, nx] and not outside[ny, nx]:
                outside[ny, nx] = True
                queue.append((ny, nx))

    rgba[outside, 3] = 0
    # The hexagon outline is dark green. Use it as the RGB under transparent
    # pixels so downsampling never creates a white fringe around the mark.
    rgba[outside, :3] = (39, 74, 66)
    image = Image.fromarray(rgba, "RGBA")
    bbox = image.getchannel("A").getbbox()
    if not bbox:
        raise ValueError("logo artwork has no visible pixels")
    return image.crop(bbox)


def square_master(logo: Image.Image) -> Image.Image:
    width, height = logo.size
    side = max(width, height)
    master = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    master.alpha_composite(logo, ((side - width) // 2, (side - height) // 2))
    return master


def write_ico(frames: dict[int, Image.Image], output: Path) -> None:
    frames[256].save(
        output,
        format="ICO",
        sizes=[(size, size) for size in ICO_SIZES],
        append_images=[frames[size] for size in ICO_SIZES if size != 256],
    )


def main() -> int:
    logo = remove_white_exterior(Image.open(SOURCE))
    master = square_master(logo)
    frames = {
        size: master.resize((size, size), Image.Resampling.LANCZOS)
        for size in ICO_SIZES
    }

    ICON_DIR.mkdir(parents=True, exist_ok=True)
    UI_LOGO.parent.mkdir(parents=True, exist_ok=True)
    SITE_ASSETS.mkdir(parents=True, exist_ok=True)

    logo.save(UI_LOGO, optimize=True)
    frames[32].save(ICON_DIR / "32x32.png")
    frames[128].save(ICON_DIR / "128x128.png")
    frames[256].save(ICON_DIR / "128x128@2x.png")
    (ICON_DIR / "tray-32.rgba").write_bytes(frames[32].tobytes())
    write_ico(frames, ICON_DIR / "icon.ico")
    frames[256].save(SITE_ASSETS / "icon.png")
    write_ico(frames, SITE_ASSETS / "icon.ico")

    print(f"Generated app/tray/site icons from {SOURCE}")
    print(f"Generated transparent UI logo at {UI_LOGO} ({logo.width}x{logo.height})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
