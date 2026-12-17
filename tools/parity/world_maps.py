"""Whole-world review maps from the 100 m pass, one picture per layer (user, 13 Dec):
relief, landscape units, geology, rain, temperature, climate biomes, rivers and lakes,
and three diversity maps (terrain combinations, their rarity, local diversity) with scores.
Each has a hillshade, a legend, a scale bar and a title.

    py tools/parity/world_maps.py <out dir> <world code> [<world code> ...] [--name=<short name>]

The 100 m pass is cached in target/parity/units_<code> (`worldgen global`). Climate biomes
are the zonal Atlas biomes (data/source/world/atlas_biomes.csv) whose climate box best fits
each cell's rain and temperature at its real height: a reading of the climate, not the 20 m
cover itself.
"""

import csv
import json
import os
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
PARITY = ROOT / "target" / "parity"
EXE = os.environ.get("WORLDGEN_EXE", str(ROOT / "target" / "release" / "worldgen.exe"))
SIZE = 1000
SEA = (150, 185, 215)
LAKE = (120, 165, 215)
RIVER = (40, 90, 170)

UNIT_NAMES = ["plain", "mountain", "tower karst", "karst upland", "rainforest domes",
              "canyon country", "badlands", "glacial", "volcanic", "cold plain"]
UNIT_COLOURS = [(214, 214, 190), (176, 150, 120), (60, 170, 120), (150, 190, 220), (40, 120, 50),
                (215, 120, 60), (230, 180, 70), (235, 245, 255), (150, 60, 60), (170, 140, 200)]
ROCK_NAMES = ["crystalline", "limestone", "soft beds", "volcanic"]
ROCK_COLOURS = [(205, 120, 120), (150, 190, 230), (225, 205, 140), (95, 85, 90)]


def font(size):
    for f in ("arial.ttf", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(f, size)
        except OSError:
            pass
    return ImageFont.load_default()


def load(code):
    d = PARITY / f"units_{code}"
    if not (d / "t_at.f32").exists():
        subprocess.run([EXE, "global", code, str(d)], check=True, stderr=subprocess.DEVNULL)
    meta = json.load(open(d / "meta.json"))
    n, m = meta["n"], meta["m"]
    f32 = lambda k: np.fromfile(d / f"{k}.f32", np.float32).reshape(n, n)
    u8 = lambda k: np.fromfile(d / f"{k}.u8", np.uint8).reshape(n, n)
    w = {k: f32(k) for k in ("e", "p", "t", "t_at", "area", "q")}
    w.update({k: u8(k) for k in ("sea", "lake", "lith", "unit")})
    w["treal"] = w["t"] - 6.5 * (w["e"] - w["t_at"])
    return w, n, m


def shade(e, m):
    gy, gx = np.gradient(e * 1000.0, m)
    return np.clip(0.78 + 0.9 * (-gx * 0.7 + gy * 0.7) / np.sqrt(1 + gx * gx + gy * gy), 0.4, 1.15)


def ramp(v, stops):
    """Linear colour ramp: stops = [(value, (r, g, b)), ...] ascending."""
    xs = np.array([s[0] for s in stops], np.float32)
    out = np.zeros(v.shape + (3,), np.float32)
    for c in range(3):
        out[..., c] = np.interp(v, xs, [s[1][c] for s in stops])
    return out


def water(rgb, w, rivers=True):
    rgb[w["lake"] != 0] = LAKE
    if rivers:
        rgb[(w["area"] > 60) & (w["sea"] == 0)] = RIVER
    rgb[w["sea"] != 0] = SEA
    return rgb


def climate_biomes():
    rows = []
    with open(ROOT / "data/source/world/atlas_biomes.csv", encoding="utf-8") as f:
        for r in csv.DictReader(f):
            if r["Kind"] != "zonal":
                continue
            col = r["Map colour"].strip()
            rgb = tuple(int(col[i:i + 2], 16) for i in (1, 3, 5)) if col.startswith("#") else (150, 150, 150)
            rows.append((r["Name"], float(r["T min (°C)"]), float(r["T max (°C)"]),
                         float(r["P min (mm)"]), float(r["P max (mm)"]), rgb))
    return rows


def finish(img_rgb, w, km, title, legend, out, bar=None):
    img = Image.fromarray(np.clip(img_rgb, 0, 255).astype(np.uint8)).resize((SIZE, SIZE), Image.Resampling.LANCZOS)
    canvas = Image.new("RGB", (SIZE + 260, SIZE + 50), (255, 255, 255))
    canvas.paste(img, (0, 0))
    dr = ImageDraw.Draw(canvas)
    f, fb = font(16), font(20)
    y = 16
    for name, col in legend:
        dr.rectangle([SIZE + 14, y, SIZE + 36, y + 18], fill=col, outline=(0, 0, 0))
        dr.text((SIZE + 44, y), name, fill=(0, 0, 0), font=f)
        y += 26
    if bar:  # continuous scale: (stops, unit, label values)
        stops, unit, labels = bar
        y += 10
        h = 300
        vals = np.linspace(stops[-1][0], stops[0][0], h)
        col = ramp(vals, stops)
        for k in range(h):
            dr.line([SIZE + 14, y + k, SIZE + 40, y + k], fill=tuple(int(c) for c in col[k]))
        dr.rectangle([SIZE + 14, y, SIZE + 40, y + h], outline=(0, 0, 0))
        lo, hi = stops[0][0], stops[-1][0]
        for v in labels:
            yy = y + (hi - v) / (hi - lo) * h
            dr.line([SIZE + 40, yy, SIZE + 46, yy], fill=(0, 0, 0))
            dr.text((SIZE + 50, yy - 9), f"{v:g} {unit}", fill=(0, 0, 0), font=f)
    dr.text((10, SIZE + 14), title, fill=(0, 0, 0), font=fb)
    step = 10 if km >= 60 else 5
    px = step / km * SIZE
    bx = SIZE - px - 12
    dr.rectangle([bx, SIZE + 22, bx + px, SIZE + 32], fill=(0, 0, 0))
    dr.rectangle([bx + px / 2, SIZE + 22, bx + px, SIZE + 32], fill=(255, 255, 255), outline=(0, 0, 0))
    dr.text((bx, SIZE + 4), f"{step} km", fill=(0, 0, 0), font=f)
    canvas.save(out)


def maps(code, name, out):
    w, n, m = load(code)
    km = n * m / 1000
    sh = shade(w["e"], m)[..., None]
    land = w["sea"] == 0
    tag = name.lower().replace(" ", "_")

    # relief: height tints
    emax = float(np.percentile(w["e"][land], 99.5)) if land.any() else 1.0
    top = max(0.5, np.ceil(emax * 2) / 2)
    stops = [(0.0, (120, 170, 110)), (0.25 * top, (190, 205, 140)), (0.5 * top, (225, 205, 150)),
             (0.75 * top, (175, 135, 100)), (top, (245, 245, 245))]
    rgb = water(ramp(w["e"], stops) * sh, w)
    labels = [round(top * k / 4 * 1000) for k in range(5)]
    finish(rgb, w, km, f"{name}: relief", [], out / f"{tag}_1_relief.png",
           ([(s[0] * 1000, s[1]) for s in stops], "m", labels))

    # landscape units
    rgb = np.array(UNIT_COLOURS, np.float32)[np.minimum(w["unit"], 9)] * sh
    rgb = water(rgb, w)
    present = [k for k in range(10) if np.any((w["unit"] == k) & land)]
    finish(rgb, w, km, f"{name}: landscape units", [(UNIT_NAMES[k], UNIT_COLOURS[k]) for k in present],
           out / f"{tag}_2_units.png")

    # geology
    rgb = np.array(ROCK_COLOURS, np.float32)[np.minimum(w["lith"], 3)] * sh
    rgb = water(rgb, w)
    present = [k for k in range(4) if np.any((w["lith"] == k) & land)]
    finish(rgb, w, km, f"{name}: geology", [(ROCK_NAMES[k], ROCK_COLOURS[k]) for k in present],
           out / f"{tag}_3_geology.png")

    # rain
    stops = [(0, (190, 120, 60)), (250, (235, 210, 130)), (600, (210, 230, 170)), (1200, (110, 190, 150)),
             (2000, (60, 130, 190)), (3500, (60, 50, 150))]
    rgb = water(ramp(w["p"], stops) * sh, w, rivers=False)
    finish(rgb, w, km, f"{name}: yearly rain", [], out / f"{tag}_4_rain.png",
           (stops, "mm", [0, 250, 600, 1200, 2000, 3500]))

    # temperature at the real ground height
    stops = [(-20, (90, 60, 160)), (-8, (150, 180, 230)), (0, (235, 245, 250)), (8, (180, 220, 150)),
             (16, (245, 215, 110)), (24, (230, 130, 60)), (32, (170, 40, 40))]
    rgb = water(ramp(w["treal"], stops) * sh, w, rivers=False)
    finish(rgb, w, km, f"{name}: mean temperature (at ground height)", [], out / f"{tag}_5_temperature.png",
           (stops, "°C", [-20, -8, 0, 8, 16, 24, 32]))

    # climate biomes: the zonal box that fits best (distance outside the box, normalised)
    bs = climate_biomes()
    t, p = w["treal"], w["p"]
    best = np.full(t.shape, 1e9, np.float32)
    idx = np.zeros(t.shape, np.int32)
    for k, (_, t0, t1, p0, p1, _) in enumerate(bs):
        dt = np.maximum(0, np.maximum(t0 - t, t - t1)) / 4.0
        dp = np.maximum(0, np.maximum(np.log((p0 + 50) / (p + 50)), np.log((p + 50) / (p1 + 50)))) / 0.4
        # inside the box: prefer the box whose centre is nearest
        dc = 0.05 * (np.abs(t - (t0 + t1) / 2) / (t1 - t0 + 1) + np.abs(np.log((p + 50) / ((p0 + p1) / 2 + 50))))
        d = dt * dt + dp * dp + dc
        better = d < best
        best[better], idx[better] = d[better], k
    rgb = np.array([b[5] for b in bs], np.float32)[idx] * sh
    rgb = water(rgb, w)
    present = [k for k in range(len(bs)) if np.any((idx == k) & land)]
    finish(rgb, w, km, f"{name}: climate biomes (Atlas climate boxes)", [(bs[k][0], bs[k][5]) for k in present],
           out / f"{tag}_6_biomes.png")

    # rivers and lakes: width by discharge
    base = np.full(w["e"].shape + (3,), 238, np.float32) * sh
    base[w["sea"] != 0] = SEA
    base[w["lake"] != 0] = LAKE
    # drainage area upstream (km²); bigger rivers drawn wider (1 to 4 cells)
    a = np.where(land, w["area"], 0)
    for thr, col, r in [(2, (150, 190, 230), 0), (25, (80, 135, 205), 0), (250, (40, 90, 175), 1), (1500, (20, 50, 130), 2)]:
        mk = a > thr
        for _ in range(r):
            mk = mk | np.roll(mk, 1, 0) | np.roll(mk, -1, 0) | np.roll(mk, 1, 1) | np.roll(mk, -1, 1)
        base[mk & land & (w["lake"] == 0)] = col
    legend = [("lake", LAKE), ("stream (2 km² upstream)", (150, 190, 230)), ("river (25 km²)", (80, 135, 205)),
              ("big river (250 km²)", (40, 90, 175)), ("great river (1500 km²)", (20, 50, 130))]
    finish(base, w, km, f"{name}: rivers and lakes", legend, out / f"{tag}_7_rivers.png")
    key = diversity(w, n, m, km, name, tag, out, sh)
    features(code, w, n, m, km, name, tag, out, sh, key, idx, [b[0] for b in bs])


def box_mean(a, r):
    """Mean over a (2r+1)² square, edges clamped."""
    c = np.cumsum(np.cumsum(np.pad(a, ((r + 1, r), (r + 1, r)), mode="edge"), 0), 1)
    k = 2 * r + 1
    return (c[k:, k:] - c[:-k, k:] - c[k:, :-k] + c[:-k, :-k]) / (k * k)


def diversity(w, n, m, km, name, tag, out, sh):
    """Diversity maps (user, 13 Dec): every land cell's terrain combination (temperature in
    4 °C steps, rain in x1.6 steps, rock, landscape unit, relief class) as a mixed colour; how rare that
    combination is on the world; and how many combinations meet within 2.5 km. The title
    carries the world's scores."""
    land = (w["sea"] == 0) & (w["lake"] == 0)
    e = w["e"]
    r = max(1, int(500 / m))
    rel = np.sqrt(np.maximum(box_mean(e * e, r) - box_mean(e, r) ** 2, 0)) * 1000  # m, ~1 km window
    t, p = w["treal"], w["p"]
    # classes (the combination key)
    tq = np.clip(np.floor((t + 20) / 4), 0, 13).astype(np.int64)                     # 4 °C steps
    pq = np.clip(np.floor(np.log(np.maximum(p, 20) / 20) / np.log(1.6)), 0, 11).astype(np.int64)  # x1.6 steps
    rq = np.digitize(rel, [15, 50, 120, 300]).astype(np.int64)                       # relief class
    # slope and height are left out of the key: they mostly repeat relief and temperature
    key = (((tq * 12 + pq) * 4 + w["lith"].astype(np.int64)) * 10 + w["unit"].astype(np.int64)) * 5 + rq
    k_land = key[land]
    uniq, inv, cnt = np.unique(k_land, return_inverse=True, return_counts=True)
    frac = cnt / cnt.sum()
    entropy = float(-(frac * np.log(frac)).sum())
    effective = float(np.exp(entropy))  # equally common combinations it is worth
    rare_share = float(frac[frac < 0.001].sum())  # land in combinations under 0.1 %

    # 1. combination colour: climate, rock, unit and relief mixed
    clim = ramp(t, [(-20, (120, 110, 200)), (-5, (200, 220, 240)), (5, (150, 200, 140)), (15, (220, 200, 110)), (28, (220, 110, 60))])
    wet = np.clip(np.log(np.maximum(p, 20) / 20) / np.log(4000 / 20), 0, 1)[..., None]
    clim = clim * (1 - 0.55 * wet) + np.array([40, 110, 170], np.float32) * 0.55 * wet
    rock = np.array(ROCK_COLOURS, np.float32)[np.minimum(w["lith"], 3)]
    unit = np.array(UNIT_COLOURS, np.float32)[np.minimum(w["unit"], 9)]
    rgb = 0.5 * clim + 0.25 * rock + 0.25 * unit
    rgb *= (1.1 - 0.1 * rq[..., None]) * sh  # rougher ground darker
    rgb = water(rgb, w, rivers=False)
    finish(rgb, w, km, f"{name}: terrain combinations ({len(uniq)} found, worth {effective:.0f} equal ones)",
           [("climate: cold to hot", (200, 220, 240)), ("rain: dry to wet", (40, 110, 170)),
            ("+ rock and unit tints", (176, 150, 120)), ("rougher ground darker", (90, 90, 90))],
           out / f"{tag}_8_combinations.png")

    # 2. rarity: how rare the cell's combination is on the world (-log10 of its share)
    rar = np.zeros(e.shape, np.float32)
    rar[land] = -np.log10(frac[inv])
    stops = [(0.5, (235, 235, 225)), (1.5, (190, 215, 160)), (2.5, (240, 200, 80)), (3.5, (220, 90, 50)), (5, (120, 20, 60))]
    rgb = ramp(rar, stops) * sh
    rgb = water(rgb, w, rivers=False)
    finish(rgb, w, km, f"{name}: rarity of each place's combination ({100 * rare_share:.1f} % of land in combinations under 0.1 %)",
           [("scale: 1 = 10 % of land", (240, 240, 230)), ("2 = 1 %, 3 = 0.1 %", (240, 200, 80)),
            ("4 = 0.01 % (a few ha)", (120, 20, 60))],
           out / f"{tag}_9_rarity.png", (stops, "", [0.5, 1, 2, 3, 4, 5]))

    # 3. local diversity: distinct combinations within 2.5 km blocks
    b = max(1, int(2500 / m))
    nb = n // b
    loc = np.zeros((nb, nb), np.float32)
    for j in range(nb):
        for i in range(nb):
            blk = key[j * b:(j + 1) * b, i * b:(i + 1) * b][land[j * b:(j + 1) * b, i * b:(i + 1) * b]]
            if blk.size > b * b // 4:
                _, c = np.unique(blk, return_counts=True)
                q = c / c.sum()
                loc[j, i] = float(np.exp(-(q * np.log(q)).sum()))
    full = np.array(Image.fromarray(loc).resize((n, n), Image.Resampling.BILINEAR), np.float32)
    stops = [(1, (240, 240, 230)), (3, (170, 210, 170)), (6, (70, 160, 170)), (10, (50, 80, 170)), (16, (90, 30, 120))]
    rgb = ramp(full, stops) * sh
    rgb = water(rgb, w, rivers=False)
    finish(rgb, w, km, f"{name}: local diversity (equal combinations per 2.5 km square, mean {loc[loc > 0].mean():.1f})",
           [], out / f"{tag}_10_local_diversity.png", (stops, "", [1, 3, 6, 10, 16]))
    print(f"{name}\tcombinations {len(uniq)}\teffective {effective:.0f}\trare land {100 * rare_share:.1f} %\tlocal mean {loc[loc > 0].mean():.1f}")
    return key


def entropy_eff(v):
    """Distinct values and the number of equally common values the spread is worth."""
    _, c = np.unique(v, return_counts=True)
    q = c / c.sum()
    return len(c), float(np.exp(-(q * np.log(q)).sum()))


def landform_kinds(code):
    """Kinds of point landforms in the world's `worldgen landforms` listing (all of it)."""
    f = PARITY / f"lf_{code}.txt"
    if not f.exists():
        out = subprocess.run([EXE, "landforms", code], capture_output=True, text=True, check=True).stdout
        f.write_text(out, encoding="utf-8")
    kinds = {}
    for line in f.read_text(encoding="utf-8").splitlines():
        p = line.split()
        if len(p) >= 3 and p[0].isalpha():
            try:
                float(p[1]), float(p[2])
            except ValueError:
                continue
            kinds[p[0]] = kinds.get(p[0], 0) + 1
    return kinds


def features(code, w, n, m, km, name, tag, out, sh, key, biome, bnames):
    """Diversity with the 20 m map (user, 13 Dec): a sample of it, the 1 km tile in the middle
    of every 3 km square (`worldgen features`, cached in target/parity/feat_<code>). Each 20 m
    cell's signature is its water, ground, vegetation, forest stand, dune type, wetland kind,
    hot-coast kind and slope class (under 25°, 25 to 45°, 45 to 68°, over 68°: the cliff rule);
    the full combination is that signature with the 100 m combination under it."""
    d = PARITY / f"feat_{code}"
    if not (d / "meta.json").exists():
        print(f"{name}\tno 20 m sample (worldgen features {code} {d} 3)")
        return
    meta = json.load(open(d / "meta.json"))
    ns, stride, off, C = meta["ns"], meta["stride"], meta["off"], meta["cells"]
    M = ns * C
    u8 = lambda k: np.fromfile(d / f"{k}.u8", np.uint8).reshape(M, M).astype(np.int64)
    wa, gr, vg, st, du, wt, co, sl = (u8(k) for k in ("water", "ground", "veg", "stand", "dune", "wet", "coast", "slip"))
    E = np.fromfile(d / "e.f32", np.float32).reshape(ns, C, ns, C) * 1000.0
    gy, gx = np.gradient(E, 20.0, axis=1), np.gradient(E, 20.0, axis=3)  # within each tile only
    deg = np.degrees(np.arctan(np.hypot(gx, gy))).reshape(M, M)
    steep = np.digitize(deg, [25, 45, 68])
    dtype = np.where(du > 0, np.minimum(sl // 2, 7), 0)
    sig = ((((((wa * 25 + np.minimum(gr, 24)) * 12 + np.minimum(vg, 11)) * 64 + np.minimum(st, 63)) * 8 + dtype)
            * 10 + np.minimum(wt // 4, 9)) * 4 + np.minimum(co, 3)) * 4 + steep
    a = np.arange(M)
    xkm = (a // C * stride + off) + (a % C) * 0.02 + 0.01
    mi = np.minimum((xkm * 1000 / m).astype(np.int64), n - 1)
    ix = np.ix_(mi, mi)
    land = (wa != 4) & (w["sea"][ix] == 0)
    full = key[ix] * 200_000_000 + sig
    n_sig, eff_sig = entropy_eff(sig[land])
    uniq, inv, cnt = np.unique(full[land], return_inverse=True, return_counts=True)
    frac = cnt / cnt.sum()
    eff = float(np.exp(-(frac * np.log(frac)).sum()))
    rare = float(frac[frac < 0.001].sum())
    kinds = landform_kinds(code)

    # 11. rarity of each 20 m cell's full combination; each 3 km square shows its 1 km sample
    side = int(round(ns * stride * 1000 / m))
    rar = np.full((M, M), np.nan, np.float32)
    rar[land] = -np.log10(frac[inv])
    big = np.array(Image.fromarray(np.nan_to_num(rar, nan=0.0)).resize((side, side), Image.Resampling.BOX), np.float32)
    stops = [(1.0, (235, 235, 225)), (2.0, (190, 215, 160)), (3.0, (240, 200, 80)), (4.0, (220, 90, 50)), (5.5, (120, 20, 60))]
    rgb = np.full((n, n, 3), 238, np.float32)
    rgb[:side, :side] = ramp(big, stops)
    rgb = water(rgb * sh, w, rivers=False)
    finish(rgb, w, km, f"{name}: 20 m rarity ({100 * rare:.1f} % of land in combinations under 0.1 %)",
           [("each 3 km square shows", (255, 255, 255)), ("its middle 1 km, enlarged", (255, 255, 255))],
           out / f"{tag}_11_rarity_20m.png", (stops, "", [1, 2, 3, 4, 5]))

    # 12. local diversity: equally common full combinations in each 1 km sample
    loc = np.zeros((ns, ns), np.float32)
    for j in range(ns):
        for i in range(ns):
            s_ = (slice(j * C, (j + 1) * C), slice(i * C, (i + 1) * C))
            if land[s_].sum() > C * C // 4:
                loc[j, i] = entropy_eff(full[s_][land[s_]])[1]
    big = np.array(Image.fromarray(loc).resize((side, side), Image.Resampling.BILINEAR), np.float32)
    stops = [(1, (240, 240, 230)), (5, (170, 210, 170)), (15, (70, 160, 170)), (30, (50, 80, 170)), (60, (90, 30, 120))]
    rgb = np.full((n, n, 3), 238, np.float32)
    rgb[:side, :side] = ramp(big, stops)
    rgb = water(rgb * sh, w, rivers=False)
    finish(rgb, w, km, f"{name}: 20 m local diversity (equal combinations per km², mean {loc[loc > 0].mean():.1f})",
           [], out / f"{tag}_12_local_20m.png", (stops, "", [1, 5, 15, 30, 60]))

    # per climate biome and per landscape unit: how varied the 20 m map is (for the weak list)
    groups = {}
    for label, arr, names in (("biome", biome, bnames), ("unit", w["unit"].astype(np.int64), UNIT_NAMES)):
        g_ = arr[ix]
        for k in np.unique(g_[land]):
            mk = land & (g_ == k)
            ns_, ef_ = entropy_eff(sig[mk])
            groups[f"{label}:{names[int(k)]}"] = {"cells": int(mk.sum()), "signatures": ns_, "effective": round(ef_, 1)}
    json.dump({"name": name, "code": code, "signatures": n_sig, "sig_effective": round(eff_sig, 1),
               "combinations": len(uniq), "effective": round(eff, 1), "rare": round(rare, 4),
               "local_mean": round(float(loc[loc > 0].mean()), 1), "landform_kinds": kinds, "groups": groups},
              open(out / f"{tag}_features.json", "w"), indent=1)
    print(f"{name}\t20 m signatures {n_sig} (worth {eff_sig:.0f})\tfull combinations {len(uniq)} (worth {eff:.0f})"
          f"\trare land {100 * rare:.1f} %\tlocal mean {loc[loc > 0].mean():.1f}\tlandform kinds {len(kinds)}")


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    opts = dict((a[2:].split("=", 1) + [""])[:2] for a in sys.argv[1:] if a.startswith("--"))
    out = Path(args[0])
    out.mkdir(parents=True, exist_ok=True)
    for code in args[1:]:
        maps(code, opts.get("name", code), out)
        print("ok", code)


main()
