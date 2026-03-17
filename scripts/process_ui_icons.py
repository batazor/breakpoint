#!/usr/bin/env python3
"""
Build compact transparent UI icons from the large source illustrations.
"""

from pathlib import Path

from PIL import Image

from remove_white_bg import get_content_bbox, remove_white_background


SCRIPT_DIR = Path(__file__).resolve().parent
PROJECT_ROOT = SCRIPT_DIR.parent
ICONS_DIR = PROJECT_ROOT / "assets" / "ui" / "icons"
OUTPUT_SIZE = (64, 64)
ICON_DRAW_SIZE = (52, 52)


MAX_SOURCE_SIZE = 512


def process_icon(name: str) -> None:
    source_path = ICONS_DIR / f"{name}.png"
    render_path = ICONS_DIR / f"{name}_render.png"

    image = Image.open(source_path).convert("RGBA")
    w, h = image.size
    if w > MAX_SOURCE_SIZE or h > MAX_SOURCE_SIZE:
        scale = min(MAX_SOURCE_SIZE / w, MAX_SOURCE_SIZE / h)
        new_w = max(1, int(w * scale))
        new_h = max(1, int(h * scale))
        image = image.resize((new_w, new_h), Image.Resampling.LANCZOS)
    image = remove_white_background(image)
    bbox = get_content_bbox(image, alpha_threshold=1)
    if bbox is None:
        out = Image.new("RGBA", OUTPUT_SIZE, (0, 0, 0, 0))
        out.save(render_path, "PNG")
        return

    cropped = image.crop(bbox)
    scale = min(ICON_DRAW_SIZE[0] / cropped.width, ICON_DRAW_SIZE[1] / cropped.height)
    draw_w = max(1, int(round(cropped.width * scale)))
    draw_h = max(1, int(round(cropped.height * scale)))
    resized = cropped.resize((draw_w, draw_h), Image.Resampling.LANCZOS)

    out = Image.new("RGBA", OUTPUT_SIZE, (0, 0, 0, 0))
    paste_x = (OUTPUT_SIZE[0] - draw_w) // 2
    paste_y = (OUTPUT_SIZE[1] - draw_h) // 2
    out.paste(resized, (paste_x, paste_y), resized)
    out.save(render_path, "PNG")


def main() -> None:
    for name in ("icon_wood", "icon_stone", "icon_food", "icon_influence"):
        process_icon(name)


if __name__ == "__main__":
    main()
