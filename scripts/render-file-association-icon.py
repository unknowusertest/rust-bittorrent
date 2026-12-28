#!/usr/bin/env python3
"""Build the Windows .torrent file icon from the supplied association artwork.

The source is a portrait illustration with an opaque white margin. The script
removes only the white background connected to the image border, centers the
remaining document on a transparent square canvas, and writes a multi-size ICO.

Requirements: Python 3, Pillow and NumPy.
Usage:
    python scripts/render-file-association-icon.py
"""

from __future__ import annotations

from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image


ROOT = Path(__file__).resolve().parent.parent
ICON_DIR = ROOT / "apps" / "desktop" / "src-tauri" / "icons"
SOURCE = ICON_DIR / "file-association.png"
OUTPUT = ICON_DIR / "file-association.ico"
SIZES = (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)


def remove_white_margin(source: Image.Image) -> Image.Image:
    rgba = np.array(source.convert("RGBA"))
    rgb = rgba[:, :, :3].astype(np.int16)
    height, width = rgb.shape[:2]
    # A soft white fringe is part of the rounded border's anti-aliasing. Only
    # the nearly white component connected to the outer edge becomes alpha 0.
    light = rgb.min(axis=2) >= 238
    outside = np.zeros((height, width), dtype=bool)
    queue: deque[tuple[int, int]] = deque()
    for y, x in ((0, 0), (0, width - 1), (height - 1, 0), (height - 1, width - 1)):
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
    # Give transparent pixels the border's green so high-quality resampling
    # does not pull opaque white into the rounded silhouette.
    rgba[outside, :3] = (199, 231, 190)
    result = Image.fromarray(rgba, "RGBA")

    # Windows uses square icon frames for file-type icons. Keep the full
    # portrait artwork at its original scale and center it on transparency.
    side = max(width, height)
    master = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    master.alpha_composite(result, ((side - width) // 2, 0))
    return master


def main() -> int:
    master = remove_white_margin(Image.open(SOURCE))
    frames = {
        size: master.resize((size, size), Image.Resampling.LANCZOS)
        for size in SIZES
    }
    # ICO stores the largest frame as the lead image; append the rest.
    frames[256].save(
        OUTPUT,
        format="ICO",
        sizes=[(size, size) for size in SIZES],
        append_images=[frames[size] for size in SIZES if size != 256],
    )
    print(f"Generated {OUTPUT} ({OUTPUT.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
