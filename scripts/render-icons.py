#!/usr/bin/env python3
"""Render the rusttorrentclient retro app/tray icons and the matching SVG mark.

The icon is a 16x16 pixel-art badge: flat dark brand green, dark pixel border,
white "RT" and a down arrow. The same pixel grid is written as a crisp SVG
for the header and the About dialog, so application, taskbar, tray and menu
icons all stay identical.

Requirements: Python 3 and Pillow.
Usage:
    python scripts/render-icons.py [output-dir]

By default the generated icons are written to
apps/desktop/src-tauri/icons and the SVG to
apps/desktop/src/assets/retro-icon.svg.
"""

from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image

GRID = 16
BRAND_GREEN = (38, 57, 47, 255)
INK = (27, 42, 31, 255)
WHITE = (255, 255, 255, 255)

# Pixel glyphs. "#" is the white foreground; "." leaves the green background.
LETTER_R = (
    "###.",
    "#..#",
    "#..#",
    "###.",
    "#.#.",
    "#..#",
)
LETTER_T = (
    "####",
    ".##.",
    ".##.",
    ".##.",
)
DOWN_ARROW = (
    "..#..",
    "..#..",
    "..#..",
    "..#..",
    "..#..",
    "..#..",
    "..#..",
    "#.#.#",
    ".###.",
    "..#..",
)


def _pixels() -> list[list[tuple[int, int, int, int]]]:
    pixels = [[BRAND_GREEN] * GRID for _ in range(GRID)]
    for index in range(GRID):
        pixels[0][index] = INK
        pixels[GRID - 1][index] = INK
        pixels[index][0] = INK
        pixels[index][GRID - 1] = INK

    def stamp(left: int, top: int, pattern: tuple[str, ...]) -> None:
        for row_offset, row in enumerate(pattern):
            for column_offset, cell in enumerate(row):
                if cell == "#":
                    pixels[top + row_offset][left + column_offset] = WHITE

    stamp(2, 2, LETTER_R)
    stamp(2, 9, LETTER_T)
    stamp(9, 2, DOWN_ARROW)
    return pixels


def _image(pixels: list[list[tuple[int, int, int, int]]]) -> Image.Image:
    image = Image.new("RGBA", (GRID, GRID))
    for y, row in enumerate(pixels):
        for x, color in enumerate(row):
            image.putpixel((x, y), color)
    return image


def _resize(master: Image.Image, size: int) -> Image.Image:
    return master.resize((size, size), Image.Resampling.NEAREST)


def _svg(pixels: list[list[tuple[int, int, int, int]]]) -> str:
    colors: dict[tuple[int, int, int, int], str] = {}

    def fill(color: tuple[int, int, int, int]) -> str:
        if color not in colors:
            colors[color] = f"#{color[0]:02x}{color[1]:02x}{color[2]:02x}"
        return colors[color]

    rects: list[str] = []
    for y, row in enumerate(pixels):
        x = 0
        while x < GRID:
            color = row[x]
            end = x + 1
            while end < GRID and row[end] == color:
                end += 1
            rects.append(
                f'    <rect x="{x}" y="{y}" width="{end - x}" height="1" fill="{fill(color)}"/>'
            )
            x = end

    lines = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" '
        'viewBox="0 0 16 16" shape-rendering="crispEdges">',
        *rects,
        "</svg>",
        "",
    ]
    return "\n".join(lines)


def render_icons(output_dir: Path, svg_output: Path) -> None:
    output_dir.mkdir(parents=True, exist_ok=True)
    pixels = _pixels()
    master = _image(pixels)
    assets = {
        "32x32.png": _resize(master, 32),
        "128x128.png": _resize(master, 128),
        "128x128@2x.png": _resize(master, 256),
    }
    for name, image in assets.items():
        image.save(output_dir / name)

    tray = assets["32x32.png"].convert("RGBA")
    (output_dir / "tray-32.rgba").write_bytes(tray.tobytes())

    ico_sizes = (16, 32, 48, 64, 128, 256)
    ico_frames = [_resize(master, size) for size in ico_sizes if size != 256]
    ico_master = _resize(master, 256)
    ico_master.save(
        output_dir / "icon.ico",
        format="ICO",
        sizes=[(size, size) for size in ico_sizes],
        append_images=ico_frames,
    )

    svg_output.parent.mkdir(parents=True, exist_ok=True)
    svg_output.write_text(_svg(pixels), encoding="utf-8")


def main() -> int:
    project_root = Path(__file__).resolve().parent.parent
    default_output = project_root / "apps" / "desktop" / "src-tauri" / "icons"
    svg_output = project_root / "apps" / "desktop" / "src" / "assets" / "retro-icon.svg"
    output = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else default_output
    render_icons(output, svg_output)
    print(f"Generated icons in {output}")
    print(f"Generated brand SVG at {svg_output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
