#!/usr/bin/env python3
"""
Generate a settler sprite variant by recoloring the original.
Creates settler_4dir_variant with different tunic/cap colors for variety.
"""
from pathlib import Path
from PIL import Image

SCRIPT_DIR = Path(__file__).resolve().parent
PROJECT_ROOT = SCRIPT_DIR.parent
UNITS_SOURCE = PROJECT_ROOT / "assets" / "units" / "settlers" / "source"
UNITS_RENDER = PROJECT_ROOT / "assets" / "units" / "settlers" / "render"

# Color mapping: (source_lo, source_hi, target) - recolor for variety
# Original: green cap, brown jacket. Variant: blue cap, tan/beige jacket
COLOR_SWAPS = [
    # cap green -> blue
    ((40, 80, 30), (130, 170, 110), (50, 90, 180)),
    # jacket brown -> warm tan
    ((70, 50, 30), (170, 140, 110), (200, 170, 130)),
    # darker brown (pants, boots) -> grey-brown
    ((40, 30, 15), (95, 85, 60), (100, 90, 75)),
]


def _color_dist(c: tuple, ref: tuple) -> float:
    return sum((a - b) ** 2 for a, b in zip(c[:3], ref[:3])) ** 0.5


def _in_range(rgb: tuple, lo: tuple, hi: tuple) -> bool:
    return all(lo[i] <= rgb[i] <= hi[i] for i in range(3))


def recolor_pixel(rgb: tuple, alpha: int) -> tuple:
    if alpha < 8:
        return (*rgb, alpha)
    r, g, b = rgb[:3]
    for (lo, hi, target) in COLOR_SWAPS:
        if _in_range((r, g, b), lo, hi):
            # Blend toward target
            blend = 0.85
            nr = int(r * (1 - blend) + target[0] * blend)
            ng = int(g * (1 - blend) + target[1] * blend)
            nb = int(b * (1 - blend) + target[2] * blend)
            return (max(0, min(255, nr)), max(0, min(255, ng)), max(0, min(255, nb)), alpha)
    return (*rgb[:3], alpha)


def main() -> None:
    source = UNITS_SOURCE / "settler_4dir.png"
    if not source.exists():
        source = UNITS_RENDER / "settler_4dir_render.png"
    if not source.exists():
        print("No settler source found")
        return

    img = Image.open(source).convert("RGBA")
    data = img.getdata()
    out = [recolor_pixel(p[:3], p[3] if len(p) > 3 else 255) for p in data]
    result = Image.new("RGBA", img.size)
    result.putdata(out)

    UNITS_RENDER.mkdir(parents=True, exist_ok=True)
    out_path = UNITS_RENDER / "settler_4dir_variant_render.png"
    result.save(out_path, "PNG")
    print(f"Saved: {out_path}")

    # Copy info.json from original
    info_src = UNITS_RENDER / "settler_4dir_render.info.json"
    info_dst = UNITS_RENDER / "settler_4dir_variant_render.info.json"
    if info_src.exists():
        import json
        data = json.loads(info_src.read_text())
        data["image_size"] = [result.width, result.height]
        info_dst.write_text(json.dumps(data, indent=2))
        print(f"Saved: {info_dst}")


if __name__ == "__main__":
    main()
