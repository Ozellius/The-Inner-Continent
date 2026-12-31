"""Before/after review pictures, fast: each build makes each world once for all its windows, the
two builds run side by side, and each window comes out as one picture, before on the left and
after on the right, with a title and a scale bar.

    py tools/parity/compare.py <world code> <x,y,km[,title]> ... [--before=<exe>] [--after=<exe>]
    py tools/parity/compare.py --item=<review item> [--before=<exe>] [--after=<exe>]

(x, y) is the window's top-left corner, km its side (whole km). Without --before, one picture per
window from --after (or target/release). --item reads the windows saved for a review item in
tools/parity/review_windows.tsv (item, world code, x, y, km, title). --draft renders at half size
(450 px) for a quick look. --before-bakes=<dir> and --after-bakes=<dir>: folders of kept bakes
(target/bakes), each made by its own build, so no world is built again. --day=<day of the year> (196 by default). --out=<dir> (default
target/parity/compare). Needs Pillow (review only, not part of the game).
"""
import os
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
PARITY = ROOT / "target" / "parity"
OPT = dict((a[2:].split("=", 1) + ["1"])[:2] for a in sys.argv[1:] if a.startswith("--"))
ARGS = [a for a in sys.argv[1:] if not a.startswith("--")]
DEFAULT_EXE = str(ROOT / "target/release" / ("worldgen.exe" if sys.platform == "win32" else "worldgen"))
OUT = Path(OPT.get("out", PARITY / "compare"))
PX = 450 if "draft" in OPT else 900
DAY = OPT.get("day", "196")


def font(n):
    for name in ("arialbd.ttf", "DejaVuSans-Bold.ttf"):
        try:
            return ImageFont.truetype(name, n)
        except OSError:
            pass
    return ImageFont.load_default()


def windows():
    """[(code, x, y, km, title)] from the command line or the saved review windows."""
    if "item" in OPT:
        rows = []
        tsv = ROOT / "tools/parity/review_windows.tsv"
        for line in tsv.read_text(encoding="utf-8").splitlines():
            if not line.strip() or line.startswith("#"):
                continue
            item, code, x, y, km, *title = line.split("\t")
            if item == OPT["item"]:
                rows.append((code, int(x), int(y), int(km), title[0] if title else f"{item} {x} {y}"))
        if not rows:
            sys.exit(f"no windows saved for {OPT['item']} in {tsv}")
        return rows
    code, rows = ARGS[0], []
    for w in ARGS[1:]:
        p = w.split(",", 3)
        rows.append((code, int(p[0]), int(p[1]), int(p[2]), p[3] if len(p) > 3 else f"{p[0]} {p[1]}"))
    return rows


def build(label, exe, rows):
    """Writes every window's tiles with one world build per code (worldgen tiles-batch), or from
    the kept bakes."""
    bakes = OPT.get(f"{label}-bakes")
    if bakes:
        for code, x, y, km, _ in rows:
            d = PARITY / f"cmp_{label}_{code}_{x}_{y}_{km}"
            shutil.rmtree(d, ignore_errors=True)
            subprocess.run([exe, "tiles", code, str(d), str(x), str(y), str(km)], check=True, cwd=ROOT,
                           env=dict(os.environ, DETAIL="1", BAKE=str(Path(bakes) / code)),
                           stdout=subprocess.DEVNULL)
        return
    by_code = {}
    for code, x, y, km, _ in rows:
        by_code.setdefault(code, []).append((x, y, km))
    for code, wins in by_code.items():
        lines = []
        for x, y, km in wins:
            d = PARITY / f"cmp_{label}_{code}_{x}_{y}_{km}"
            shutil.rmtree(d, ignore_errors=True)
            lines.append(f"{d} {x} {y} {km}")
        lst = PARITY / f"cmp_{label}_{code}.txt"
        lst.write_text("\n".join(lines) + "\n", encoding="utf-8")
        subprocess.run([exe, "tiles-batch", code, str(lst)], check=True,
                       env=dict(os.environ, DETAIL="1"), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        lst.unlink()


def draw(label, exe, row):
    """The detail map of one window from its written tiles."""
    code, x, y, km, _ = row
    d = PARITY / f"cmp_{label}_{code}_{x}_{y}_{km}"
    png = PARITY / f"cmp_{label}_{code}_{x}_{y}_{km}.png"
    env = dict(os.environ, DETAIL="1", WORLDGEN_EXE=exe, TILES_DIR=str(d), TILES_OUT=str(png))
    subprocess.run(["node", "tools/parity/tiles.mjs", code, str(x), str(y), str(km), f"--px={PX}", f"--day={DAY}"],
                   cwd=ROOT, env=env, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    pic = Image.open(png).convert("RGB")
    png.unlink()
    shutil.rmtree(d, ignore_errors=True)
    return pic


def bar(dr, x, y, w_px, km, f):
    target = km / 4
    step = min([0.1, 0.2, 0.25, 0.5, 1, 2, 5, 10], key=lambda s: abs(s - target))
    px = step / km * w_px
    for q in range(4):
        dr.rectangle([x + q * px / 4, y, x + (q + 1) * px / 4, y + 8],
                     fill=(0, 0, 0) if q % 2 == 0 else (255, 255, 255), outline=(0, 0, 0))
    label = f"{step * 1000:g} m" if step < 1 else f"{step:g} km"
    dr.text((x, y - 18), label, fill=(0, 0, 0), font=f)


def sheet(row, pics, labels):
    code, x, y, km, title = row
    gap, top, foot = 8, 30, 34
    w = PX * len(pics) + gap * (len(pics) - 1)
    img = Image.new("RGB", (w, top + PX + foot), "white")
    dr = ImageDraw.Draw(img)
    f, fs = font(16 if PX > 500 else 12), font(13 if PX > 500 else 10)
    for q, (pic, lab) in enumerate(zip(pics, labels)):
        img.paste(pic, (q * (PX + gap), top))
        if lab:
            dr.text((q * (PX + gap) + 4, 6), lab, fill=(0, 0, 0), font=f)
    dr.text((4, top + PX + 8), f"{title}  ({km} km)", fill=(0, 0, 0), font=fs)
    bar(dr, w - PX * 0.3, top + PX + 22, PX, km, fs)
    short = "_".join(code.split("_")[:7])
    out = OUT / f"{short}_{x}_{y}_{km}.png"
    img.save(out)
    return out


def main():
    rows = windows()
    OUT.mkdir(parents=True, exist_ok=True)
    builds = [("after", OPT.get("after", DEFAULT_EXE))]
    if "before" in OPT:
        builds.insert(0, ("before", OPT["before"]))
    with ThreadPoolExecutor(len(builds)) as ex:
        list(ex.map(lambda b: build(b[0], b[1], rows), builds))
    jobs = [(lab, exe, row) for row in rows for lab, exe in builds]
    with ThreadPoolExecutor(min(4, os.cpu_count() or 2)) as ex:
        pics = list(ex.map(lambda j: draw(*j), jobs))
    labels = ["before", "after"] if len(builds) == 2 else [""]
    for q, row in enumerate(rows):
        print(sheet(row, pics[q * len(builds):(q + 1) * len(builds)], labels))


if __name__ == "__main__":
    main()
