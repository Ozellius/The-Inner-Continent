"""Builds a quick-review catalogue for review_set.py (TRANSMISSION 345): one window per landmark,
landscape unit and biome, found on the review worlds.

    py tools/parity/review_find.py <out.tsv> [--seed=S] [--codes=file]

Landmarks come from each world's `worldgen landforms` listing (cached in target/parity/lf_*),
units from the 100 m pass (`worldgen global`, cached), biomes from the climate of the 100 m
pass. A few landmarks have no listing (dunes, coasts, mires): they use fixed review windows.
"""

import json
import os
import random
import re
import subprocess
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
EXE = os.environ.get(
    "WORLDGEN_EXE", str(ROOT / "target/release" / ("worldgen.exe" if sys.platform == "win32" else "worldgen"))
)
PARITY = ROOT / "target/parity"
OPT = dict((a[2:].split("=", 1) + ["1"])[:2] for a in sys.argv[1:] if a.startswith("--"))
ARGS = [a for a in sys.argv[1:] if not a.startswith("--")]

NAMES = {
    "G3_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5": "Temperate 0",
    "G3_S100_R3_T12_P1100_C1_W2_Acollision_D0.6_Y0.5": "Temperate 0 2",
    "G3_S100_R3_T0_P700_C1_W1_Acollision_D0.6_Y0.5": "Cold",
    "G2_S100_R3_T-2_P600_C1_W1_Acollision_D0.6_Y0.5": "Cold G2",
    "G2_S100_R3_T20_P900_C1_W1_Acollision_D0.6_Y0.5": "Warm G2",
    "G2_S100_R3_T25_P200_C1_W3_Acollision_D0.6_Y0.5": "Desert G2",
    "G2_S100_R3_T28_P1800_C1_W1_Acollision_D0.6_Y0.5": "Karst G2",
    "G2_S108_R3_T28_P1100_C1_W1_Astable_D0.6_Y0.5": "Savanna G2",
    "G2_S100_R3_T20_P900_C1_W3_Arift_D0.6_Y0.5": "Volcano G2",
    "G2_S105_R3_T27_P2000_C1_W2_Astable_D0.6_Y0.5": "Mangrove G2",
    "G2_S100_R3_T8_P1800_C1_W1_Acollision_D0.6_Y0.5": "Falls G2",
    "G3_S100_R1_T2_P700_C1_W1_Astable_D0.6_Y0.5": "Flat cold",
    "G3_S100_R1_T10_P900_C1_W1_Astable_D0.6_Y0.5": "Flat temperate",
    "G3_S100_R1_T12_P700_C1_W6_Astable_D0.6_Y0.5": "Flat temperate 2",
    "G3_S100_R1_T25_P2400_C1_W6_Astable_D0.6_Y0.5": "Flat tropical",
    "G3_S100_R1_T7_P900_C1_W1_Astable_D0.6_Y0.5": "Cool flat",
    "G3_S108_R1_T27_P2400_C1_W3_Astable_D0.6_Y0.5": "Hot wet",
}
BY_NAME = {v: k for k, v in NAMES.items()}

# landmark: (listing line pattern with the point as groups x, y, window km)
LISTED = [
    ("Glaciers and horns", r"^horn (?P<x>[\d.]+) (?P<y>[\d.]+)", 5),
    ("Cirque", r"^cirque (?P<x>[\d.]+) (?P<y>[\d.]+)", 3),
    ("Glacier snout and meltwater lake", r"^snout (?P<x>[\d.]+) (?P<y>[\d.]+)", 3),
    ("Ice-polished knobs (roches moutonnees)", r"^roche moutonnee (?P<x>[\d.]+) (?P<y>[\d.]+)", 2),
    ("Braided river", r"^stretch braided gravel floor (?P<x>[\d.]+) (?P<y>[\d.]+)", 4),
    ("Floodplain river", r"^stretch floodplain (?P<x>[\d.]+) (?P<y>[\d.]+)", 6),
    ("Meanders and oxbows", r"^oxbow (?P<x>[\d.]+) (?P<y>[\d.]+)", 3),
    ("Gorge", r"^gorge (?P<x>[\d.]+) (?P<y>[\d.]+)", 3),
    ("Stratovolcano", r"^vent Strato\w* .*at (?P<x>[\d.]+) (?P<y>[\d.]+)", 12),
    ("Caldera", r"^vent Caldera .*at (?P<x>[\d.]+) (?P<y>[\d.]+)", 16),
    ("Cinder cones", r"^vent Cone .*at (?P<x>[\d.]+) (?P<y>[\d.]+)", 4),
    ("Savanna inselberg@Savanna G2", r"^inselberg (?P<x>[\d.]+) (?P<y>[\d.]+)", 4),
    ("Maar", r"^vent Maar .*at (?P<x>[\d.]+) (?P<y>[\d.]+)", 3),
    ("Eroded ring structure", r"^ring structure (?P<x>[\d.]+) (?P<y>[\d.]+)", 10),
    ("Tors and boulder fields", r"^tor (?P<x>[\d.]+) (?P<y>[\d.]+)", 2),
    ("Dikes", r"^dike (?P<x>[\d.]+) (?P<y>[\d.]+)", 3),
    ("Hogbacks", r"^hogback (?P<x>[\d.]+) (?P<y>[\d.]+)", 4),
    ("Rock ridges in the desert@Desert G2", r"^rock ridge (?P<x>[\d.]+) (?P<y>[\d.]+)", 4),
    ("Folded limestone mid-mountains", r"^folded limestone .*squares (?P<x>\d+) (?P<y>\d+)", 8),
    ("Worn crystalline mid-mountains", r"^worn crystalline .*squares (?P<x>\d+) (?P<y>\d+)", 8),
    ("Badlands", r"^badlands .*squares (?P<x>\d+) (?P<y>\d+)", 3),
]
# units: (title, unit code, window km)
UNITS = [
    ("Unit: eroded mountains", 1, 8),
    ("Unit: tower karst", 2, 6),
    ("Unit: karst upland (dolines, dry valleys)", 3, 6),
    ("Unit: rainforest domes", 4, 4),
    ("Unit: canyon country", 5, 8),
    ("Unit: badlands", 6, 4),
    ("Unit: glacial", 7, 8),
    ("Unit: volcanic", 8, 8),
    ("Unit: cold plain (permafrost)", 9, 6),
]
# biomes: (title, worlds, score of (p mm, t °C, e km, relief km), window km)
BIOMES = [
    ("Biome: rainforest", ["Flat tropical", "Mangrove G2", "Karst G2"], lambda p, t, e, r: p / 2400 + t / 28 - 2 * r, 4),
    ("Biome: savanna", ["Savanna G2"], lambda p, t, e, r: -abs(p - 900) / 400 + t / 28 - r, 6),
    ("Biome: hot desert", ["Desert G2"], lambda p, t, e, r: -p / 200 + t / 28 - r, 6),
    ("Biome: dry steppe", ["Desert G2", "Flat temperate 2", "Temperate 0"], lambda p, t, e, r: -abs(p - 350) / 100 - r, 6),
    ("Biome: temperate forest", ["Temperate 0", "Temperate 0 2", "Flat temperate"], lambda p, t, e, r: -abs(p - 1000) / 300 - abs(t - 9) / 3 - r, 4),
    ("Biome: wet cool forest", ["Falls G2"], lambda p, t, e, r: p / 1800 - abs(t - 6) / 3 - r, 4),
    ("Biome: boreal forest", ["Cold", "Cool flat", "Flat cold"], lambda p, t, e, r: -abs(t - 1) / 2 - abs(p - 600) / 300 - r, 4),
    ("Biome: tundra", ["Cold G2", "Cold"], lambda p, t, e, r: -abs(t + 7) / 3 - r, 4),
    ("Biome: treeline and alpine", ["Temperate 0", "Warm G2"], lambda p, t, e, r: -abs(t - 0) / 2 + r, 4),
]
# landmarks with no listing: fixed review windows (title, world, x0, y0, km)
FIXED = [
    ("Dunes (sand sea)", "Desert G2", 78, 28, 4),
    ("Dunes (star and linear)", "Desert G2", 56, 86, 4),
    ("Mesas and buttes", "Desert G2", 60, 34, 4),
    ("Canyon network", "Desert G2", 56, 46, 6),
    ("Coastal swamp with hill islands", "Mangrove G2", 20, 35, 4),
    ("Mangrove coast", "Mangrove G2", 14, 46, 8),
    ("Peat mire and bog", "Flat cold", 91, 70, 4),
    ("Floodplain marsh and oxbow lakes", "Flat temperate", 92, 70, 4),
    ("Sea coast with cliffs and lagoons", "Flat temperate", 8, 95, 3),
    ("Permafrost thaw lakes and pingos", "Cold G2", 83, 13, 4),
    ("Waterfalls", "Falls G2", 28, 28, 4),
    ("Ice cap and outlet glaciers", "Cold G2", 40, 82, 8),
    ("Side canyons, close", "Warm G2", 64, 47, 3),
    ("Cone karst", "Karst G2", 15, 59, 4),
    # (Q4 review: the listing's first island or fan lay where neither showed)
    ("Big river with islands", "Hot wet", 60, 0, 12),
    ("Alluvial fan", "Temperate 0", 57, 32, 3),
]


def listing(code):
    f = PARITY / f"lf_{code}.txt"
    if not f.exists():
        out = subprocess.run([EXE, "landforms", code], capture_output=True, text=True, check=True).stdout
        PARITY.mkdir(parents=True, exist_ok=True)
        f.write_text(out, encoding="utf-8")
    return f.read_text(encoding="utf-8").splitlines()


def world(code):
    d = PARITY / f"units_{code}"
    if not (d / "unit.u8").exists():
        subprocess.run([EXE, "global", code, str(d)], check=True, stderr=subprocess.DEVNULL)
    meta = json.load(open(d / "meta.json"))
    n, m = meta["n"], meta["m"]
    rd = lambda f, t: np.fromfile(d / f, t).reshape(n, n)
    return {k: rd(f"{k}.{x}", t) for k, x, t in [("unit", "u8", np.uint8), ("sea", "u8", np.uint8),
                                                   ("e", "f32", np.float32), ("p", "f32", np.float32),
                                                   ("t", "f32", np.float32), ("lake", "u8", np.uint8)]}, n, m


def box_mean(a, r):
    """Mean of `a` over a (2r+1)² box (summed-area table)."""
    s = np.pad(a, ((1, 0), (1, 0))).cumsum(0).cumsum(1)
    n = a.shape[0]
    i = np.arange(n)
    lo, hi = np.clip(i - r, 0, n), np.clip(i + r + 1, 0, n)
    tot = s[hi][:, hi] - s[lo][:, hi] - s[hi][:, lo] + s[lo][:, lo]
    cnt = (hi - lo)[:, None] * (hi - lo)[None, :]
    return tot / cnt


def corner(x, y, km, size):
    x0 = min(max(0, round(x - km / 2)), int(size - km))
    y0 = min(max(0, round(y - km / 2)), int(size - km))
    return x0, y0


def main():
    rnd = random.Random(int(OPT.get("seed", "7")))
    codes = list(NAMES)
    rows = []
    # landmarks from the listings: a random hit, preferring worlds not used yet
    lists = {c: listing(c) for c in codes}
    for title, pat, km in LISTED:
        # (a title "name@World" draws only from that world)
        title, _, only = title.partition("@")
        pool = [BY_NAME[only]] if only else codes
        hits = [(c, float(mm["x"]), float(mm["y"])) for c in pool for l in lists[c]
                if (mm := re.search(pat, l))]
        if not hits:
            print("none:", title)
            continue
        # the hit with most others of its kind in its window (a field of tors, a swarm of
        # dikes, a cirque among others), ties broken at random: a lone listed point is
        # often too small to show
        def crowd(h):
            return sum(1 for o in hits if o[0] == h[0] and abs(o[1] - h[1]) < km / 2 and abs(o[2] - h[2]) < km / 2)
        top = max(crowd(h) for h in hits)
        c, x, y = rnd.choice([h for h in hits if crowd(h) == top])
        if "squares" in pat:  # 1 km squares: the square's centre
            x, y = x + 0.5, y + 0.5
        x0, y0 = corner(x, y, km, 100)
        rows.append((title, c, x0, y0, km))
    # units: the cell of that style with most of its style around, on a random world that has it
    for title, k, km in UNITS:
        best = None
        for c in rnd.sample(codes, len(codes)):
            w, n, m = world(c)
            mask = ((w["unit"] == k) & (w["sea"] == 0) & (w["lake"] == 0)).astype(np.float32)
            if mask.sum() < 400:
                continue
            r = int(km * 500 / m)
            frac = box_mean(mask, r)
            j, i = np.unravel_index(np.argmax(frac), frac.shape)
            if best is None or frac[j, i] > best[0] + 0.05:
                best = (frac[j, i], c, (i + 0.5) * m / 1000, (j + 0.5) * m / 1000)
            if frac[j, i] > 0.9:
                break
        if best:
            x0, y0 = corner(best[2], best[3], km, 100)
            rows.append((title, best[1], x0, y0, km))
        else:
            print("none:", title)
    # biomes: the most typical land window by climate
    for title, names, score, km in BIOMES:
        best = None
        for name in names:
            c = BY_NAME[name]
            w, n, m = world(c)
            r = int(km * 500 / m)
            land = box_mean(((w["sea"] == 0) & (w["lake"] == 0)).astype(np.float32), r)
            ef = w["e"].astype(np.float64)
            rel = np.sqrt(np.maximum(box_mean(ef * ef, r) - box_mean(ef, r) ** 2, 0)) * 4
            sc = score(box_mean(w["p"], r), box_mean(w["t"], r), box_mean(ef, r), rel)
            sc = np.where(land > 0.9, sc, -1e9)
            j, i = np.unravel_index(np.argmax(sc), sc.shape)
            if best is None or sc[j, i] > best[0]:
                best = (sc[j, i], c, (i + 0.5) * m / 1000, (j + 0.5) * m / 1000)
        x0, y0 = corner(best[2], best[3], km, 100)
        rows.append((title, best[1], x0, y0, km))
    for title, name, x0, y0, km in FIXED:
        rows.append((title, BY_NAME[name], x0, y0, km))
    with open(ARGS[0], "w", encoding="utf-8", newline="\n") as f:
        f.write("# title\tworld code\tx0 km\ty0 km\tkm across (review_find.py)\n")
        for t, c, x0, y0, km in rows:
            f.write(f"{t} ({NAMES[c]})\t{c}\t{x0}\t{y0}\t{km}\n")
    print(len(rows), "windows")


main()
