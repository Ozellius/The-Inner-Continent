"""Camp close-up art (design AD1a, user 20 Dec; kept for reuse): a conifer seen from above,
built from stacked noisy layers. A first test, drawn on a pink debug background; the method is
meant to carry over to the other trees, plants and ground of the camp view.

Each layer: a roughly round blob with branch-tip lobes and a noisy edge, holes in it, its own
circular gradient (darker centre, lighter edge), lit a little from the north-west, translucent;
each layer smaller and shifted in colour (lower: darker, bluer; upper: lighter, yellower);
thin gaps run outward between the branches, and a needle fringe of sharp tips rings every
layer. The tree casts a soft shadow to the south-east (the map's light is from the north-west).
2 cm per pixel. Needs numpy, scipy and Pillow (review tools only, not part of the game).

    py tools/art/conifer.py <out.png>

writes a sheet: four trees (crowns 5, 4, 6, 3 m), tree 1 layer by layer, and a close look at
an edge. `tree(seed, layers, crown_m)` returns one tree and its layers, for reuse.
"""
import sys

import numpy as np
from scipy.ndimage import map_coordinates
from PIL import Image, ImageDraw, ImageFont

CM_PX = 2.0  # cm per pixel
PINK = (255, 190, 215)
SIZE = 400  # px per tree cell (8 m)


def noise(n, scale, rng):
    """Value noise on an n x n grid, features about `scale` px, 0..1."""
    g = max(2, int(n / scale) + 2)
    a = rng.random((g, g)).astype(np.float32)
    im = Image.fromarray((a * 255).astype(np.uint8)).resize((n * g // (g - 1), n * g // (g - 1)), Image.Resampling.BICUBIC)
    return np.asarray(im, np.float32)[:n, :n] / 255.0


def fbm(n, scale, rng, oct=3):
    t, amp, tot = 0.0, 1.0, 0.0
    for k in range(oct):
        t = t + amp * noise(n, scale / 2**k, rng)
        tot += amp
        amp *= 0.5
    return t / tot


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def tree(seed, layers=5, crown_m=5.0):
    rng = np.random.default_rng(seed)
    n = SIZE
    y, x = np.mgrid[0:n, 0:n].astype(np.float32)
    cx = cy = n / 2
    dx, dy = x - cx, y - cy
    r = np.hypot(dx, dy)
    th = np.arctan2(dy, dx)
    R = crown_m * 100 / CM_PX / 2  # crown radius, px
    out = np.zeros((n, n, 3), np.float32) + np.array(PINK, np.float32)
    # the shadow on the ground: the crown's shape pushed south-east, soft
    sh = smooth(R * 1.05, R * 0.6, np.hypot(dx - R * 0.35, dy - R * 0.35))
    out *= (1 - 0.35 * sh)[..., None]
    debug = []
    # colours from the lowest to the highest layer
    c_lo = np.array([28, 62, 48], np.float32)
    c_hi = np.array([96, 140, 70], np.float32)
    nl = layers
    for k in range(nl):
        f = k / (nl - 1)
        rk = R * (1.0 - 0.78 * f)
        # branch tips: lobes round the edge, their number and phase per layer
        nb = int(rng.integers(9, 15)) - k
        ph = rng.random() * 6.28
        lobes = np.abs(np.cos(nb * (th + ph) / 2)) ** 3
        edge_n = fbm(n, 22, rng)
        redge = rk * (0.82 + 0.22 * lobes + 0.28 * (edge_n - 0.5))
        # the needle fringe: sharp spikes all round the edge, about 4 px (8 cm) apart and up to
        # 8 px (16 cm) out, from noise that changes round the layer only, so each
        # tip points straight out
        nn = max(24, int(2 * np.pi * rk / 4))
        gn = rng.random((nn, 40)).astype(np.float32)
        needle = map_coordinates(gn, [(th + np.pi) / (2 * np.pi) * nn, np.full_like(r, 3.0 * k + 1)], order=1, mode="grid-wrap")
        redge = redge + 14.0 * (needle**3 - 0.25)
        inside = smooth(redge + 1.0, redge - 1.0, r)
        u = np.clip(r / np.maximum(redge, 1), 0, 1.2)
        # holes: thin gaps running outward between the branches (the zero lines of noise
        # stretched along the radius and fine round the tree, wrapping round it), narrow near
        # the trunk, wider towards the edge, broken in places; a few small round holes
        nbr = 40 - 4 * k  # branches round the layer
        g = rng.random((nbr, 12)).astype(np.float32)
        uu = (th + np.pi) / (2 * np.pi) * nbr
        vv = r / max(rk, 1) * 4 + 0.6 * fbm(n, 30, rng)
        radial = map_coordinates(g, [uu, vv], order=3, mode="grid-wrap")
        line = np.abs(radial - 0.5) * 2
        w = (0.05 + 0.13 * u) * smooth(0.3, 0.5, fbm(n, 25, rng))
        gaps = smooth(w + 0.03, w - 0.01, line) * smooth(0.15, 0.35, u)
        dots = smooth(0.22, 0.18, fbm(n, 5, rng)) * smooth(0.4, 0.8, u)
        holes = 1.0 - np.maximum(gaps, dots)
        a = inside * holes * (0.88 - 0.1 * f)
        # colour: the layer's own tone, a circular gradient (darker centre, lighter edge), the
        # light from the north-west, and fine needle grain
        base = c_lo + (c_hi - c_lo) * f
        grad = 0.75 + 0.45 * smooth(0.0, 1.0, u)
        light = 1.0 + 0.18 * np.clip((-dx - dy) / (np.sqrt(2) * np.maximum(r, 1)), -1, 1) * smooth(0, 0.4, u)
        grain = 0.9 + 0.2 * noise(n, 2.5, rng)
        col = base[None, None, :] * (grad * light * grain)[..., None]
        # the layer darkens what is under it a little round its edge (its own shadow)
        under = smooth(redge * 1.08, redge * 0.85, np.hypot(dx - 3, dy - 3)) * 0.12
        out *= (1 - under)[..., None]
        out = out * (1 - a[..., None]) + col * a[..., None]
        lay = np.zeros((n, n, 3), np.float32) + np.array(PINK, np.float32)
        lay = lay * (1 - a[..., None]) + col * a[..., None]
        debug.append(lay)
    # the leader at the very top
    tip = smooth(5, 2, r)
    out = out * (1 - 0.6 * tip[..., None]) + np.array([130, 170, 90], np.float32) * 0.6 * tip[..., None]
    img = Image.fromarray(np.clip(out, 0, 255).astype(np.uint8))
    return img, [Image.fromarray(np.clip(d, 0, 255).astype(np.uint8)) for d in debug]


def font(n):
    for name in ("arialbd.ttf", "DejaVuSans-Bold.ttf"):
        try:
            return ImageFont.truetype(name, n)
        except OSError:
            pass
    return ImageFont.load_default()


def scale_bar(d, x, y):
    px = 100 / CM_PX  # 1 m
    for i in range(2):
        d.rectangle([x + i * px, y, x + (i + 1) * px, y + 8], fill=(30, 30, 30) if i % 2 == 0 else (255, 255, 255), outline=(30, 30, 30))
    d.text((x, y - 18), "2 m", fill=(30, 30, 30), font=font(14))


def main(out):
    seeds = [3, 17, 42, 99]
    sizes = [5.0, 4.0, 6.0, 3.0]
    trees = [tree(s, crown_m=m) for s, m in zip(seeds, sizes)]
    n = SIZE
    head = 34
    W = n * 4
    H = head + n + head + n // 2 + 40
    sheet = Image.new("RGB", (W, H), PINK)
    d = ImageDraw.Draw(sheet)
    d.text((8, 8), "Conifers from above, stacked noisy layers (debug; 2 cm per pixel; crowns 5, 4, 6, 3 m)", fill=(30, 30, 30), font=font(16))
    for i, (img, _) in enumerate(trees):
        sheet.paste(img, (i * n, head))
    # the layers of the first tree, one by one, at half size, then the result
    y2 = head + n + head
    d.text((8, head + n + 8), "Tree 1 layer by layer (bottom to top), then all together (half size)", fill=(30, 30, 30), font=font(16))
    parts = trees[0][1] + [trees[0][0]]
    for i, p in enumerate(parts):
        sheet.paste(p.resize((n // 2, n // 2), Image.Resampling.LANCZOS), (i * (n // 2) + (i // 3) * 0, y2))
    # a close look at the edge of tree 3, twice as big
    crop = trees[2][0].crop((n // 2 + 90, n // 2 - 50, n // 2 + 190, n // 2 + 50)).resize((n // 2, n // 2), Image.Resampling.NEAREST)
    sheet.paste(crop, (6 * (n // 2) + 20, y2))
    d.text((6 * (n // 2) + 20, y2 - 18), "tree 3, edge, x2", fill=(30, 30, 30), font=font(14))
    scale_bar(d, W - 130, H - 22)
    sheet.save(out)


if __name__ == "__main__":
    main(sys.argv[1])
