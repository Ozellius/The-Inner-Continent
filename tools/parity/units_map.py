"""Landscape-unit map of a world's 100 m pass (TRANSMISSION 345): hillshaded relief tinted by
unit, with rivers, a legend, a scale bar and a title.

    worldgen global <code> <dir>
    py tools/parity/units_map.py <dir> <out.png> "<title>" [x0 y0 km]

The optional window (km) crops the map; the picture is about 900 px wide.
"""

import json
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont

NAMES = [
    "plain",
    "mountain",
    "tower karst",
    "karst upland",
    "rainforest domes",
    "canyon country",
    "badlands",
    "glacial",
    "volcanic",
    "cold plain",
]
COLOURS = [
    (214, 214, 190),
    (176, 150, 120),
    (60, 170, 120),
    (150, 190, 220),
    (40, 120, 50),
    (215, 120, 60),
    (230, 180, 70),
    (235, 245, 255),
    (150, 60, 60),
    (170, 140, 200),
]
SEA = (120, 160, 200)


def font(size):
    try:
        return ImageFont.truetype("arial.ttf", size)
    except OSError:
        return ImageFont.load_default()


def main():
    d, out, title = sys.argv[1], sys.argv[2], sys.argv[3]
    meta = json.load(open(f"{d}/meta.json"))
    n, m = meta["n"], meta["m"]
    e = np.fromfile(f"{d}/e.f32", np.float32).reshape(n, n)
    sea = np.fromfile(f"{d}/sea.u8", np.uint8).reshape(n, n)
    unit = np.fromfile(f"{d}/unit.u8", np.uint8).reshape(n, n)
    area = np.fromfile(f"{d}/area.f32", np.float32).reshape(n, n)
    km = n * m / 1000.0
    x0, y0, w = 0.0, 0.0, km
    if len(sys.argv) >= 7:
        x0, y0, w = float(sys.argv[4]), float(sys.argv[5]), float(sys.argv[6])
    i0, j0 = int(x0 * 1000 / m), int(y0 * 1000 / m)
    c = int(w * 1000 / m)
    sl = (slice(j0, j0 + c), slice(i0, i0 + c))
    e, sea, unit, area = e[sl], sea[sl], unit[sl], area[sl]
    # hillshade, light from the north-west
    gy, gx = np.gradient(e * 1000.0, m)
    sh = np.clip(0.75 + 0.9 * (-gx * 0.7 + gy * 0.7) / np.sqrt(1 + gx * gx + gy * gy), 0.35, 1.15)
    rgb = np.zeros(e.shape + (3,), np.float32)
    pal = np.array(COLOURS, np.float32)
    rgb[:] = pal[np.minimum(unit, len(COLOURS) - 1)]
    rgb *= sh[..., None]
    rgb[sea != 0] = SEA
    # rivers
    riv = (area > 40) & (sea == 0)
    rgb[riv] = (40, 90, 170)
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8))
    size = 900
    img = img.resize((size, size), Image.Resampling.NEAREST if c < size else Image.Resampling.LANCZOS)
    # legend (units present), scale bar, title
    present = [k for k in range(len(NAMES)) if np.any((unit == k) & (sea == 0))]
    canvas = Image.new("RGB", (size + 210, size + 40), (255, 255, 255))
    canvas.paste(img, (0, 0))
    dr = ImageDraw.Draw(canvas)
    f, fb = font(15), font(17)
    for q, k in enumerate(present):
        y = 20 + q * 26
        dr.rectangle([size + 12, y, size + 32, y + 18], fill=COLOURS[k], outline=(0, 0, 0))
        dr.text((size + 40, y), NAMES[k], fill=(0, 0, 0), font=f)
    dr.text((8, size + 10), title, fill=(0, 0, 0), font=fb)
    # a round scale length near a fifth of the width
    target = w / 5
    step = min([1, 2, 5, 10, 20, 50], key=lambda s: abs(s - target)) if target >= 1 else round(target, 1) or 0.5
    px = step / w * size
    bx = size - px - 10
    dr.rectangle([bx, size + 16, bx + px, size + 24], fill=(0, 0, 0))
    dr.text((bx + px / 2 - 15, size - 4), f"{step:g} km", fill=(0, 0, 0), font=f)
    canvas.save(out)


main()
