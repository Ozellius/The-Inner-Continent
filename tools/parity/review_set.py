"""Quick-review picture set (TRANSMISSION 345): one picture per entry of a catalogue, each the
20 m detail map with a title, a scale bar and a side panel: the landscape units and the
vegetation in the window (shares), and a small unit map of the whole world locating it.

    py tools/parity/review_set.py <catalogue.tsv> <out dir> [--random=N] [--seed=S] [--only=text]

Catalogue: tab-separated rows `title, world code, x0 km, y0 km, km across` (the window's
corner); `#` starts a comment. `--random=N` adds N windows drawn at random over the worlds of
the catalogue (land only, 3 to 8 km across). Needs the release worldgen, node and Pillow.
"""

import json
import os
import random
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
EXE = os.environ.get(
    "WORLDGEN_EXE", str(ROOT / "target/release" / ("worldgen.exe" if sys.platform == "win32" else "worldgen"))
)
OPT = dict((a[2:].split("=", 1) + ["1"])[:2] for a in sys.argv[1:] if a.startswith("--"))
ARGS = [a for a in sys.argv[1:] if not a.startswith("--")]
PARITY = ROOT / "target/parity"

UNITS = [
    ("plain", (214, 214, 190)),
    ("mountain", (176, 150, 120)),
    ("tower karst", (60, 170, 120)),
    ("karst upland", (150, 190, 220)),
    ("rainforest domes", (40, 120, 50)),
    ("canyon country", (215, 120, 60)),
    ("badlands", (230, 180, 70)),
    ("glacial", (235, 245, 255)),
    ("volcanic", (150, 60, 60)),
    ("cold plain", (170, 140, 200)),
]
VEG = ["bare", "grass", "steppe", "tundra", "scrub", "forest", "rainforest", "reeds", "heath",
       "krummholz", "swamp forest", "mangrove"]
VEG_COL = [(230, 225, 215), (200, 225, 150), (225, 215, 150), (190, 200, 170), (170, 190, 120),
           (110, 170, 90), (40, 120, 50), (150, 200, 190), (190, 150, 170), (90, 120, 80),
           (80, 140, 120), (60, 110, 90)]


def font(n, bold=False):
    for f in (("arialbd.ttf", "DejaVuSans-Bold.ttf") if bold else ("arial.ttf", "DejaVuSans.ttf")):
        try:
            return ImageFont.truetype(f, n)
        except OSError:
            pass
    return ImageFont.load_default()


def world_units(code):
    """The world's 100 m pass (cached): unit grid, sea mask, heights, n, metres per cell."""
    d = PARITY / f"units_{code}"
    if not (d / "unit.u8").exists():
        subprocess.run([EXE, "global", code, str(d)], check=True, stderr=subprocess.DEVNULL)
    meta = json.load(open(d / "meta.json"))
    n, m = meta["n"], meta["m"]
    rd = lambda f, t: np.fromfile(d / f, t).reshape(n, n)
    return rd("unit.u8", np.uint8), rd("sea.u8", np.uint8), rd("e.f32", np.float32), n, m


def locator(code, x0, y0, km, size=220):
    unit, sea, e, n, m = world_units(code)
    pal = np.array([c for _, c in UNITS], np.float32)
    gy, gx = np.gradient(e * 1000.0, m)
    sh = np.clip(0.8 + 0.6 * (-gx * 0.7 + gy * 0.7) / np.sqrt(1 + gx * gx + gy * gy), 0.4, 1.1)
    rgb = pal[np.minimum(unit, len(UNITS) - 1)] * sh[..., None]
    rgb[sea != 0] = (120, 160, 200)
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8)).resize((size, size), Image.Resampling.LANCZOS)
    dr = ImageDraw.Draw(img)
    world_km = n * m / 1000.0
    s = size / world_km
    dr.rectangle([x0 * s - 2, y0 * s - 2, (x0 + km) * s + 2, (y0 + km) * s + 2], outline=(220, 0, 0), width=2)
    return img, unit, sea, m


def batch(rows):
    """Writes every window's tiles, one world build per world code (worldgen tiles-batch), so
    each world's 100 m pass and landforms are built once, not once per picture."""
    by_code = {}
    for _, code, x0, y0, km in rows:
        by_code.setdefault(code, []).append((x0, y0, km))
    for code, wins in by_code.items():
        lines = []
        for x0, y0, km in wins:
            d = PARITY / f"tiles_{code}_{x0}_{y0}_{km}"
            shutil.rmtree(d, ignore_errors=True)
            lines.append(f"{d} {x0} {y0} {km}")
        lst = PARITY / f"batch_{code}.txt"
        lst.write_text("\n".join(lines) + "\n", encoding="utf-8")
        subprocess.run([EXE, "tiles-batch", code, str(lst)], check=True,
                       env=dict(os.environ, DETAIL="1"), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        lst.unlink()


def render(code, x0, y0, km):
    """The detail map (900 px) and the window's vegetation grid (tiles written by `batch`)."""
    tag = f"tiles_{code}_{x0}_{y0}_{km}"
    env = dict(os.environ, DETAIL="1", WORLDGEN_EXE=EXE, TILES_DIR=str(PARITY / tag))
    subprocess.run(["node", "tools/parity/tiles.mjs", code, str(x0), str(y0), str(km), "--px=900", "--day=196"],
                   cwd=ROOT, env=env, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    pic = Image.open(PARITY / f"{tag}.png").convert("RGB")
    d = PARITY / tag
    meta = json.load(open(d / "meta.json"))
    veg = np.fromfile(d / "veg.u8", np.uint8).reshape(meta["n"], meta["n"])
    water = np.fromfile(d / "water.u8", np.uint8).reshape(meta["n"], meta["n"])
    os.remove(PARITY / f"{tag}.png")
    shutil.rmtree(d, ignore_errors=True)
    return pic, veg, water


def bar(dr, x, y, w_px, km, f):
    target = km / 4
    step = min([0.1, 0.2, 0.25, 0.5, 1, 2, 5, 10], key=lambda s: abs(s - target))
    px = step / km * w_px
    for q in range(4):
        dr.rectangle([x + q * px / 4, y, x + (q + 1) * px / 4, y + 8],
                     fill=(0, 0, 0) if q % 2 == 0 else (255, 255, 255), outline=(0, 0, 0))
    label = f"{step * 1000:g} m" if step < 1 else f"{step:g} km"
    dr.text((x, y - 20), label, fill=(0, 0, 0), font=f)


def sheet(title, code, x0, y0, km, out):
    pic, veg, water = render(code, x0, y0, km)
    loc, unit, sea, m = locator(code, x0, y0, km)
    W = pic.width + 300
    H = max(pic.height + 50, 760)
    c = Image.new("RGB", (W, H), "white")
    c.paste(pic, (0, 0))
    dr = ImageDraw.Draw(c)
    ft, f, fs = font(20, True), font(15), font(13)
    dr.text((10, pic.height + 12), title, fill=(0, 0, 0), font=ft)
    bar(dr, pic.width - 260, pic.height + 30, pic.width, km, fs)
    px0 = pic.width + 16
    y = 12
    dr.text((px0, y), code, fill=(60, 60, 60), font=font(10))
    y += 18
    dr.text((px0, y), f"window {x0:g}, {y0:g} km, {km:g} km across", fill=(60, 60, 60), font=fs)
    y += 30
    # units in the window
    i0, j0, w = int(x0 * 1000 / m), int(y0 * 1000 / m), max(1, int(km * 1000 / m))
    u = unit[j0:j0 + w, i0:i0 + w][sea[j0:j0 + w, i0:i0 + w] == 0]
    dr.text((px0, y), "Landscape units", fill=(0, 0, 0), font=font(15, True))
    y += 22
    if u.size:
        cnt = np.bincount(u, minlength=len(UNITS)) / u.size
        for k in np.argsort(-cnt):
            if cnt[k] < 0.02:
                break
            dr.rectangle([px0, y, px0 + 16, y + 14], fill=UNITS[k][1], outline=(0, 0, 0))
            dr.text((px0 + 24, y - 1), f"{UNITS[k][0]}  {cnt[k] * 100:.0f} %", fill=(0, 0, 0), font=f)
            y += 20
    y += 14
    # vegetation in the window (land only)
    land = veg[water == 0] if (water == 0).any() else veg.ravel()
    dr.text((px0, y), "Vegetation", fill=(0, 0, 0), font=font(15, True))
    y += 22
    cnt = np.bincount(land, minlength=len(VEG))[: len(VEG)] / max(1, land.size)
    for k in np.argsort(-cnt):
        if cnt[k] < 0.02:
            break
        dr.rectangle([px0, y, px0 + 16, y + 14], fill=VEG_COL[k], outline=(0, 0, 0))
        dr.text((px0 + 24, y - 1), f"{VEG[k]}  {cnt[k] * 100:.0f} %", fill=(0, 0, 0), font=f)
        y += 20
    y += 18
    dr.text((px0, y), "Where (landscape units)", fill=(0, 0, 0), font=font(15, True))
    c.paste(loc, (px0, y + 22))
    c.save(out)


def main():
    cat, out = Path(ARGS[0]), Path(ARGS[1])
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    for line in cat.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        t, code, x0, y0, km = [s.strip() for s in line.split("\t")]
        rows.append((t, code, float(x0), float(y0), float(km)))
    rnd = random.Random(int(OPT.get("seed", "1")))
    codes = sorted({r[1] for r in rows})
    for q in range(int(OPT.get("random", "0"))):
        code = rnd.choice(codes)
        unit, sea, _, n, m = world_units(code)
        world_km = n * m / 1000.0
        for _ in range(200):
            km = rnd.choice([3, 4, 6, 8])
            x0, y0 = rnd.randint(0, int(world_km - km)), rnd.randint(0, int(world_km - km))
            i0, j0, w = int(x0 * 1000 / m), int(y0 * 1000 / m), int(km * 1000 / m)
            if (sea[j0:j0 + w, i0:i0 + w] == 0).mean() > 0.8:
                break
        rows.append((f"Random case {q + 1}", code, x0, y0, km))
    only = OPT.get("only")
    num = lambda v: int(v) if float(v).is_integer() else v
    rows = [(t, code, num(x0), num(y0), num(km)) for t, code, x0, y0, km in rows]
    todo = [r for r in rows if not only or only.lower() in r[0].lower()]
    batch(todo)
    for q, (t, code, x0, y0, km) in enumerate(rows):
        if only and only.lower() not in t.lower():
            continue
        name = f"{q + 1:02d}_" + "".join(ch if ch.isalnum() else "_" for ch in t.lower()).strip("_")[:40]
        x0i, y0i, kmi = x0, y0, km
        try:
            sheet(t, code, x0i, y0i, kmi, out / f"{name}.png")
            print("ok", name)
        except subprocess.CalledProcessError as e:
            print("failed", name, e)


main()
