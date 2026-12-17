"""Review sheets with a scale bar: one place of a world at several scales.

    py tools/parity/review.py <world code> <x km> <y km> [--sizes=40,12,4] [--exe=...] [--out=dir]
    py tools/parity/review.py <world code> --world [--rock]     (the whole map)
    py tools/parity/review.py --bar <picture.png> <km across> <title>   (scale bar on a picture)

(x, y) is the centre. Sizes over 16 km are drawn from the 100 m pass, the others from the 20 m
tiles. Heights as tints, light from the north-west, contour lines, water, summit heights, a red
frame around the next closer view. Needs numpy and Pillow (review only, not part of the game).
"""
import json
import os
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
OPT = dict((a[2:].split("=", 1) + ["1"])[:2] for a in sys.argv[1:] if a.startswith("--"))
ARGS = [a for a in sys.argv[1:] if not a.startswith("--")]
EXE = OPT.get("exe", str(ROOT / "target/release" / ("worldgen.exe" if sys.platform == "win32" else "worldgen")))
OUT = Path(OPT.get("out", ROOT / "target/parity/review"))
TAG = OPT.get("tag", "r")
PX = 900
RAMP = [(0, (150, 190, 140)), (0.25, (205, 214, 160)), (0.5, (240, 226, 178)), (0.9, (232, 196, 138)),
        (1.4, (208, 150, 98)), (1.9, (176, 110, 72)), (2.4, (142, 84, 64)), (3.0, (170, 150, 145)), (3.6, (235, 235, 238))]
ROCK = [(226, 150, 150), (150, 190, 226), (232, 222, 160), (150, 130, 130)]
ROCK_KEY = "pink crystalline, blue limestone, yellow soft"


def font(n):
    for f in ("arialbd.ttf", "DejaVuSans-Bold.ttf"):
        try:
            return ImageFont.truetype(f, n)
        except OSError:
            pass
    return ImageFont.load_default()


def bar(im, km, title):
    """Adds a white strip under the picture: title, scale bar, north arrow."""
    w, h = im.size
    out = Image.new("RGB", (w, h + 46), "white")
    out.paste(im, (0, 0))
    d = ImageDraw.Draw(out)
    d.text((10, h + 14), title, fill="black", font=font(16))
    step = next(s for s in (50, 20, 10, 5, 2, 1, 0.5, 0.2, 0.1) if s <= km / 4)
    n = step / km * w
    x0, y = w - n - 60, h + 38
    for q in range(4):
        d.rectangle([x0 + n * q / 4, y - 7, x0 + n * (q + 1) / 4, y], fill="black" if q % 2 == 0 else "white", outline="black")
    lab = f"{step:g} km" if step >= 1 else f"{step * 1000:g} m"
    d.text((x0 + n / 2, y - 28), lab, fill="black", font=font(17), anchor="mt")
    d.polygon([(w - 24, h + 8), (w - 32, h + 34), (w - 24, h + 28), (w - 16, h + 34)], fill="black")
    return out


def up(a):
    return np.asarray(Image.fromarray(np.ascontiguousarray(a, np.float32)).resize((PX, PX), Image.Resampling.BICUBIC))


def topo(E, km, water, frame=None, title="", step=None, rivers=(), rock=None):
    """E: heights (km) of a square `km` across; water: 0 land, 1 river, 2 lake, 3 sea, 4 glacier."""
    H = up(E)
    if rock is None:
        rgb = np.stack([np.interp(H, [r[0] for r in RAMP], [r[1][c] for r in RAMP]) for c in range(3)], -1)
    else:
        c = np.array(ROCK, np.uint8)[np.minimum(rock, 3)]
        rgb = np.asarray(Image.fromarray(c).resize((PX, PX), Image.Resampling.NEAREST)).astype(float)
    gy, gx = np.gradient(H, km / PX)
    sh = np.clip((0.5 * gx + 0.5 * gy + 0.7071) / np.sqrt(gx * gx + gy * gy + 1) / 0.7071, 0.3, 1.35)
    rgb = rgb * sh[..., None]
    if step:
        for s, a in ((step, 0.2), (step * 5, 0.45)):
            b = np.floor(H * 1000 / s)
            edge = np.zeros(b.shape, bool)
            edge[1:, :] |= b[1:, :] != b[:-1, :]
            edge[:, 1:] |= b[:, 1:] != b[:, :-1]
            rgb[edge] = rgb[edge] * (1 - a) + np.array([110, 60, 25]) * a
    w = np.asarray(Image.fromarray(np.ascontiguousarray(water)).resize((PX, PX), Image.Resampling.NEAREST))
    for v, c in ((1, (70, 130, 205)), (2, (120, 190, 230)), (3, (90, 140, 190))):
        rgb[w == v] = c
    rgb[w == 4] = np.array([232, 243, 250]) * sh[w == 4, None]
    im = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8))
    d = ImageDraw.Draw(im)
    f = PX / km
    for r in rivers:
        for a, b in zip(r, r[1:]):
            if not a[3]:
                d.line([a[0] * f, a[1] * f, b[0] * f, b[1] * f], fill=(70, 130, 205), width=max(1, round(a[2] / 1000 * f)))
    # summit heights: the highest point of each square of the picture, where it is a summit
    s = PX // 5
    for j in range(5):
        for i in range(5):
            t = H[j * s:(j + 1) * s, i * s:(i + 1) * s]
            q = np.unravel_index(t.argmax(), t.shape)
            y, x, R = q[0] + j * s, q[1] + i * s, s // 3
            around = H[max(0, y - R):y + R, max(0, x - R):x + R]
            if H[y, x] < around.max() or H[y, x] - around.min() < 0.03 or w[y, x] in (1, 2, 3) or not (20 < x < PX - 50 and 15 < y < PX - 15):
                continue
            d.polygon([(x, y - 5), (x - 4, y + 3), (x + 4, y + 3)], fill="black")
            d.text((x + 6, y - 8), f"{H[y, x] * 1000:.0f}", fill="black", font=font(14), stroke_width=2, stroke_fill="white")
    if frame:
        d.rectangle([v * f for v in frame], outline=(220, 20, 20), width=3)
    return bar(im, km, title)


def world_dump(code):
    d = OUT / f"g_{TAG}"
    subprocess.run([EXE, "global", code, str(d)], check=True, stdout=subprocess.DEVNULL)
    n = json.loads((d / "meta.json").read_text())["n"]
    g = {k: np.fromfile(d / f"{k}.f32", np.float32).reshape(n, n) for k in ("e", "area")}
    g |= {k: np.fromfile(d / f"{k}.u8", np.uint8).reshape(n, n) for k in ("sea", "lake", "lith")}
    return g, n


def world_water(g, big):
    return np.where(g["sea"] > 0, 3, np.where(g["lake"] > 0, 2, np.where(g["area"] >= big, 1, 0))).astype(np.uint8)


def tiles(code, x0, y0, n):
    d = OUT / f"t_{TAG}"
    subprocess.run([EXE, "tiles", code, str(d), str(x0), str(y0), str(n)], check=True, stdout=subprocess.DEVNULL,
                   stderr=subprocess.DEVNULL, env=os.environ | {"DETAIL": "1"})
    N = json.loads((d / "meta.json").read_text())["n"]
    E = np.fromfile(d / "e.f32", np.float32).reshape(N, N)
    W = np.fromfile(d / "water.u8", np.uint8).reshape(N, N)
    riv = json.loads((d / "rivers.json").read_text())
    ice = np.isin(np.fromfile(d / "ground.u8", np.uint8).reshape(N, N), (14, 15))
    return E, np.where(W == 4, 3, np.where((W == 3) | (W >= 6), 2, np.where(ice, 4, 0))).astype(np.uint8), riv


def main():
    if "bar" in OPT:
        bar(Image.open(ARGS[0]).convert("RGB"), float(ARGS[1]), ARGS[2]).save(ARGS[0])
        return
    OUT.mkdir(parents=True, exist_ok=True)
    code = ARGS[0]
    sizes = [int(s) for s in OPT.get("sizes", "40,12,4").split(",")]
    g, n = world_dump(code) if "world" in OPT or max(sizes) > 16 else (None, 1000)
    if "world" in OPT:
        rock = g["lith"] if "rock" in OPT else None
        t = "Whole map" + (f": {ROCK_KEY}" if "rock" in OPT else "")
        topo(g["e"], n / 10, world_water(g, 30), title=t, rock=rock).save(OUT / f"{TAG}_world.png")
        return
    cx, cy = float(ARGS[1]), float(ARGS[2])
    org = lambda s: tuple(round(min(max(c - s / 2, 0), n / 10 - s)) for c in (cx, cy))
    for a, s in enumerate(sizes):
        x0, y0 = org(s)
        fr = None
        if a + 1 < len(sizes):
            s2 = sizes[a + 1]
            x2, y2 = org(s2)
            fr = [x2 - x0, y2 - y0, x2 - x0 + s2, y2 - y0 + s2]
        t = f"{s} km across, from km {x0}, {y0}"
        if s > 16:
            c = {k: v[y0 * 10:(y0 + s) * 10, x0 * 10:(x0 + s) * 10] for k, v in g.items()}
            w = world_water(c, 3 if s <= 30 else 8)
            im = topo(c["e"], s, w, fr, t + " (100 m map)", step=100)
            if "rock" in OPT:
                topo(c["e"], s, w, fr, t + f": {ROCK_KEY}", rock=c["lith"]).save(OUT / f"{TAG}_{s}rock.png")
        else:
            E, W, riv = tiles(code, x0, y0, s)
            st = 20 if s <= 6 else 40
            im = topo(E, s, W, fr, f"{t}, contours {st} m", step=st, rivers=riv)
        im.save(OUT / f"{TAG}_{s}.png")


main()
