"""Prepares the test worlds for the sandbox's world picker (M2, early part).

    py tools/sandbox/build.py [--worlds=tools/sandbox/worlds.txt] [--index=target/index]

For each `code|label` line whose land index exists (`worldgen index`, see the DEV_GUIDE), writes
target/sandbox/<code>/: world.json (code, label, size), overview.jpg (the 100 m pass as a
shaded topo, one pixel per 100 m cell), index.json (a copy of the land index) and, from G8,
seasons.json (the rain seasons and their reasons). The shell
reads that folder; nothing here is part of the game. Needs the release worldgen (WORLDGEN_EXE),
numpy and Pillow.
"""
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
OPT = dict((a[2:].split("=", 1) + ["1"])[:2] for a in sys.argv[1:] if a.startswith("--"))
EXE = os.environ.get("WORLDGEN_EXE", str(ROOT / "target/release" / ("worldgen.exe" if sys.platform == "win32" else "worldgen")))
OUT = ROOT / "target/sandbox"
# height tints (km), as tools/parity/review.py
RAMP = [(0, (150, 190, 140)), (0.25, (205, 214, 160)), (0.5, (240, 226, 178)), (0.9, (232, 196, 138)),
        (1.4, (208, 150, 98)), (1.9, (176, 110, 72)), (2.4, (142, 84, 64)), (3.0, (170, 150, 145)), (3.6, (235, 235, 238))]


def overview(code, tmp):
    """The 100 m pass as a shaded topo: tints, light from the north-west, sea, lakes, big rivers."""
    subprocess.run([EXE, "global", code, str(tmp)], check=True, cwd=ROOT, stdout=subprocess.DEVNULL)
    n = json.loads((tmp / "meta.json").read_text())["n"]
    e = np.fromfile(tmp / "e.f32", np.float32).reshape(n, n).astype(float)
    area = np.fromfile(tmp / "area.f32", np.float32).reshape(n, n)
    sea = np.fromfile(tmp / "sea.u8", np.uint8).reshape(n, n)
    lake = np.fromfile(tmp / "lake.u8", np.uint8).reshape(n, n)
    rgb = np.stack([np.interp(e, [r[0] for r in RAMP], [r[1][c] for r in RAMP]) for c in range(3)], -1)
    gy, gx = np.gradient(e, 0.1)
    shade = np.clip((0.5 * gx + 0.5 * gy + 0.7071) / np.sqrt(gx * gx + gy * gy + 1) / 0.7071, 0.3, 1.35)
    rgb *= shade[..., None]
    rgb[area >= 30] = (70, 130, 205)
    rgb[lake > 0] = (120, 190, 230)
    rgb[sea > 0] = (90, 140, 190)
    return Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8)), n / 10


def main():
    worlds = Path(OPT.get("worlds", ROOT / "tools/sandbox/worlds.txt"))
    idx = Path(OPT.get("index", ROOT / "target/index"))
    OUT.mkdir(parents=True, exist_ok=True)
    for ln in worlds.read_text(encoding="utf-8").splitlines():
        if "|" not in ln or ln.startswith("#"):
            continue
        code, label = (s.strip() for s in ln.split("|", 1))
        ix = idx / f"{code}.json"
        if not ix.exists():
            print(f"{label}: no land index yet, skipped")
            continue
        d = OUT / code
        d.mkdir(exist_ok=True)
        tmp = d / "global"
        im, km = overview(code, tmp)
        shutil.rmtree(tmp, ignore_errors=True)
        im.save(d / "overview.jpg", quality=88)
        shutil.copyfile(ix, d / "index.json")
        subprocess.run([EXE, "seasons", code, str(d / "seasons.json")], check=True, cwd=ROOT, stderr=subprocess.DEVNULL)
        (d / "world.json").write_text(json.dumps({"code": code, "label": label, "km": km}), encoding="utf-8")
        print(f"{label}: {km:g} km")


if __name__ == "__main__":
    main()
