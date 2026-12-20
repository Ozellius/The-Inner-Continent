"""Parity of the Rust map drawing (core/src/mapdraw, `worldgen draw`) with the JavaScript review
drawing (tiles.mjs + cover_draw.mjs) at 1 m per pixel: the same tiles drawn by both, compared
pixel by pixel, with the time each took.

    py tools/parity/draw_parity.py <windows.txt> <out dir> [--km=2] [--fast]

windows.txt: lines "<world code> <x0 km> <y0 km> [label]". Needs the bakes (target/bakes/<code>)
and the land index (target/index/<code>.json). --fast draws the Rust side without the
JavaScript's order-dependent season cache (the speed version), so small differences in forest
tints are expected there. Writes <out dir>/<label>_js.png, _rs.png, _diff.png (differing pixels
in red over a faded copy) and prints, per window, the share of pixels that differ and the largest
difference.
"""
import subprocess
import sys
import time
from collections import defaultdict
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
EXE = str(ROOT / "target/release" / ("worldgen.exe" if sys.platform == "win32" else "worldgen"))
args = [a for a in sys.argv[1:] if not a.startswith("--")]
OPT = dict((a[2:].split("=", 1) + ["1"])[:2] for a in sys.argv[1:] if a.startswith("--"))
KM = int(OPT.get("km", 2))
out = Path(args[1])
out.mkdir(parents=True, exist_ok=True)
wins = defaultdict(list)
for line in Path(args[0]).read_text().splitlines():
    p = line.split()
    if len(p) >= 3:
        wins[p[0]].append((int(p[1]), int(p[2]), p[3] if len(p) > 3 else f"{p[1]}_{p[2]}"))

rows = []
for code, ws in wins.items():
    lst = out / f"list_{code}.txt"
    lst.write_text("\n".join(f"{out / ('t_' + lab)} {x} {y} {KM}" for x, y, lab in ws))
    env = {**__import__("os").environ, "BAKE": str(ROOT / "target/bakes" / code)}
    subprocess.run([EXE, "tiles-batch", code, str(lst)], check=True, env=env, stderr=subprocess.DEVNULL)
    lst.unlink()
    idx = ROOT / "target/index" / f"{code}.json"
    for x, y, lab in ws:
        d = out / f"t_{lab}"
        js, rs = out / f"{lab}_js.png", out / f"{lab}_rs.png"
        env2 = {**__import__("os").environ, "GEO_INDEX": str(idx), "TILES_DIR": str(d), "TILES_OUT": str(js)}
        t = time.time()
        subprocess.run(["node", str(ROOT / "tools/parity/tiles.mjs"), code, str(x), str(y), str(KM), "--mpp=1", "--symbols=ground"],
                       check=True, env=env2, stdout=subprocess.DEVNULL)
        tj = time.time() - t
        t = time.time()
        extra = [] if "fast" in OPT else ["--exact"]
        subprocess.run([EXE, "draw", str(d), str(rs), f"--index={idx}", *extra], check=True, stderr=subprocess.DEVNULL)
        tr = time.time() - t
        a = np.asarray(Image.open(js).convert("RGB")).astype(int)
        b = np.asarray(Image.open(rs).convert("RGB")).astype(int)
        diff = np.abs(a - b).max(axis=2)
        bad = diff > 0
        vis = (a * 0.35 + 165).astype(np.uint8)
        vis[bad] = (230, 30, 30)
        Image.fromarray(vis).save(out / f"{lab}_diff.png")
        share = bad.mean() * 100
        rows.append((lab, share, int(diff.max()), int((diff > 8).sum()), tj, tr))
        print(f"{lab:28s} differ {share:7.4f}% of pixels (max {diff.max():3d}, over 8: {(diff > 8).sum():6d})  js {tj:6.1f} s  rust {tr:5.2f} s", flush=True)
        for f in d.iterdir():
            f.unlink()
        d.rmdir()
tj = sum(r[4] for r in rows)
tr = sum(r[5] for r in rows)
print(f"all: js {tj:.1f} s, rust {tr:.1f} s ({tj / max(tr, 1e-9):.1f}x)")
