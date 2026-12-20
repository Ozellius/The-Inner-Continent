"""Camp close-up art (design AD1a, user 20 Dec; kept for reuse): a broadleaf tree seen from
above, built from stacked noisy layers like the conifer (`conifer.py`), on the same pink debug
background.

A broadleaf crown is not a cone but a cluster of rounded domes. Each layer is a group of lumps
(the big branches' leaf masses) spread round the trunk, with a scalloped edge of leaf clusters,
small holes where the light gets through, its own circular gradient (darker centre, lighter
edge) and each lump lit from the north-west; the layers get fewer and smaller lumps, lighter
and yellower, towards the top. The tree casts a soft shadow to the south-east. 2 cm per pixel.
Needs numpy, scipy and Pillow (review tools only, not part of the game).

    py tools/art/broadleaf.py <out.png>

writes a sheet: four trees (crowns 8, 6, 10, 4 m), tree 1 layer by layer, and a close look at
an edge. `tree(seed, layers, crown_m)` returns one tree and its layers, for reuse.
"""
import sys

import numpy as np
from PIL import Image, ImageDraw

from conifer import CM_PX, PINK, fbm, font, noise, smooth

SIZE = 720  # px per tree cell (14.4 m)


def tree(seed, layers=4, crown_m=8.0):
    rng = np.random.default_rng(seed)
    n = SIZE
    y, x = np.mgrid[0:n, 0:n].astype(np.float32)
    cx = cy = n / 2
    dx, dy = x - cx, y - cy
    r = np.hypot(dx, dy)
    R = crown_m * 100 / CM_PX / 2  # crown radius, px
    out = np.zeros((n, n, 3), np.float32) + np.array(PINK, np.float32)
    # the crown's outline, for the shadow: lumpy, pushed south-east
    out_n = fbm(n, 40, rng)
    sh = smooth(R * 1.05, R * 0.55, np.hypot(dx - R * 0.3, dy - R * 0.3) * (0.85 + 0.3 * out_n))
    out *= (1 - 0.35 * sh)[..., None]
    debug = []
    c_lo = np.array([34, 66, 30], np.float32)
    c_hi = np.array([120, 150, 58], np.float32)
    leaf = fbm(n, 6, rng)  # leaf clusters, shared by all layers (scale about 12 cm)
    for k in range(layers):
        f = k / max(layers - 1, 1)
        rk = R * (1.0 - 0.55 * f)
        # the lumps: big near the trunk, smaller towards the edge; fewer on upper layers
        nl = int(13 - 2.5 * k + rng.integers(0, 3))
        a = np.zeros((n, n), np.float32)
        shade = np.zeros((n, n), np.float32)
        a0 = rng.random() * 2 * np.pi
        for i in range(nl):
            # spread round the trunk (golden angle), with some jitter
            ang = a0 + i * 2.39996 + 0.5 * (rng.random() - 0.5)
            dist = rk * (0.1 + 0.6 * np.sqrt((i + rng.random()) / nl))
            lr = rk * (0.32 + 0.22 * rng.random()) * (1.0 - 0.25 * dist / rk)
            lx, ly = cx + dist * np.cos(ang), cy + dist * np.sin(ang)
            ddx, ddy = x - lx, y - ly
            d = np.hypot(ddx, ddy)
            # a scalloped edge: leaf clusters bulge out and bite in
            redge = lr * (0.85 + 0.35 * (leaf - 0.5) + 0.2 * (fbm(n, 18, rng) - 0.5))
            inside = smooth(redge + 1.2, redge - 1.2, d)
            # the dome: lit on its north-west side, darker round its far side
            v = np.clip(d / np.maximum(redge, 1), 0, 1)
            lit = np.clip((-ddx - ddy) / (np.sqrt(2) * np.maximum(lr, 1)), -1, 1)
            s = 0.8 + 0.28 * lit * np.sqrt(v) - 0.12 * v
            # a later lump covers an earlier one (its shade where it lies on top)
            shade = np.where(inside > a, s, shade)
            a = np.maximum(a, inside)
        u = np.clip(r / max(rk, 1), 0, 1.3)
        # holes where the light gets through: small, rounder than the conifer's gaps, more
        # towards the edge of the layer
        hn = fbm(n, 5 + 2 * f, rng)
        hole_t = 0.24 + 0.16 * u
        holes = smooth(hole_t - 0.03, hole_t + 0.03, hn)
        alpha = a * holes * (0.9 - 0.08 * f)
        # colour: the layer's tone, its circular gradient (darker centre, lighter edge), the
        # lumps' light and a fine leaf grain
        base = c_lo + (c_hi - c_lo) * f
        grad = 0.78 + 0.35 * smooth(0.0, 1.0, u)
        grain = 0.88 + 0.24 * noise(n, 2.0, rng)
        col = base[None, None, :] * (grad * shade * grain)[..., None]
        # the layer darkens what is under it round its edge
        under = smooth(0.3, 1.0, a) * 0.1
        out *= (1 - under)[..., None]
        out = out * (1 - alpha[..., None]) + col * alpha[..., None]
        lay = np.zeros((n, n, 3), np.float32) + np.array(PINK, np.float32)
        debug.append(lay * (1 - alpha[..., None]) + col * alpha[..., None])
    img = Image.fromarray(np.clip(out, 0, 255).astype(np.uint8))
    return img, [Image.fromarray(np.clip(dd, 0, 255).astype(np.uint8)) for dd in debug]


def main(out):
    seeds = [5, 23, 61, 88]
    sizes = [8.0, 6.0, 10.0, 4.0]
    trees = [tree(s, crown_m=m) for s, m in zip(seeds, sizes)]
    n = SIZE
    head = 34
    W = n * 4
    half = n // 2
    H = head + n + head + half + 30
    sheet = Image.new("RGB", (W, H), PINK)
    d = ImageDraw.Draw(sheet)
    d.text((8, 8), "Broadleaf trees from above, stacked noisy layers (debug; 2 cm per pixel; crowns 8, 6, 10, 4 m)", fill=(30, 30, 30), font=font(16))
    for i, (img, _) in enumerate(trees):
        sheet.paste(img, (i * n, head))
    y2 = head + n + head
    d.text((8, head + n + 8), "Tree 1 layer by layer (bottom to top), then all together (half size)", fill=(30, 30, 30), font=font(16))
    parts = trees[0][1] + [trees[0][0]]
    for i, p in enumerate(parts):
        sheet.paste(p.resize((half, half), Image.Resampling.LANCZOS), (i * half, y2))
    crop = trees[2][0].crop((half + 120, half - 120, half + 240, half)).resize((half, half), Image.Resampling.NEAREST)
    x3 = len(parts) * half + 20
    sheet.paste(crop, (x3, y2))
    d.text((x3, y2 - 18), "tree 3, edge, x2", fill=(30, 30, 30), font=font(14))
    # scale bar, 2 m
    px = 100 / CM_PX
    bx, by = W - 130, H - 22
    for i in range(2):
        d.rectangle([bx + i * px, by, bx + (i + 1) * px, by + 8], fill=(30, 30, 30) if i == 0 else (255, 255, 255), outline=(30, 30, 30))
    d.text((bx, by - 18), "2 m", fill=(30, 30, 30), font=font(14))
    sheet.save(out)


if __name__ == "__main__":
    main(sys.argv[1])
