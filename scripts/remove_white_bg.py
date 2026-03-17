#!/usr/bin/env python3
"""
Process PNG assets, remove bright border-connected background, and bake aligned render PNGs.
Resources, terrain, and buildings are written to render/ with transparent background.
Units keep an info.json only when sprite-sheet metadata is still needed at runtime.

Usage:
  python remove_white_bg.py              # process all configured asset categories
  python remove_white_bg.py <path>       # process a single file (background removal only)
"""

import json
import sys
from dataclasses import dataclass
from collections import deque
from pathlib import Path
from typing import Any, Dict, Iterable, List, Optional, Tuple

try:
    from PIL import Image
except ImportError:
    print("Install Pillow: pip install Pillow")
    raise SystemExit(1)

# Paths relative to script location
SCRIPT_DIR = Path(__file__).resolve().parent
PROJECT_ROOT = SCRIPT_DIR.parent
SOURCE_DIR = PROJECT_ROOT / "assets" / "resources" / "source"
RENDER_DIR = PROJECT_ROOT / "assets" / "resources" / "render"
TERRAIN_SOURCE_DIR = PROJECT_ROOT / "assets" / "terrain" / "source"
TERRAIN_RENDER_DIR = PROJECT_ROOT / "assets" / "terrain" / "render"
UNITS_SOURCE_DIR = PROJECT_ROOT / "assets" / "units" / "settlers" / "source"
UNITS_RENDER_DIR = PROJECT_ROOT / "assets" / "units" / "settlers" / "render"
BUILDINGS_SOURCE_DIR = PROJECT_ROOT / "assets" / "buildings" / "source"
BUILDINGS_RENDER_DIR = PROJECT_ROOT / "assets" / "buildings" / "render"

# Output geometry: 2:1 isometric tile
TARGET_WIDTH = 128
TARGET_HEIGHT = 64
ASPECT_RATIO = TARGET_WIDTH / TARGET_HEIGHT  # 2.0

# Margins from edges (left, top, right, bottom) — content fits inside
MARGIN_LEFT = 4
MARGIN_TOP = 4
MARGIN_RIGHT = 4
MARGIN_BOTTOM = 4

# Content area = target size minus margins
CONTENT_WIDTH = TARGET_WIDTH - MARGIN_LEFT - MARGIN_RIGHT
CONTENT_HEIGHT = TARGET_HEIGHT - MARGIN_TOP - MARGIN_BOTTOM

# Terrain tiles should share nearly the same footprint, even if the source art
# has extra whitespace or a slightly narrow top face.
TERRAIN_TARGET_WIDTH = TARGET_WIDTH - 8
TERRAIN_TARGET_HEIGHT = TARGET_HEIGHT - 4

# Resource tiles use a taller baked canvas so objects can rise above the ground tile.
RESOURCE_RENDER_WIDTH = 160
RESOURCE_RENDER_HEIGHT = 192

# Legacy metadata canvas size kept for unit/resource metadata compatibility.
RESOURCE_CANVAS_SIZE = (256, 256)

# Max draw size per resource type (from stem name) — content scaled to fit
MAX_DRAW_SIZE: Dict[str, Tuple[int, int]] = {
    "tree": (142, 186),
    "stone": (116, 72),
    "berry_bush": (88, 72),
    "tent": (100, 120),
    "campfire": (80, 100),
    "fishing_boat": (120, 100),
}
DEFAULT_MAX_DRAW_SIZE = (100, 100)

TARGET_FOOTPRINT_WIDTH: Dict[str, int] = {
    "tree": 116,
    "stone": 116,
    "berry_bush": 88,
    "tent": 72,
    "campfire": 44,
    "fishing_boat": 96,
}
DEFAULT_TARGET_FOOTPRINT_WIDTH = 56

# For anti-aliased edges: pixels with avg RGB above this get partial transparency
SOFT_THRESHOLD = 235
BACKGROUND_CANDIDATE_THRESHOLD = 0.72
EDGE_DECONTAMINATION_RADIUS = 3
FOOTPRINT_ALPHA_THRESHOLD = 24
FOOTPRINT_MORPH_RADIUS = 1

# Alpha threshold for content boundary detection: only pixels with alpha >= this count as "content"
# Excludes faint anti-aliasing and noise from bbox/center calculations
ALPHA_CONTENT_THRESHOLD = 32

# Padding to expand content bbox (avoids cutting soft edges)
CONTENT_BBOX_PADDING = 1


@dataclass
class ContentAnalysis:
    image_size: Tuple[int, int]
    bbox_xywh: Optional[Tuple[int, int, int, int]]
    content_size: Tuple[int, int]
    free_space: Dict[str, int]
    center_of_mass: Tuple[float, float]
    normalized_center: Tuple[float, float]
    content_aspect_ratio: float
    occupancy_ratio: float


@dataclass
class DiamondFootprint:
    top: Tuple[int, int]
    right: Tuple[int, int]
    bottom: Tuple[int, int]
    left: Tuple[int, int]
    bbox_xywh: Tuple[int, int, int, int]
    size: Tuple[int, int]
    center: Tuple[float, float]
    score: float


@dataclass
class SupportAnalysis:
    support_bbox_xywh: Optional[Tuple[int, int, int, int]]
    support_size: Tuple[int, int]
    ground_anchor: Tuple[float, float]
    normalized_ground_anchor: Tuple[float, float]
    anchor_source: str
    footprint: Optional[DiamondFootprint]


def _iter_border_pixels(img: Image.Image) -> Iterable[Tuple[int, int, int, int]]:
    width, height = img.size
    pixels = img.load()

    for x in range(width):
        yield pixels[x, 0]
        if height > 1:
            yield pixels[x, height - 1]

    for y in range(1, height - 1):
        yield pixels[0, y]
        if width > 1:
            yield pixels[width - 1, y]


def _estimate_background_color(img: Image.Image) -> Tuple[int, int, int]:
    border_pixels: List[Tuple[int, int, int, int]] = list(_iter_border_pixels(img))
    if not border_pixels:
        return (255, 255, 255)

    sorted_by_brightness = sorted(border_pixels, key=lambda px: (px[0] + px[1] + px[2]) / 3.0, reverse=True)
    sample = sorted_by_brightness[: max(8, len(sorted_by_brightness) // 4)]
    count = max(1, len(sample))
    return (
        int(sum(px[0] for px in sample) / count),
        int(sum(px[1] for px in sample) / count),
        int(sum(px[2] for px in sample) / count),
    )


def _clamp01(value: float) -> float:
    return max(0.0, min(1.0, value))


def _background_similarity(pixel: Tuple[int, int, int, int], bg_color: Tuple[int, int, int]) -> float:
    r, g, b, a = pixel
    if a <= 0:
        return 1.0

    avg = (r + g + b) / 3.0
    bg_distance = abs(r - bg_color[0]) + abs(g - bg_color[1]) + abs(b - bg_color[2])
    color_span = max(r, g, b) - min(r, g, b)

    brightness_score = _clamp01((avg - (SOFT_THRESHOLD - 45)) / 45.0)
    distance_score = 1.0 - _clamp01(bg_distance / 145.0)
    flatness_score = 1.0 - _clamp01(color_span / 90.0)
    transparency_score = 1.0 - _clamp01((a - 48) / 207.0)

    return (
        brightness_score * 0.4
        + distance_score * 0.35
        + flatness_score * 0.15
        + transparency_score * 0.1
    )


def _is_background_candidate(pixel: Tuple[int, int, int, int], bg_color: Tuple[int, int, int]) -> bool:
    return _background_similarity(pixel, bg_color) >= BACKGROUND_CANDIDATE_THRESHOLD


def _background_neighbor_ratio(bg_mask: bytearray, width: int, height: int, x: int, y: int) -> float:
    background_neighbors = 0
    total_neighbors = 0

    for sample_y in range(max(0, y - 1), min(height, y + 2)):
        for sample_x in range(max(0, x - 1), min(width, x + 2)):
            if sample_x == x and sample_y == y:
                continue
            total_neighbors += 1
            if bg_mask[sample_y * width + sample_x]:
                background_neighbors += 1

    if total_neighbors <= 0:
        return 0.0
    return background_neighbors / total_neighbors


def _sample_foreground_color(
    pixels: Any,
    bg_mask: bytearray,
    width: int,
    height: int,
    x: int,
    y: int,
    bg_color: Tuple[int, int, int],
    max_radius: int = EDGE_DECONTAMINATION_RADIUS,
) -> Optional[Tuple[float, float, float]]:
    weighted_r = 0.0
    weighted_g = 0.0
    weighted_b = 0.0
    total_weight = 0.0

    for radius in range(1, max_radius + 1):
        for sample_y in range(max(0, y - radius), min(height, y + radius + 1)):
            for sample_x in range(max(0, x - radius), min(width, x + radius + 1)):
                if sample_x == x and sample_y == y:
                    continue
                if max(abs(sample_x - x), abs(sample_y - y)) != radius:
                    continue

                index = sample_y * width + sample_x
                if bg_mask[index]:
                    continue

                sample_pixel = pixels[sample_x, sample_y]
                sample_alpha = sample_pixel[3]
                if sample_alpha < ALPHA_CONTENT_THRESHOLD:
                    continue
                if _background_similarity(sample_pixel, bg_color) >= 0.55:
                    continue

                distance = abs(sample_x - x) + abs(sample_y - y)
                weight = (sample_alpha / 255.0) / max(1.0, float(distance))
                weighted_r += sample_pixel[0] * weight
                weighted_g += sample_pixel[1] * weight
                weighted_b += sample_pixel[2] * weight
                total_weight += weight

        if total_weight > 0.0:
            return (
                weighted_r / total_weight,
                weighted_g / total_weight,
                weighted_b / total_weight,
            )

    return None


def _unmix_from_background(
    pixel: Tuple[int, int, int, int],
    alpha: int,
    bg_color: Tuple[int, int, int],
) -> Tuple[float, float, float]:
    alpha_norm = max(alpha / 255.0, 0.001)
    corrected = []
    for channel, bg_channel in zip(pixel[:3], bg_color):
        unmixed = (channel - (bg_channel * (1.0 - alpha_norm))) / alpha_norm
        corrected.append(float(max(0.0, min(255.0, unmixed))))
    return (corrected[0], corrected[1], corrected[2])


def _soften_and_decontaminate_edges(
    img: Image.Image,
    bg_mask: bytearray,
    bg_color: Tuple[int, int, int],
) -> Image.Image:
    width, height = img.size
    source_pixels = img.load()
    out = img.copy()
    out_pixels = out.load()

    for y in range(height):
        for x in range(width):
            index = y * width + x
            if bg_mask[index]:
                continue

            pixel = source_pixels[x, y]
            alpha = pixel[3]
            if alpha <= 0:
                continue

            bg_neighbor_ratio = _background_neighbor_ratio(bg_mask, width, height, x, y)
            bg_similarity = _background_similarity(pixel, bg_color)
            fade_strength = bg_neighbor_ratio * _clamp01((bg_similarity - 0.35) / 0.65)
            new_alpha = int(round(alpha * (1.0 - (fade_strength * 0.85))))
            new_alpha = max(0, min(255, new_alpha))

            if new_alpha <= 2:
                out_pixels[x, y] = (pixel[0], pixel[1], pixel[2], 0)
                continue

            requires_cleanup = (0 < new_alpha < 255) or (bg_neighbor_ratio > 0.0 and bg_similarity > 0.18)
            if not requires_cleanup:
                if new_alpha != alpha:
                    out_pixels[x, y] = (pixel[0], pixel[1], pixel[2], new_alpha)
                continue

            target_rgb = _sample_foreground_color(source_pixels, bg_mask, width, height, x, y, bg_color)
            unmixed_rgb = _unmix_from_background(pixel, new_alpha, bg_color)
            if target_rgb is None:
                target_rgb = unmixed_rgb
            else:
                target_rgb = (
                    (unmixed_rgb[0] * 0.35) + (target_rgb[0] * 0.65),
                    (unmixed_rgb[1] * 0.35) + (target_rgb[1] * 0.65),
                    (unmixed_rgb[2] * 0.35) + (target_rgb[2] * 0.65),
                )

            correction_strength = _clamp01((bg_similarity * 0.7) + (bg_neighbor_ratio * 0.3))
            corrected_r = int(round((pixel[0] * (1.0 - correction_strength)) + (target_rgb[0] * correction_strength)))
            corrected_g = int(round((pixel[1] * (1.0 - correction_strength)) + (target_rgb[1] * correction_strength)))
            corrected_b = int(round((pixel[2] * (1.0 - correction_strength)) + (target_rgb[2] * correction_strength)))
            out_pixels[x, y] = (
                max(0, min(255, corrected_r)),
                max(0, min(255, corrected_g)),
                max(0, min(255, corrected_b)),
                new_alpha,
            )

    return out


def remove_white_background(img: Image.Image) -> Image.Image:
    """
    Remove bright background by flood-filling from the border.
    This preserves bright highlights inside the tile because only border-connected
    background pixels are cleared.
    """
    img = img.convert("RGBA")
    bg_color = _estimate_background_color(img)
    width, height = img.size
    pixels = img.load()
    visited = bytearray(width * height)
    queue = deque()

    def enqueue_if_background(x: int, y: int) -> None:
        if x < 0 or x >= width or y < 0 or y >= height:
            return
        index = y * width + x
        if visited[index]:
            return
        if not _is_background_candidate(pixels[x, y], bg_color):
            return
        visited[index] = 1
        queue.append((x, y))

    for x in range(width):
        enqueue_if_background(x, 0)
        enqueue_if_background(x, height - 1)

    for y in range(height):
        enqueue_if_background(0, y)
        enqueue_if_background(width - 1, y)

    while queue:
        x, y = queue.popleft()
        r, g, b, _a = pixels[x, y]
        pixels[x, y] = (r, g, b, 0)

        enqueue_if_background(x - 1, y)
        enqueue_if_background(x + 1, y)
        enqueue_if_background(x, y - 1)
        enqueue_if_background(x, y + 1)

    return _soften_and_decontaminate_edges(img, visited, bg_color)


def get_content_bbox(img: Image.Image, alpha_threshold: int = ALPHA_CONTENT_THRESHOLD) -> Optional[Tuple[int, int, int, int]]:
    """
    Bounding box of pixels with alpha >= alpha_threshold (x0, y0, x1, y1).
    Excludes faint anti-aliasing and noise for more accurate positioning.
    Falls back to alpha > 0 if threshold yields empty bbox (very faint content).
    """
    img = img.convert("RGBA")
    alpha = img.split()[3]
    width, height = img.size
    alpha_data = alpha.load()

    for threshold in (alpha_threshold, 1):
        x0, y0, x1, y1 = width, height, 0, 0
        found = False

        for y in range(height):
            for x in range(width):
                if alpha_data[x, y] >= threshold:
                    found = True
                    x0 = min(x0, x)
                    y0 = min(y0, y)
                    x1 = max(x1, x + 1)
                    y1 = max(y1, y + 1)

        if found:
            return (x0, y0, x1, y1)

    return None


def _expand_bbox(bbox: Tuple[int, int, int, int], padding: int, width: int, height: int) -> Tuple[int, int, int, int]:
    """Expand bbox by padding, clamped to image bounds."""
    x0, y0, x1, y1 = bbox
    x0 = max(0, x0 - padding)
    y0 = max(0, y0 - padding)
    x1 = min(width, x1 + padding)
    y1 = min(height, y1 + padding)
    return (x0, y0, x1, y1)


def analyze_image_content(img: Image.Image) -> ContentAnalysis:
    """Measure visible content geometry for layout, centering, and metadata export."""
    img = img.convert("RGBA")
    width, height = img.size
    bbox = get_content_bbox(img)

    if bbox is None:
        return ContentAnalysis(
            image_size=(width, height),
            bbox_xywh=None,
            content_size=(0, 0),
            free_space={"left": width, "top": height, "right": width, "bottom": height},
            center_of_mass=(width * 0.5, height * 0.5),
            normalized_center=(0.5, 0.5),
            content_aspect_ratio=0.0,
            occupancy_ratio=0.0,
        )

    x0, y0, x1, y1 = _expand_bbox(bbox, CONTENT_BBOX_PADDING, width, height)
    content_w = max(0, x1 - x0)
    content_h = max(0, y1 - y0)

    alpha = img.split()[3]
    alpha_data = alpha.load()
    weighted_x = 0.0
    weighted_y = 0.0
    total_weight = 0.0

    # Center of mass: only weight pixels with substantial alpha (same threshold as bbox)
    for y in range(y0, y1):
        for x in range(x0, x1):
            a = alpha_data[x, y]
            if a < ALPHA_CONTENT_THRESHOLD:
                continue
            weight = a / 255.0
            weighted_x += x * weight
            weighted_y += y * weight
            total_weight += weight

    if total_weight <= 0.0:
        center_x = x0 + content_w * 0.5
        center_y = y0 + content_h * 0.5
    else:
        center_x = weighted_x / total_weight
        center_y = weighted_y / total_weight

    bbox_area = max(1, content_w * content_h)
    image_area = max(1, width * height)

    return ContentAnalysis(
        image_size=(width, height),
        bbox_xywh=(x0, y0, content_w, content_h),
        content_size=(content_w, content_h),
        free_space={
            "left": x0,
            "top": y0,
            "right": max(0, width - x1),
            "bottom": max(0, height - y1),
        },
        center_of_mass=(center_x, center_y),
        normalized_center=(center_x / width, center_y / height),
        content_aspect_ratio=(content_w / content_h) if content_h else 0.0,
        occupancy_ratio=bbox_area / image_area,
    )


def _estimate_support_from_mask(
    mask: bytearray,
    width: int,
    height: int,
    visual_bbox_xywh: Tuple[int, int, int, int],
) -> Tuple[Optional[Tuple[int, int, int, int]], Tuple[float, float], str]:
    x0, y0, content_w, content_h = visual_bbox_xywh
    x1 = x0 + content_w
    y1 = y0 + content_h
    lower_band_height = max(6, int(round(content_h * 0.35)))
    lower_band_top = max(y0, y1 - lower_band_height)

    row_spans: List[Tuple[int, int, int, float]] = []
    for y in range(lower_band_top, y1):
        opaque_x = [x for x in range(x0, x1) if mask[y * width + x]]
        if not opaque_x:
            continue
        left = min(opaque_x)
        right = max(opaque_x)
        row_spans.append((y, left, right, (left + right) * 0.5))

    if row_spans:
        support_left = min(row[1] for row in row_spans)
        support_right = max(row[2] for row in row_spans)
        support_top = min(row[0] for row in row_spans)
        support_bottom = max(row[0] for row in row_spans)
        bottom_rows = row_spans[-3:]
        anchor_x = sum(row[3] for row in bottom_rows) / len(bottom_rows)
        anchor_y = float(max(row[0] for row in bottom_rows))
        return (
            (
                support_left,
                support_top,
                max(1, support_right - support_left + 1),
                max(1, support_bottom - support_top + 1),
            ),
            (anchor_x, anchor_y),
            "support_mask",
        )

    anchor_x = x0 + (content_w * 0.5)
    anchor_y = float(y1 - 1)
    fallback_height = max(1, lower_band_height)
    fallback_top = max(y0, y1 - fallback_height)
    return (
        (x0, fallback_top, max(1, content_w), max(1, y1 - fallback_top)),
        (anchor_x, anchor_y),
        "visual_bbox",
    )


def analyze_support_area(img: Image.Image, visual_analysis: ContentAnalysis) -> SupportAnalysis:
    """Separate ground support from the full visible mass for placement and footprint alignment."""
    width, height = img.size
    if visual_analysis.bbox_xywh is None:
        anchor = (width * 0.5, float(max(0, height - 1)))
        return SupportAnalysis(
            support_bbox_xywh=None,
            support_size=(0, 0),
            ground_anchor=anchor,
            normalized_ground_anchor=(anchor[0] / max(1, width), anchor[1] / max(1, height)),
            anchor_source="empty",
            footprint=None,
        )

    footprint = detect_isometric_footprint(img, visual_analysis)
    if footprint is not None:
        support_bbox_xywh = footprint.bbox_xywh
        support_size = footprint.size
        ground_anchor = (float(footprint.bottom[0]), float(footprint.bottom[1]))
        anchor_source = "footprint"
    else:
        mask, mask_width, mask_height = _build_footprint_mask(img)
        support_bbox_xywh, ground_anchor, anchor_source = _estimate_support_from_mask(
            mask,
            mask_width,
            mask_height,
            visual_analysis.bbox_xywh,
        )
        if support_bbox_xywh is None:
            support_size = (0, 0)
        else:
            support_size = (support_bbox_xywh[2], support_bbox_xywh[3])

    return SupportAnalysis(
        support_bbox_xywh=support_bbox_xywh,
        support_size=support_size,
        ground_anchor=ground_anchor,
        normalized_ground_anchor=(ground_anchor[0] / max(1, width), ground_anchor[1] / max(1, height)),
        anchor_source=anchor_source,
        footprint=footprint,
    )


def _build_binary_alpha_mask(
    img: Image.Image,
    threshold: int = FOOTPRINT_ALPHA_THRESHOLD,
) -> Tuple[bytearray, int, int]:
    alpha = img.convert("RGBA").getchannel("A")
    width, height = img.size
    alpha_data = alpha.load()
    mask = bytearray(width * height)

    for y in range(height):
        row_offset = y * width
        for x in range(width):
            if alpha_data[x, y] >= threshold:
                mask[row_offset + x] = 1

    return mask, width, height


def _morph_binary_mask(mask: bytearray, width: int, height: int, operation: str, radius: int) -> bytearray:
    if radius <= 0:
        return bytearray(mask)

    out = bytearray(width * height)
    for y in range(height):
        for x in range(width):
            found = False
            all_set = True

            for sample_y in range(max(0, y - radius), min(height, y + radius + 1)):
                for sample_x in range(max(0, x - radius), min(width, x + radius + 1)):
                    if abs(sample_x - x) + abs(sample_y - y) > radius:
                        continue
                    active = mask[sample_y * width + sample_x] > 0
                    if active:
                        found = True
                    else:
                        all_set = False

            index = y * width + x
            if operation == "dilate":
                out[index] = 1 if found else 0
            elif operation == "erode":
                out[index] = 1 if all_set else 0
            else:
                raise ValueError(f"Unknown mask operation: {operation}")

    return out


def _smooth_binary_mask(mask: bytearray, width: int, height: int) -> bytearray:
    out = bytearray(width * height)

    for y in range(height):
        for x in range(width):
            active_neighbors = 0
            total_neighbors = 0
            for sample_y in range(max(0, y - 1), min(height, y + 2)):
                for sample_x in range(max(0, x - 1), min(width, x + 2)):
                    total_neighbors += 1
                    if mask[sample_y * width + sample_x]:
                        active_neighbors += 1

            index = y * width + x
            if mask[index]:
                out[index] = 1 if active_neighbors >= 3 else 0
            else:
                out[index] = 1 if active_neighbors >= 5 else 0

    return out


def _build_footprint_mask(img: Image.Image) -> Tuple[bytearray, int, int]:
    mask, width, height = _build_binary_alpha_mask(img, FOOTPRINT_ALPHA_THRESHOLD)
    mask = _morph_binary_mask(mask, width, height, "dilate", FOOTPRINT_MORPH_RADIUS)
    mask = _morph_binary_mask(mask, width, height, "erode", FOOTPRINT_MORPH_RADIUS)
    mask = _smooth_binary_mask(mask, width, height)
    return mask, width, height


def _sample_mask_value(mask: bytearray, width: int, height: int, x: int, y: int, radius: int = 1) -> float:
    total = 0.0
    count = 0
    for sample_y in range(max(0, y - radius), min(height, y + radius + 1)):
        for sample_x in range(max(0, x - radius), min(width, x + radius + 1)):
            total += float(mask[sample_y * width + sample_x])
            count += 1
    return total / max(1, count)


def detect_isometric_footprint(img: Image.Image, analysis: ContentAnalysis) -> Optional[DiamondFootprint]:
    """
    Approximate the support diamond under an isometric sprite.
    This looks for a 2:1 rhombus near the lower part of a cleaned binary alpha mask.
    """
    if analysis.bbox_xywh is None:
        return None

    img = img.convert("RGBA")
    mask, width, height = _build_footprint_mask(img)
    x0, y0, content_w, content_h = analysis.bbox_xywh
    x1 = x0 + content_w
    y1 = y0 + content_h

    row_spans: List[Tuple[int, int, int, float]] = []
    for y in range(y0, y1):
        opaque_x = [x for x in range(x0, x1) if mask[y * width + x]]
        if not opaque_x:
            continue
        left = min(opaque_x)
        right = max(opaque_x)
        center = (left + right) * 0.5
        row_spans.append((y, left, right, center))

    if not row_spans:
        return None

    bottom_rows = row_spans[-3:]
    bottom_y = max(row[0] for row in bottom_rows)
    bottom_x = int(round(sum(row[3] for row in bottom_rows) / len(bottom_rows)))

    max_half_height = min(height // 2, max(6, content_h))
    best: Optional[DiamondFootprint] = None

    for half_height in range(6, max_half_height + 1):
        half_width = half_height * 2
        top_y = bottom_y - half_height * 2
        mid_y = bottom_y - half_height
        left_x = bottom_x - half_width
        right_x = bottom_x + half_width

        if top_y < 0 or left_x < 0 or right_x >= width:
            continue

        border_score = 0.0
        outside_penalty = 0.0
        samples = 0

        for step in range(0, half_height + 1):
            t = step / max(1, half_height)

            # Top-left edge and top-right edge.
            y_upper = int(round(top_y + step))
            x_left_upper = int(round(bottom_x - half_width * t))
            x_right_upper = int(round(bottom_x + half_width * t))

            border_score += _sample_mask_value(mask, width, height, x_left_upper, y_upper)
            border_score += _sample_mask_value(mask, width, height, x_right_upper, y_upper)
            outside_penalty += _sample_mask_value(mask, width, height, x_left_upper - 2, y_upper, radius=0)
            outside_penalty += _sample_mask_value(mask, width, height, x_right_upper + 2, y_upper, radius=0)
            samples += 2

            # Bottom-left edge and bottom-right edge.
            y_lower = int(round(mid_y + step))
            x_left_lower = int(round(left_x + half_width * t))
            x_right_lower = int(round(right_x - half_width * t))

            border_score += _sample_mask_value(mask, width, height, x_left_lower, y_lower)
            border_score += _sample_mask_value(mask, width, height, x_right_lower, y_lower)
            outside_penalty += _sample_mask_value(mask, width, height, x_left_lower - 2, y_lower, radius=0)
            outside_penalty += _sample_mask_value(mask, width, height, x_right_lower + 2, y_lower, radius=0)
            samples += 2

        bottom_score = _sample_mask_value(mask, width, height, bottom_x, bottom_y, radius=1)
        inside_score = _sample_mask_value(mask, width, height, bottom_x, mid_y, radius=1)
        score = ((border_score / max(1, samples)) * 0.55) + (inside_score * 0.25) + (bottom_score * 0.2) - (
            outside_penalty / max(1, samples)
        ) * 0.35

        footprint = DiamondFootprint(
            top=(bottom_x, top_y),
            right=(right_x, mid_y),
            bottom=(bottom_x, bottom_y),
            left=(left_x, mid_y),
            bbox_xywh=(left_x, top_y, half_width * 2, half_height * 2),
            size=(half_width * 2, half_height * 2),
            center=(float(bottom_x), float(mid_y)),
            score=score,
        )

        if best is None or footprint.score > best.score:
            best = footprint

    if best is None or best.score < 0.18:
        return None

    return best


def bake_alignment_to_tile(
    img: Image.Image,
    support_analysis: Optional[SupportAnalysis],
    target_size: Tuple[int, int],
) -> Image.Image:
    """
    Bake support alignment directly into the final render tile.
    The detected ground anchor is moved to bottom-center.
    """
    img = img.convert("RGBA")
    target_w, target_h = target_size
    canvas = Image.new("RGBA", (target_w, target_h), (0, 0, 0, 0))

    if support_analysis is None:
        analysis = analyze_image_content(img)
        if analysis.bbox_xywh is None:
            return canvas
        support_analysis = analyze_support_area(img, analysis)

    if support_analysis.support_bbox_xywh is None:
        desired_center_x = target_w * 0.5
        desired_bottom_y = target_h - 1
        analysis = analyze_image_content(img)
        current_center_x = analysis.bbox_xywh[0] + (analysis.bbox_xywh[2] * 0.5)
        current_bottom_y = analysis.bbox_xywh[1] + analysis.bbox_xywh[3] - 1
    else:
        desired_center_x = target_w * 0.5
        desired_bottom_y = target_h - 1
        current_center_x = support_analysis.ground_anchor[0]
        current_bottom_y = support_analysis.ground_anchor[1]

    offset_x = int(round(desired_center_x - current_center_x))
    offset_y = int(round(desired_bottom_y - current_bottom_y))
    canvas.paste(img, (offset_x, offset_y), img)
    return canvas


def fit_terrain_to_tile(img: Image.Image) -> Image.Image:
    """
    Normalize terrain art to a shared tile footprint.
    Terrain tiles must visually occupy a similar diamond width so adjacent tiles
    do not leave gaps even when the source art is slightly narrow.
    """
    img = img.convert("RGBA")
    bbox = get_content_bbox(img)
    out = Image.new("RGBA", (TARGET_WIDTH, TARGET_HEIGHT), (0, 0, 0, 0))
    if bbox is None:
        return out

    width, height = img.size
    x0, y0, x1, y1 = _expand_bbox(bbox, CONTENT_BBOX_PADDING, width, height)
    cropped = img.crop((x0, y0, x1, y1))
    if cropped.width <= 0 or cropped.height <= 0:
        return out

    resized = cropped.resize((TERRAIN_TARGET_WIDTH, TERRAIN_TARGET_HEIGHT), Image.Resampling.LANCZOS)
    analysis = analyze_image_content(resized)
    support_analysis = analyze_support_area(resized, analysis)
    if analysis.bbox_xywh is not None:
        return bake_alignment_to_tile(resized, support_analysis, (TARGET_WIDTH, TARGET_HEIGHT))

    paste_x = (TARGET_WIDTH - TERRAIN_TARGET_WIDTH) // 2
    paste_y = TARGET_HEIGHT - TERRAIN_TARGET_HEIGHT
    out.paste(resized, (paste_x, paste_y), resized)
    return out


def fit_resource_to_canvas(img: Image.Image, stem: str) -> Image.Image:
    """
    Scale a resource sprite to its target gameplay size and bake it into a taller
    render canvas. The support footprint is aligned to bottom-center of the canvas.
    """
    img = img.convert("RGBA")
    bbox = get_content_bbox(img)
    out = Image.new("RGBA", (RESOURCE_RENDER_WIDTH, RESOURCE_RENDER_HEIGHT), (0, 0, 0, 0))
    if bbox is None:
        return out

    width, height = img.size
    x0, y0, x1, y1 = _expand_bbox(bbox, CONTENT_BBOX_PADDING, width, height)
    cropped = img.crop((x0, y0, x1, y1))
    if cropped.width <= 0 or cropped.height <= 0:
        return out

    max_draw_w, max_draw_h = _max_draw_size_for_stem(stem)
    scale = min(max_draw_w / cropped.width, max_draw_h / cropped.height)
    draw_w = max(1, int(round(cropped.width * scale)))
    draw_h = max(1, int(round(cropped.height * scale)))
    resized = cropped.resize((draw_w, draw_h), Image.Resampling.LANCZOS)

    resized_analysis = analyze_image_content(resized)
    resized_support = analyze_support_area(resized, resized_analysis)
    if resized_support.footprint is not None:
        resized = _apply_perspective_footprint_correction(resized, resized_support.footprint, stem)
        resized_analysis = analyze_image_content(resized)
        resized_support = analyze_support_area(resized, resized_analysis)
    if resized_support.footprint is not None:
        resized = _normalize_resource_footprint_scale(resized, resized_support.footprint, stem)
        resized_analysis = analyze_image_content(resized)
        resized_support = analyze_support_area(resized, resized_analysis)

    pivot_x = resized_support.ground_anchor[0]
    pivot_y = resized_support.ground_anchor[1]

    offset_x = int(round((RESOURCE_RENDER_WIDTH * 0.5) - pivot_x))
    offset_y = int(round((RESOURCE_RENDER_HEIGHT - 1) - pivot_y))
    out.paste(resized, (offset_x, offset_y), resized)
    return out


def _max_draw_size_for_stem(stem: str) -> Tuple[int, int]:
    """Infer max draw size from filename (tree_tile, stone_tile, berry_bush_tile)."""
    for k, v in MAX_DRAW_SIZE.items():
        if k in stem.lower():
            return v
    return DEFAULT_MAX_DRAW_SIZE


def _target_footprint_width_for_stem(stem: str) -> int:
    for key, width in TARGET_FOOTPRINT_WIDTH.items():
        if key in stem.lower():
            return width
    return DEFAULT_TARGET_FOOTPRINT_WIDTH


def _apply_perspective_footprint_correction(
    img: Image.Image,
    footprint: DiamondFootprint,
    stem: str,
) -> Image.Image:
    """
    Widen a too-narrow support diamond with a perspective-aware horizontal stretch.
    Lower rows receive the full correction, while upper rows change much less.
    """
    target_width = _target_footprint_width_for_stem(stem)
    current_width = footprint.size[0]
    if current_width <= 0 or current_width >= target_width - 1:
        return img

    max_scale = min(2.2, float(target_width) / float(current_width))
    if max_scale <= 1.05:
        return img

    img = img.convert("RGBA")
    width, height = img.size
    alpha = img.getchannel("A")
    alpha_data = alpha.load()
    new_width = min(RESOURCE_RENDER_WIDTH - 4, max(width, int(round(width * max_scale))))
    out = Image.new("RGBA", (new_width, height), (0, 0, 0, 0))

    pivot_x = float(footprint.bottom[0])
    target_center_x = new_width * 0.5
    influence_start = max(0, footprint.top[1] - int(round(footprint.size[1] * 0.75)))
    influence_span = max(1, footprint.bottom[1] - influence_start)

    for y in range(height):
        opaque_x = [x for x in range(width) if alpha_data[x, y] > 1]
        if not opaque_x:
            continue

        left = min(opaque_x)
        right = max(opaque_x)
        row_width = right - left + 1
        row = img.crop((left, y, right + 1, y + 1))

        t = min(1.0, max(0.0, float(y - influence_start) / float(influence_span)))
        row_scale = 1.0 + (max_scale - 1.0) * (t * t)
        new_row_width = max(1, int(round(row_width * row_scale)))
        row_resized = row.resize((new_row_width, 1), Image.Resampling.BILINEAR)

        row_center = target_center_x + (((left + right) * 0.5) - pivot_x) * row_scale
        paste_x = int(round(row_center - new_row_width * 0.5))
        out.paste(row_resized, (paste_x, y), row_resized)

    return out


def _normalize_resource_footprint_scale(
    img: Image.Image,
    footprint: DiamondFootprint,
    stem: str,
) -> Image.Image:
    """
    Normalize a resource to the expected support-diamond width.
    This keeps the visible base aligned with a single terrain tile.
    """
    current_width = footprint.size[0]
    if current_width <= 0:
        return img

    target_width = _target_footprint_width_for_stem(stem)
    scale = float(target_width) / float(current_width)
    if abs(scale - 1.0) < 0.05:
        return img

    scaled_width = max(1, int(round(img.width * scale)))
    scaled_height = max(1, int(round(img.height * scale)))
    fit_scale = min(
        1.0,
        float(RESOURCE_RENDER_WIDTH - 4) / float(scaled_width),
        float(RESOURCE_RENDER_HEIGHT - 4) / float(scaled_height),
    )
    scaled_width = max(1, int(round(scaled_width * fit_scale)))
    scaled_height = max(1, int(round(scaled_height * fit_scale)))
    return img.resize((scaled_width, scaled_height), Image.Resampling.LANCZOS)


def _suggest_resource_draw_size(analysis: ContentAnalysis, stem: str) -> Tuple[int, int]:
    """Suggest draw size by fitting visible content into resource bounds."""
    content_w, content_h = analysis.content_size
    if content_w <= 0 or content_h <= 0:
        return (0, 0)

    max_draw = _max_draw_size_for_stem(stem)
    scale = min(max_draw[0] / content_w, max_draw[1] / content_h)
    draw_w = max(1, int(round(content_w * scale)))
    draw_h = max(1, int(round(content_h * scale)))
    return (draw_w, draw_h)


def _suggest_centering_offset(
    analysis: ContentAnalysis,
    draw_size: Tuple[int, int],
    source_size: Tuple[int, int],
    support_analysis: Optional[SupportAnalysis] = None,
) -> Tuple[int, int]:
    """
    Suggest screen-space offset from visual imbalance and ground-anchor drift.
    Positive result means "needs more room" in that direction in final placement metadata.
    """
    src_w, src_h = source_size
    draw_w, draw_h = draw_size
    if src_w <= 0 or src_h <= 0 or draw_w <= 0 or draw_h <= 0:
        return (0, 0)

    scale_x = draw_w / src_w
    scale_y = draw_h / src_h
    free = analysis.free_space

    horizontal_imbalance = (free["right"] - free["left"]) * 0.5 * scale_x * 0.35
    vertical_imbalance = (free["bottom"] - free["top"]) * 0.5 * scale_y * 0.2

    center_bias_x = ((0.5 - analysis.normalized_center[0]) * draw_w) * 0.2
    center_bias_y = ((1.0 - analysis.normalized_center[1]) * draw_h - draw_h * 0.5) * 0.15

    if support_analysis is not None:
        expected_anchor_x = src_w * 0.5
        expected_anchor_y = src_h - 1
        anchor_bias_x = (expected_anchor_x - support_analysis.ground_anchor[0]) * scale_x
        anchor_bias_y = (expected_anchor_y - support_analysis.ground_anchor[1]) * scale_y
        center_bias_x += anchor_bias_x
        center_bias_y += anchor_bias_y

        if support_analysis.support_bbox_xywh is not None:
            support_x, _support_y, support_w, _support_h = support_analysis.support_bbox_xywh
            support_center_x = support_x + (support_w * 0.5)
            center_bias_x += ((src_w * 0.5) - support_center_x) * scale_x * 0.35

    return (
        int(round(horizontal_imbalance + center_bias_x)),
        int(round(vertical_imbalance + center_bias_y)),
    )


def _footprint_to_dict(footprint: Optional[DiamondFootprint]) -> Optional[Dict[str, Any]]:
    if footprint is None:
        return None

    return {
        "top": [footprint.top[0], footprint.top[1]],
        "right": [footprint.right[0], footprint.right[1]],
        "bottom": [footprint.bottom[0], footprint.bottom[1]],
        "left": [footprint.left[0], footprint.left[1]],
        "bbox": [footprint.bbox_xywh[0], footprint.bbox_xywh[1], footprint.bbox_xywh[2], footprint.bbox_xywh[3]],
        "size": [footprint.size[0], footprint.size[1]],
        "center": [round(footprint.center[0], 3), round(footprint.center[1], 3)],
        "score": round(footprint.score, 5),
    }


def _support_to_dict(support_analysis: SupportAnalysis) -> Dict[str, Any]:
    return {
        "bbox": None
        if support_analysis.support_bbox_xywh is None
        else [
            support_analysis.support_bbox_xywh[0],
            support_analysis.support_bbox_xywh[1],
            support_analysis.support_bbox_xywh[2],
            support_analysis.support_bbox_xywh[3],
        ],
        "size": [support_analysis.support_size[0], support_analysis.support_size[1]],
        "ground_anchor": [
            round(support_analysis.ground_anchor[0], 3),
            round(support_analysis.ground_anchor[1], 3),
        ],
        "normalized_ground_anchor": [
            round(support_analysis.normalized_ground_anchor[0], 5),
            round(support_analysis.normalized_ground_anchor[1], 5),
        ],
        "anchor_source": support_analysis.anchor_source,
    }


def build_info_json(img: Image.Image, stem: str, baked_tile: bool = False) -> Dict[str, Any]:
    """
    Build info.json dict for Godot with separate visual and support geometry.
    """
    visual_analysis = analyze_image_content(img)
    support_analysis = analyze_support_area(img, visual_analysis)
    image_size = [img.width, img.height]
    if visual_analysis.bbox_xywh is None:
        return {
            "image_size": image_size,
            "visual_bbox": None,
            "visual_size": [0, 0],
            "content_bbox": None,
            "content_size": [0, 0],
            "pivot": [TARGET_WIDTH // 2, TARGET_HEIGHT],
            "draw_size": [0, 0],
            "texture_origin": [-RESOURCE_CANVAS_SIZE[0] // 2, -RESOURCE_CANVAS_SIZE[1]],
            "canvas_size": list(RESOURCE_CANVAS_SIZE),
            "free_space": visual_analysis.free_space,
            "center_of_mass": [visual_analysis.center_of_mass[0], visual_analysis.center_of_mass[1]],
            "normalized_center": [visual_analysis.normalized_center[0], visual_analysis.normalized_center[1]],
            "content_aspect_ratio": visual_analysis.content_aspect_ratio,
            "occupancy_ratio": visual_analysis.occupancy_ratio,
            "support": _support_to_dict(support_analysis),
            "support_bbox": None,
            "support_size": [0, 0],
            "ground_anchor": [
                round(support_analysis.ground_anchor[0], 3),
                round(support_analysis.ground_anchor[1], 3),
            ],
            "normalized_ground_anchor": [
                round(support_analysis.normalized_ground_anchor[0], 5),
                round(support_analysis.normalized_ground_anchor[1], 5),
            ],
            "anchor_source": support_analysis.anchor_source,
            "footprint_diamond": None,
        }

    x0, y0, cw, ch = visual_analysis.bbox_xywh

    # Pivot: tile bottom center (64, 64) for isometric grid alignment metadata.
    pivot_x = TARGET_WIDTH >> 1
    pivot_y = TARGET_HEIGHT

    draw_w, draw_h = _suggest_resource_draw_size(visual_analysis, stem)
    # Cap to fit within canvas
    if draw_h > RESOURCE_CANVAS_SIZE[1]:
        scale = RESOURCE_CANVAS_SIZE[1] / draw_h
        draw_w = max(1, int(draw_w * scale))
        draw_h = RESOURCE_CANVAS_SIZE[1]

    # Metadata texture_origin still uses the legacy 256x256 metadata canvas.
    tex_origin_x = -RESOURCE_CANVAS_SIZE[0] // 2
    tex_origin_y = -RESOURCE_CANVAS_SIZE[1]
    suggested_offset = _suggest_centering_offset(
        visual_analysis,
        (draw_w, draw_h),
        (img.width, img.height),
        support_analysis,
    )
    if baked_tile:
        draw_w, draw_h = TARGET_WIDTH, TARGET_HEIGHT
        suggested_offset = (0, 0)

    return {
        "image_size": image_size,
        "visual_bbox": [x0, y0, cw, ch],
        "visual_size": [cw, ch],
        "content_bbox": [x0, y0, cw, ch],
        "content_size": [cw, ch],
        "pivot": [pivot_x, pivot_y],
        "draw_size": [draw_w, draw_h],
        "texture_origin": [tex_origin_x, tex_origin_y],
        "canvas_size": list(RESOURCE_CANVAS_SIZE),
        "aspect_ratio": ASPECT_RATIO,
        "margins": {"left": MARGIN_LEFT, "top": MARGIN_TOP, "right": MARGIN_RIGHT, "bottom": MARGIN_BOTTOM},
        "free_space": visual_analysis.free_space,
        "center_of_mass": [round(visual_analysis.center_of_mass[0], 3), round(visual_analysis.center_of_mass[1], 3)],
        "normalized_center": [round(visual_analysis.normalized_center[0], 5), round(visual_analysis.normalized_center[1], 5)],
        "content_aspect_ratio": round(visual_analysis.content_aspect_ratio, 5),
        "occupancy_ratio": round(visual_analysis.occupancy_ratio, 5),
        "support": _support_to_dict(support_analysis),
        "support_bbox": None
        if support_analysis.support_bbox_xywh is None
        else [
            support_analysis.support_bbox_xywh[0],
            support_analysis.support_bbox_xywh[1],
            support_analysis.support_bbox_xywh[2],
            support_analysis.support_bbox_xywh[3],
        ],
        "support_size": [support_analysis.support_size[0], support_analysis.support_size[1]],
        "ground_anchor": [round(support_analysis.ground_anchor[0], 3), round(support_analysis.ground_anchor[1], 3)],
        "normalized_ground_anchor": [
            round(support_analysis.normalized_ground_anchor[0], 5),
            round(support_analysis.normalized_ground_anchor[1], 5),
        ],
        "anchor_source": support_analysis.anchor_source,
        "suggested_draw_size": [draw_w, draw_h],
        "suggested_placement_offset": [suggested_offset[0], suggested_offset[1]],
        "placement_offset": [suggested_offset[0], suggested_offset[1]],
        "footprint_diamond": _footprint_to_dict(support_analysis.footprint),
    }


def process_source_to_render() -> None:
    if not SOURCE_DIR.exists():
        return

    print(f"Output: {RESOURCE_RENDER_WIDTH}x{RESOURCE_RENDER_HEIGHT} resource canvas")
    print(f"Margins: L{MARGIN_LEFT} T{MARGIN_TOP} R{MARGIN_RIGHT} B{MARGIN_BOTTOM}")
    print(f"Content area: {CONTENT_WIDTH}x{CONTENT_HEIGHT}\n")

    _process_baked_render_directory(
        SOURCE_DIR,
        RENDER_DIR,
        "--- Resources ---",
        fit_resource_to_canvas,
    )


def _process_baked_render_directory(
    source_dir: Path,
    render_dir: Path,
    header: str,
    fit_fn,
) -> None:
    render_dir.mkdir(parents=True, exist_ok=True)
    print(f"\n{header}\n")

    for path in sorted(source_dir.glob("*.png")):
        if path.name.endswith(".import"):
            continue
        if "_render" in path.name:
            continue

        stem = path.stem
        out_name = f"{stem}_render.png"
        out_path = render_dir / out_name

        print(f"Processing: {path.name} -> {out_name}")
        img = Image.open(path).convert("RGBA")
        no_bg = remove_white_background(img)
        result = fit_fn(no_bg, stem)
        result.save(out_path, "PNG")
        print(f"  Saved: {out_path}")
        print("  Metadata: baked into render PNG")


def _parse_sprite_frames(stem: str, width: int, height: int) -> Optional[Tuple[int, int, int]]:
    """
    Detect sprite sheet layout from filename. Returns (frame_count, frame_width, frame_height) or None.
    E.g. settler_4dir -> 4 frames, 128x64 each (for 512x64 image).
    """
    if "_4dir" in stem.lower() or "_4_dir" in stem.lower():
        if width % 4 == 0:
            return (4, width // 4, height)
    return None


def build_sprite_sheet_info_json(img: Image.Image, stem: str, frame_count: int, frame_w: int, frame_h: int) -> Dict[str, Any]:
    """Build info.json for sprite sheet (e.g. 4-direction unit)."""
    return {
        "image_size": [img.width, img.height],
        "frame_count": frame_count,
        "frame_size": [frame_w, frame_h],
        "frames": [
            {"index": i, "x": i * frame_w, "y": 0, "width": frame_w, "height": frame_h}
            for i in range(frame_count)
        ],
        "directions": ["west", "south", "east", "north"][:frame_count],
    }


def build_terrain_info_json(img: Image.Image) -> Dict[str, Any]:
    """Build terrain analysis metadata for debugging or one-off inspection."""
    visual_analysis = analyze_image_content(img)
    support_analysis = analyze_support_area(img, visual_analysis)
    if visual_analysis.bbox_xywh is None:
        return {
            "image_size": [TARGET_WIDTH, TARGET_HEIGHT],
            "visual_bbox": None,
            "content_bbox": None,
            "texture_origin": [-TARGET_WIDTH // 2, -TARGET_HEIGHT],
            "free_space": visual_analysis.free_space,
            "center_of_mass": [visual_analysis.center_of_mass[0], visual_analysis.center_of_mass[1]],
            "normalized_center": [visual_analysis.normalized_center[0], visual_analysis.normalized_center[1]],
            "content_aspect_ratio": visual_analysis.content_aspect_ratio,
            "occupancy_ratio": visual_analysis.occupancy_ratio,
            "support": _support_to_dict(support_analysis),
            "support_bbox": None,
            "support_size": [0, 0],
            "ground_anchor": [
                round(support_analysis.ground_anchor[0], 3),
                round(support_analysis.ground_anchor[1], 3),
            ],
            "normalized_ground_anchor": [
                round(support_analysis.normalized_ground_anchor[0], 5),
                round(support_analysis.normalized_ground_anchor[1], 5),
            ],
            "anchor_source": support_analysis.anchor_source,
            "footprint_diamond": None,
        }

    x0, y0, content_w, content_h = visual_analysis.bbox_xywh
    suggested_offset = _suggest_centering_offset(
        visual_analysis,
        (TARGET_WIDTH, TARGET_HEIGHT),
        (TARGET_WIDTH, TARGET_HEIGHT),
        support_analysis,
    )
    return {
        "image_size": [TARGET_WIDTH, TARGET_HEIGHT],
        "visual_bbox": [x0, y0, content_w, content_h],
        "content_bbox": [x0, y0, content_w, content_h],
        "texture_origin": [-TARGET_WIDTH // 2, -TARGET_HEIGHT],
        "aspect_ratio": ASPECT_RATIO,
        "free_space": visual_analysis.free_space,
        "center_of_mass": [round(visual_analysis.center_of_mass[0], 3), round(visual_analysis.center_of_mass[1], 3)],
        "normalized_center": [round(visual_analysis.normalized_center[0], 5), round(visual_analysis.normalized_center[1], 5)],
        "content_aspect_ratio": round(visual_analysis.content_aspect_ratio, 5),
        "occupancy_ratio": round(visual_analysis.occupancy_ratio, 5),
        "support": _support_to_dict(support_analysis),
        "support_bbox": None
        if support_analysis.support_bbox_xywh is None
        else [
            support_analysis.support_bbox_xywh[0],
            support_analysis.support_bbox_xywh[1],
            support_analysis.support_bbox_xywh[2],
            support_analysis.support_bbox_xywh[3],
        ],
        "support_size": [support_analysis.support_size[0], support_analysis.support_size[1]],
        "ground_anchor": [round(support_analysis.ground_anchor[0], 3), round(support_analysis.ground_anchor[1], 3)],
        "normalized_ground_anchor": [
            round(support_analysis.normalized_ground_anchor[0], 5),
            round(support_analysis.normalized_ground_anchor[1], 5),
        ],
        "anchor_source": support_analysis.anchor_source,
        "suggested_draw_size": [TARGET_WIDTH, TARGET_HEIGHT],
        "suggested_placement_offset": [suggested_offset[0], suggested_offset[1]],
        "placement_offset": [suggested_offset[0], suggested_offset[1]],
        "footprint_diamond": _footprint_to_dict(support_analysis.footprint),
    }


def process_terrain() -> None:
    """Process terrain tiles and bake alignment directly into the render PNG."""
    if not TERRAIN_SOURCE_DIR.exists():
        return

    TERRAIN_RENDER_DIR.mkdir(parents=True, exist_ok=True)
    print(f"\n--- Terrain ---\n")

    for path in sorted(TERRAIN_SOURCE_DIR.glob("*.png")):
        if "_render" in path.name:
            continue

        stem = path.stem
        out_name = f"{stem}_render.png"
        out_path = TERRAIN_RENDER_DIR / out_name

        print(f"Processing: {path.name} -> {out_name}")
        img = Image.open(path).convert("RGBA")
        no_bg = remove_white_background(img)
        result = fit_terrain_to_tile(no_bg)
        result.save(out_path, "PNG")
        print(f"  Saved: {out_path}")

        print("  Metadata: baked into render PNG")


def process_buildings() -> None:
    """Process buildings and bake alignment directly into the render PNG."""
    if not BUILDINGS_SOURCE_DIR.exists():
        return

    _process_baked_render_directory(
        BUILDINGS_SOURCE_DIR,
        BUILDINGS_RENDER_DIR,
        "--- Buildings ---",
        fit_resource_to_canvas,
    )


def process_units() -> None:
    """Process units/settlers: sprite sheets (4 frames), remove white only, no fit."""
    if not UNITS_SOURCE_DIR.exists():
        return

    UNITS_RENDER_DIR.mkdir(parents=True, exist_ok=True)
    print(f"\n--- Units (settlers) ---\n")

    for path in sorted(UNITS_SOURCE_DIR.glob("*.png")):
        if path.name.endswith(".import"):
            continue
        if "_render" in path.name:
            continue

        stem = path.stem
        out_name = f"{stem}_render.png"
        out_path = UNITS_RENDER_DIR / out_name

        print(f"Processing: {path.name} -> {out_name}")
        img = Image.open(path).convert("RGBA")
        result = remove_white_background(img)

        layout = _parse_sprite_frames(stem, result.width, result.height)
        if layout:
            frame_count, frame_w, frame_h = layout
            print(f"  Sprite sheet: {frame_count} frames, {frame_w}x{frame_h} each")
            # Frame 0=left, 1=right: flip frame 1 so frames 0 and 1 face opposite directions
            if frame_count == 4 and frame_w == 128:
                frame1 = result.crop((frame_w, 0, frame_w * 2, frame_h)).transpose(Image.Transpose.FLIP_LEFT_RIGHT)
                result.paste(frame1, (frame_w, 0))
                print(f"  Flipped frame 1 for left/right opposition")
            info = build_sprite_sheet_info_json(result, stem, frame_count, frame_w, frame_h)
        else:
            info = build_info_json(result, stem)

        result.save(out_path, "PNG")
        print(f"  Saved: {out_path}")

        info_path = UNITS_RENDER_DIR / f"{stem}_render.info.json"
        with open(info_path, "w", encoding="utf-8") as f:
            json.dump(info, f, indent=2, ensure_ascii=False)
        print(f"  Saved: {info_path}")


def process_single_file(file_path: Path) -> None:
    """Process single file: remove white only, no fit/resize. Save to same dir with _render suffix."""
    if not file_path.exists():
        print(f"File not found: {file_path}")
        raise SystemExit(1)
    if file_path.suffix.lower() != ".png":
        print(f"Not a PNG file: {file_path}")
        raise SystemExit(1)

    stem = file_path.stem
    if stem.endswith("_render"):
        print(f"Skipping render file: {file_path}")
        return

    out_path = file_path.parent / f"{stem}_render.png"
    print(f"Processing: {file_path.name} -> {out_path.name}")
    img = Image.open(file_path).convert("RGBA")
    result = remove_white_background(img)
    result.save(out_path, "PNG")
    print(f"  Saved: {out_path}")


if __name__ == "__main__":
    if len(sys.argv) >= 2:
        path = Path(sys.argv[1]).resolve()
        process_single_file(path)
        print("Done.")
    else:
        if SOURCE_DIR.exists():
            process_source_to_render()
        process_terrain()
        process_buildings()
        process_units()
        print("Done.")
