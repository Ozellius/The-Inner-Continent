"""Contact sheet of the land index (M1 2d slice 1): numbered places of one kind (16, or --n), each
on its 20 m detail map read from the world's bake, with its number, its reason and a scale bar.
With --pairs each place is drawn twice: the map as drawn, and the map with the ground the place
covers tinted (index written with SITES_ZONES=1) and the circle of its anti-cluster rule.

    py tools/parity/places_sheet.py <kind> <out.png> [--index=target/index] [--bakes=target/bakes]
        [--worlds=worlds.txt] [--seed=1] [--top=4] [--n=16] [--pairs] [--px=560]

Kinds: summit, col, ridge, crag, way, fall, rapid, portage, lake, island. The `--top` places with the
greatest measure come first (from different worlds), the rest are drawn at random over the
worlds. Index files come from `worldgen index`; bakes from `worldgen bake`, one folder per world
code. `--worlds` is an optional `code|label` list for the captions. Needs the release worldgen
(WORLDGEN_EXE), node and Pillow (review only, not part of the game).
"""
import json
import math
import os
import random
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
OPT = dict((a[2:].split("=", 1) + ["1"])[:2] for a in sys.argv[1:] if a.startswith("--"))
ARGS = [a for a in sys.argv[1:] if not a.startswith("--")]
EXE = os.environ.get("WORLDGEN_EXE", str(ROOT / "target/wip/release" / ("worldgen.exe" if sys.platform == "win32" else "worldgen")))
PARITY = ROOT / "target/parity"
PX = int(OPT.get("px", 560))
MEASURE = {"summit": "prominence", "col": "fall", "ridge": "length_km", "cliff": "height", "fall": "height",
           "rapid": "grade", "portage": "length", "crag": "height", "way": "height", "lake": "area_ha", "island": "area_ha"}


def font(n, bold=False):
    for f in (("arialbd.ttf" if bold else "arial.ttf"), "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(f, n)
        except OSError:
            pass
    return ImageFont.load_default()


def window(p):
    """Whole-km window around a place: (x0, y0, km)."""
    xs, ys = [p["x"]], [p["y"]]
    for seg in p.get("line", []):
        xs += [q[0] for q in seg]
        ys += [q[1] for q in seg]
    for r in p.get("zone", []):
        ys.append((r[0] + 0.5) * 0.02)
        xs += [(r[1] + 0.5) * 0.02, (r[2] + 0.5) * 0.02]
    ext = max(max(xs) - min(xs), max(ys) - min(ys))
    base = {"summit": 2, "col": 2, "lake": 2, "ridge": 2}.get(p["kind"], 1)
    if p["kind"] == "lake":
        ext = max(ext, 2.2 * math.sqrt(p["m"]["area_ha"] / 100 / math.pi))
    km = min(8, max(base, math.ceil(ext + 0.6)))
    cx, cy = (max(xs) + min(xs)) / 2, (max(ys) + min(ys)) / 2
    return max(0, round(cx - km / 2)), max(0, round(cy - km / 2)), km


def bar(dr, x, y, w_px, km, f):
    target = km / 4
    step = min([0.1, 0.2, 0.25, 0.5, 1, 2, 5], key=lambda s: abs(s - target))
    px = step / km * w_px
    dr.rectangle([x - 4, y - 22, x + px + 6, y + 12], fill=(255, 255, 255))
    for q in range(4):
        dr.rectangle([x + q * px / 4, y, x + (q + 1) * px / 4, y + 8],
                     fill=(0, 0, 0) if q % 2 == 0 else (255, 255, 255), outline=(0, 0, 0))
    dr.text((x, y - 20), f"{step * 1000:g} m" if step < 1 else f"{step:g} km", fill=(0, 0, 0), font=f)


def main():
    kind, out = ARGS[0], Path(ARGS[1])
    idx_dir, bakes = Path(OPT.get("index", ROOT / "target/index")), Path(OPT.get("bakes", ROOT / "target/bakes"))
    labels = {}
    if "worlds" in OPT:
        for ln in Path(OPT["worlds"]).read_text(encoding="utf-8").splitlines():
            if "|" in ln:
                c, lb = ln.split("|", 1)
                labels[c.strip()] = lb.strip()
    pool = []
    for f in sorted(idx_dir.glob("*.json")):
        ix = json.loads(f.read_text(encoding="utf-8"))
        pool += [(ix["code"], p) for p in ix["places"] if p["kind"] == kind]
    if not pool:
        sys.exit(f"no {kind} in {idx_dir}")
    key = MEASURE[kind]
    ranked = sorted(pool, key=lambda cp: (-cp[1]["m"].get(key, 0), cp[0], cp[1]["id"]))
    picked, worlds = [], set()
    for c, p in ranked:
        if len(picked) >= int(OPT.get("top", 4)):
            break
        if c not in worlds:
            picked.append((c, p, "top"))
            worlds.add(c)
    rng = random.Random(int(OPT.get("seed", 1)))
    rest = [cp for cp in pool if all(cp[1] is not q[1] for q in picked)]
    rng.shuffle(rest)
    total = int(OPT.get("n", 16))
    # at random, from worlds not shown yet while there are some
    for c, p in sorted(rest, key=lambda cp: cp[0] in worlds):
        if len(picked) >= total:
            break
        picked.append((c, p, "random"))
        worlds.add(c)
    # tiles of every window, one run per world (the bake read once per window)
    by_code = {}
    for i, (c, p, _) in enumerate(picked):
        by_code.setdefault(c, []).append((i, window(p)))
    dirs = {}
    for c, wins in by_code.items():
        lines = []
        for i, (x0, y0, km) in wins:
            d = PARITY / f"place_{kind}_{i}"
            shutil.rmtree(d, ignore_errors=True)
            dirs[i] = (d, x0, y0, km)
            lines.append(f"{d} {x0} {y0} {km}")
        lst = PARITY / f"places_{c}.txt"
        PARITY.mkdir(parents=True, exist_ok=True)
        lst.write_text("\n".join(lines) + "\n", encoding="utf-8")
        subprocess.run([EXE, "tiles-batch", c, str(lst)], check=True, cwd=ROOT,
                       env=dict(os.environ, DETAIL="1"), stdout=subprocess.DEVNULL)
        lst.unlink()
    pairs = "pairs" in OPT
    cols = 2 if pairs else 4
    CW, CH = PX, PX + 74
    rows = len(picked) if pairs else math.ceil(len(picked) / 4)
    sheet = Image.new("RGB", (cols * CW + (cols + 1) * 8, rows * CH + (rows + 1) * 8 + 40), "white")
    dr0 = ImageDraw.Draw(sheet)
    dr0.text((10, 8), f"Land index: {kind} ({len(pool)} over {len({c for c, _ in pool})} worlds); "
             f"1-{min(int(OPT.get('top', 4)), len(picked))} the greatest {key}, the rest at random"
             + ("; left as drawn, right with its ground tinted and its anti-cluster circle" if pairs else ""),
             fill=(0, 0, 0), font=font(18, True))
    for i, (c, p, why) in enumerate(picked):
        d, x0, y0, km = dirs[i]
        png = PARITY / f"place_{kind}_{i}.png"
        subprocess.run(["node", "tools/parity/tiles.mjs", c, str(x0), str(y0), str(km), f"--px={PX}", "--day=196"],
                       cwd=ROOT, env=dict(os.environ, WORLDGEN_EXE=EXE, TILES_DIR=str(d), TILES_OUT=str(png)),
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        pic = Image.open(png).convert("RGB").resize((PX, PX))
        png.unlink()
        shutil.rmtree(d, ignore_errors=True)
        s = PX / km
        to = lambda q: ((q[0] - x0) * s, (q[1] - y0) * s)
        px, py = to((p["x"], p["y"]))
        plain = pic.copy()
        if pairs:
            # the ground it covers, tinted; its lines thick; its anti-cluster circle
            tint = Image.new("RGBA", pic.size, (0, 0, 0, 0))
            dt = ImageDraw.Draw(tint)
            c2 = 0.02 * s
            for r in p.get("zone", []):
                dt.rectangle([(r[1] * 0.02 - x0) * s, (r[0] * 0.02 - y0) * s,
                              ((r[2] + 1) * 0.02 - x0) * s, ((r[0] + 1) * 0.02 - y0) * s], fill=(230, 0, 170, 110))
            for seg in p.get("line", []):
                pts = [to(q) for q in seg]
                if len(pts) >= 2:
                    dt.line(pts, fill=(230, 0, 170, 150), width=max(6, int(c2 * 2)))
            rad = p["m"].get("cluster_m", 0) / 1000 * s
            if rad > 0:
                dt.ellipse([px - rad, py - rad, px + rad, py + rad], outline=(255, 140, 0, 255), width=3)
            pic = Image.alpha_composite(pic.convert("RGBA"), tint).convert("RGB")
        dr = ImageDraw.Draw(pic)
        if not pairs:
            for seg in p.get("line", []):
                pts = [to(q) for q in seg]
                if len(pts) >= 2:
                    dr.line(pts, fill=(220, 0, 160), width=3)
        dr.ellipse([px - 9, py - 9, px + 9, py + 9], outline=(220, 0, 160), width=3)
        shots = [plain, pic] if pairs else [pic]
        for j, im in enumerate(shots):
            d2 = ImageDraw.Draw(im)
            if j == 0 and pairs:
                d2.ellipse([px - 12, py - 12, px + 12, py + 12], outline=(0, 0, 0), width=1)
            d2.rectangle([4, 4, 40, 32], fill=(255, 255, 255), outline=(0, 0, 0))
            d2.text((10, 6), str(i + 1), fill=(0, 0, 0), font=font(20, True))
            bar(d2, PX - 170, PX - 16, PX, km, font(13))
            if pairs:
                ox, oy = 8 + j * (CW + 8), 48 + i * (CH + 8)
            else:
                ox, oy = 8 + (i % 4) * (CW + 8), 48 + (i // 4) * (CH + 8)
            sheet.paste(im, (ox, oy))
        ox = 8
        cap = f"{i + 1}. {labels.get(c, c[:28])}, at {p['x']:.1f}, {p['y']:.1f} km, {p['z']:.0f} m, {p.get('biome', '')} ({why})"
        dr0.text((ox, oy + PX + 4), cap, fill=(0, 0, 0), font=font(14, True))
        words, line, yy = p["why"].split(), "", oy + PX + 24
        for w in words:
            if dr0.textlength(line + " " + w, font=font(14)) > (2 * CW + 4 if pairs else CW - 4):
                dr0.text((ox, yy), line, fill=(40, 40, 40), font=font(14))
                line, yy = w, yy + 18
            else:
                line = (line + " " + w).strip()
        dr0.text((ox, yy), line, fill=(40, 40, 40), font=font(14))
    out.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out)
    print(out)


if __name__ == "__main__":
    main()
