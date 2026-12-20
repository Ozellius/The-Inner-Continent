// Draws a square of 20 m tiles, each built on its own by the core, for review: height tints,
// hill shading, 20 m contours, water (lakes, sea, wide channels) and the river lines.
// Intermittent streams are dashed in pale blue, as in the prototype: seasonal brooks thin
// (3-2 dashes), dry washes of 6 m or wider thicker with longer dashes (6-3).
//
//   node tools/parity/tiles.mjs <world settings> <x0 km> <y0 km> <count> [--grid] [--compare]
//
// The ground is drawn by its cover the way the Atlas draws its sheets (cover_draw.mjs: tints, tree
// forms, scattered trees, shrubs, tussocks, marsh marks), at 5 m per pixel up to 6 km (--px=<n>
// to choose); --debug-cover gives the plain cover colours, --relief colours by height instead. --grid draws the tile edges (1 km) in red, to look for seams. --compare puts the 100 m global
// pass of the same square on the left. Writes target/parity/tiles_<settings>_<x0>_<y0>_<count>.png.
// --day=<day of the year> gives the season of the forests and meadows (196, mid-July, by
// default; none: no stands).
// Build first: cargo build --release --bin worldgen.

import { readFileSync, mkdirSync, existsSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { writePng } from "./render.mjs";
import { drawCover } from "./cover_draw.mjs";
import { season } from "./season.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const OUT = join(ROOT, "target", "parity");
// WORLDGEN_EXE=<other worldgen executable> draws another build's tiles (before and after a change)
const EXE = process.env.WORLDGEN_EXE || join(ROOT, "target", "release", process.platform === "win32" ? "worldgen.exe" : "worldgen");
const flags = process.argv.slice(2).filter((a) => a.startsWith("--"));
const [code, sx0, sy0, scount] = process.argv.slice(2).filter((a) => !a.startsWith("--"));
if (!scount) { console.error("usage: node tools/parity/tiles.mjs <world settings> <x0 km> <y0 km> <count> [--grid] [--compare]"); process.exit(2); }
const [x0, y0, count] = [+sx0, +sy0, +scount];
mkdirSync(OUT, { recursive: true });

const STOPS = [[0, [120, 160, 100]], [0.3, [170, 185, 120]], [0.8, [200, 180, 130]], [1.5, [170, 150, 130]], [2.2, [185, 180, 175]], [3.0, [220, 220, 222]]];
function tint(h) {
  for (let s = 1; s < STOPS.length; s++) if (h < STOPS[s][0]) { const [a, ca] = STOPS[s - 1], [b, cb] = STOPS[s], t = (h - a) / (b - a); return ca.map((v, i) => v + (cb[i] - v) * t); }
  return STOPS[STOPS.length - 1][1];
}
// scale: --mpp=<metres per pixel> (Atlas drawing; 5 by default, the Atlas scale) with
// --symbols=ground to keep symbols fixed to the ground; --px=<n> sets the picture side instead.
// Without either: 5 m per pixel up to 6 km, 750 pixels beyond.
const opt = (n) => { const f = flags.find((a) => a.startsWith(`--${n}=`)); return f ? f.slice(n.length + 3) : null; };
let PX = opt("px") ? +opt("px") : opt("mpp") ? Math.round(count * 1000 / +opt("mpp")) : count <= 6 ? count * 200 : 750;

// draws a height grid (km) of N × N cells of `km` km each, with water classes, into a PX picture.
// Heights are read bilinearly per pixel, so shading and contour lines are smooth.
function drawTerrain(E, water, N, km, contours, colourOf) {
  const scale = PX / N, rgb = new Uint8Array(PX * PX * 3);
  const at = (i, j) => E[Math.min(N - 1, Math.max(0, j)) * N + Math.min(N - 1, Math.max(0, i))];
  const H = new Float32Array(PX * PX);
  for (let py = 0; py < PX; py++) for (let px = 0; px < PX; px++) {
    const fx = px / scale - 0.5, fy = py / scale - 0.5, i = Math.floor(fx), j = Math.floor(fy), tx = fx - i, ty = fy - j;
    H[py * PX + px] = (at(i, j) * (1 - tx) + at(i + 1, j) * tx) * (1 - ty) + (at(i, j + 1) * (1 - tx) + at(i + 1, j + 1) * tx) * ty;
  }
  const hp = (x, y) => H[Math.min(PX - 1, Math.max(0, y)) * PX + Math.min(PX - 1, Math.max(0, x))];
  const pxKm = km / scale;
  for (let py = 0; py < PX; py++) for (let px = 0; px < PX; px++) {
    const k = Math.min(N - 1, Math.floor(py / scale)) * N + Math.min(N - 1, Math.floor(px / scale)), h = hp(px, py);
    let c;
    const w = water(k);
    if (w === 4) c = [62, 108, 160];
    else if (w === 3) c = [110, 165, 215];
    else if (w === 2) c = [90, 150, 220];
    else {
      c = colourOf ? colourOf(k, h) : tint(h);
      const d = Math.max(1, Math.round(scale / 2));
      const gx = (hp(px + d, py) - hp(px - d, py)) / (2 * d * pxKm), gy = (hp(px, py + d) - hp(px, py - d)) / (2 * d * pxKm), L = [-0.5, -0.5, 0.7071];
      const dot = (-gx * L[0] - gy * L[1] + L[2]) / Math.sqrt(gx * gx + gy * gy + 1);
      c = c.map((v) => v * Math.max(0.4, Math.min(1.4, dot / L[2])));
      if (contours) {
        const band = (v, s) => Math.floor(v / s);
        const r = hp(px + 1, py), b = hp(px, py + 1);
        if (band(h, 0.1) !== band(r, 0.1) || band(h, 0.1) !== band(b, 0.1)) c = [140, 90, 50];
        else if (band(h, 0.02) !== band(r, 0.02) || band(h, 0.02) !== band(b, 0.02)) c = c.map((v, t) => v * 0.6 + [160, 110, 70][t] * 0.4);
      }
    }
    const q = (py * PX + px) * 3;
    rgb[q] = Math.min(255, c[0]); rgb[q + 1] = Math.min(255, c[1]); rgb[q + 2] = Math.min(255, c[2]);
  }
  return rgb;
}

// a thick line from a to b (picture pixels)
function stroke(rgb, ax, ay, bx, by, r, col) {
  const len = Math.hypot(bx - ax, by - ay), steps = Math.max(1, Math.ceil(len * 2));
  for (let s = 0; s <= steps; s++) {
    const x = ax + (bx - ax) * s / steps, y = ay + (by - ay) * s / steps;
    for (let dy = -Math.ceil(r); dy <= Math.ceil(r); dy++) for (let dx = -Math.ceil(r); dx <= Math.ceil(r); dx++) {
      if (dx * dx + dy * dy > r * r + 0.25) continue;
      const X = Math.round(x + dx), Y = Math.round(y + dy);
      if (X < 0 || Y < 0 || X >= PX || Y >= PX) continue;
      const q = (Y * PX + X) * 3; rgb[q] = col[0]; rgb[q + 1] = col[1]; rgb[q + 2] = col[2];
    }
  }
}

// the tiles
// TILES_DIR=<folder>: tiles already written there (worldgen tiles-batch), drawn as they are
const dir = process.env.TILES_DIR || join(OUT, `tiles_${code}_${x0}_${y0}_${count}`);
if (!process.env.TILES_DIR) execFileSync(EXE, ["tiles", code, dir, String(x0), String(y0), String(count)]);
const meta = JSON.parse(readFileSync(join(dir, "meta.json"), "utf8"));
const fb = readFileSync(join(dir, "e.f32")), E = new Float32Array(fb.buffer, fb.byteOffset, fb.length / 4);
const W = new Uint8Array(readFileSync(join(dir, "water.u8")));
const N = meta.n, kmPx = count / PX;
// cover colours: ground first (bare kinds), then vegetation
const G = new Uint8Array(readFileSync(join(dir, "ground.u8"))), V = new Uint8Array(readFileSync(join(dir, "veg.u8"))), VD = new Uint8Array(readFileSync(join(dir, "vden.u8")));
const GC = { 1: [200, 195, 188], 2: [216, 210, 200], 6: [238, 222, 170], 18: [240, 228, 182] };
const VC = { 1: [228, 236, 200], 2: [236, 228, 182], 3: [214, 220, 204], 4: [212, 226, 178], 7: [205, 226, 212], 8: [226, 222, 200], 9: [150, 182, 132], 10: [150, 192, 160] };
const mix = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
function coverColour(k, h) {
  if (flags.includes("--relief")) return tint(h);
  const v = V[k], d = VD[k] / 255;
  if (v === 5 || v === 6) return mix([214, 232, 192], v === 6 ? [110, 165, 110] : [128, 178, 116], Math.min(1, d));
  if (VC[v]) return VC[v];
  if (GC[G[k]]) return GC[G[k]];
  return [232, 234, 214];
}
const atlas = !flags.includes("--relief") && !flags.includes("--debug-cover");
const rivers = JSON.parse(readFileSync(join(dir, "rivers.json"), "utf8"));
let right;
if (atlas) {
  // the Atlas look (cover_draw.mjs): pale tints, tree and ground symbols
  const rd = (f) => new Uint8Array(readFileSync(join(dir, f)));
  const lfPath = join(dir, "landforms.json"), lf = existsSync(lfPath) ? JSON.parse(readFileSync(lfPath, "utf8")) : null;
  // geothermal fields (slice 3), drawn from the place index (GEO_INDEX, by default
  // target/index/<code>.json): the field's ground per cell (1 wet ground with mats, 2 travertine,
  // 3 sinter crust, 4 sulphur, 5 acid), its elements and its warm stream, window km
  const geoPath = process.env.GEO_INDEX || join(ROOT, "target", "index", `${code}.json`);
  let GEO = null, GEOM = null, GEOL = null;
  if (existsSync(geoPath)) {
    const ix = JSON.parse(readFileSync(geoPath, "utf8"));
    const cpk = Math.round(1000 / meta.cell), i0 = x0 * cpk, j0 = y0 * cpk;
    GEO = new Uint8Array(N * N); GEOM = []; GEOL = [];
    for (const p of ix.places || []) {
      if (p.kind !== "geothermal") continue;
      const m = p.m, cls = m.class;
      const tone = cls === 5 ? 5 : cls === 4 ? 4 : m.crust > 0.5 ? 3 : m.terraces > 0.5 ? 2 : 1;
      for (const [r, a, b] of p.zone || []) {
        const j = r - j0; if (j < 0 || j >= N) continue;
        for (let c = Math.max(a, i0); c <= Math.min(b, i0 + N - 1); c++) GEO[j * N + c - i0] = tone;
      }
      for (const [kind, x, y] of p.marks || []) GEOM.push([kind, x - x0, y - y0, cls]);
      for (const seg of p.line || []) GEOL.push(seg.map(([x, y]) => [x - x0, y - y0]));
    }
  }
  // beaver ponds (slice 5, GC7), from the same index: the pond's cells are still water at the
  // pond's level, ground just above it round the pond is marsh, and the dam a short line
  let DAML = null;
  const TR = rd("trees.u8");
  if (existsSync(geoPath)) {
    const ix = JSON.parse(readFileSync(geoPath, "utf8"));
    const cpk = Math.round(1000 / meta.cell), i0 = x0 * cpk, j0 = y0 * cpk;
    const marshM = 0.0005; // 0.5 m, km
    DAML = [];
    for (const p of ix.places || []) {
      if (p.kind !== "beaver dam") continue;
      const lv = p.m.level_m / 1000, mine = []; // heights here are km
      for (const [r, a, b] of p.zone || []) {
        const j = r - j0; if (j < -3 || j >= N + 3) continue;
        for (let c = a; c <= b; c++) mine.push([c - i0, j]);
      }
      for (const [i, j] of mine) {
        for (let dj = -2; dj <= 2; dj++) for (let di = -2; di <= 2; di++) {
          const ii = i + di, jj = j + dj; if (ii < 0 || jj < 0 || ii >= N || jj >= N) continue;
          const k = jj * N + ii;
          if ((W[k] === 0 || W[k] === 1) && E[k] < lv + marshM && G[k] !== 5) { G[k] = 5; V[k] = 0; VD[k] = 0; TR[k] = 0; }
        }
      }
      for (const [i, j] of mine) {
        if (i < 0 || j < 0 || i >= N || j >= N) continue;
        const k = j * N + i; W[k] = 7; E[k] = Math.min(E[k], lv); G[k] = 13; V[k] = 0; VD[k] = 0; TR[k] = 0;
      }
      for (const seg of p.line || []) DAML.push(seg.map(([x, y]) => [x - x0, y - y0]));
    }
  }
  // special places (slice 5; PL13 extended): the small changes they make to the ground, from
  // the index: a sinkhole, a summer snow patch, a pillar or stack, a crack; their lines and
  // marks are drawn over the map (SPL)
  const SPL = { lines: [], marks: [] };
  // falls of the map, and the falls special places make into swallow holes
  const FALLS = existsSync(join(dir, "falls.json")) ? JSON.parse(readFileSync(join(dir, "falls.json"), "utf8")) : [];
  if (existsSync(geoPath)) {
    const ix = JSON.parse(readFileSync(geoPath, "utf8"));
    const cpk = Math.round(1000 / meta.cell), i0 = x0 * cpk, j0 = y0 * cpk, ck = meta.cell / 1000;
    const cells = (p, f) => { for (const [r, a, b] of p.zone || []) { const j = r - j0; if (j < 0 || j >= N) continue; for (let c = Math.max(a, i0); c <= Math.min(b, i0 + N - 1); c++) f(j * N + c - i0, c - i0, j); } };
    for (const p of ix.places || []) {
      const kd = p.kind, m = p.m || {};
      if (kd === "doline far from limestone") cells(p, (k, i, j) => { const d = Math.hypot((i + 0.5) * ck + x0 - p.x, (j + 0.5) * ck + y0 - p.y) * 1000 / Math.max(1, m.radius_m); E[k] -= m.depth_m / 1000 * Math.max(0, 1 - d * d); TR[k] = 0; });
      else if (kd === "frost hollow") cells(p, (k) => { if (W[k] === 0) { G[k] = 7; V[k] = 0; VD[k] = 0; TR[k] = 0; } });
      // (a pillar is narrower than a cell: drawn as a symbol, its cell bare rock; a stack's cell
      // is land)
      else if (kd === "rock pillar or sea stack") cells(p, (k) => { W[k] = 0; G[k] = 1; V[k] = 0; VD[k] = 0; TR[k] = 0; });
      else if (kd === "open fissure") cells(p, (k) => { E[k] -= m.depth_m / 1000; G[k] = 1; V[k] = 0; TR[k] = 0; });
      else continue;
    }
    for (const p of ix.places || []) {
      if (!["natural bridge", "lake with two outlets", "open fissure", "waterfall into a hole", "natural arch", "oldest tree", "doline far from limestone", "rock pillar or sea stack"].includes(p.kind)) continue;
      if (p.kind === "waterfall into a hole") {
        // drawn as the map's own fall: a free fall from its lip into the hole
        for (const seg of p.line || []) if (seg.length >= 2) FALLS.push([seg[0][0] - x0, seg[0][1] - y0, seg[1][0] - x0, seg[1][1] - y0, p.m.fall_m || p.m.drop_m, 1, 0, 2, 0]);
      } else for (const seg of p.line || []) SPL.lines.push([p.kind, seg.map(([x, y]) => [x - x0, y - y0])]);
      for (const [kind, x, y] of p.marks || []) SPL.marks.push([kind, x - x0, y - y0]);
    }
  }
  const drawn = drawCover({ N, x0, y0, E, W, G, V, VD, T: TR, SHRUB: existsSync(join(dir, "shrub.u8")) ? rd("shrub.u8") : null, RUB: existsSync(join(dir, "rub.u8")) ? rd("rub.u8") : null, F: rd("form.u8"), ...(existsSync(join(dir, "stand.u8")) && opt("day") !== "none" ? { STAND: rd("stand.u8"), TEMP: rd("temp.u8"), season: season(ROOT, +(opt("day") || 196)) } : {}), FINE: existsSync(join(dir, "fine.u8")) ? rd("fine.u8") : null, WET: existsSync(join(dir, "wet.u8")) ? rd("wet.u8") : null, A: rd("alp.u8"), R: rd("rock.u8"), DU: existsSync(join(dir, "dune.u8")) ? rd("dune.u8") : null, SL: existsSync(join(dir, "slip.u8")) ? rd("slip.u8") : null, CL: existsSync(join(dir, "cliff.u8")) ? rd("cliff.u8") : null, CAP: existsSync(join(dir, "cap.f32")) ? (() => { const b = readFileSync(join(dir, "cap.f32")); return new Float32Array(b.buffer, b.byteOffset, b.length / 4); })() : null, lf, BAD: existsSync(join(dir, "bad.u8")) ? rd("bad.u8") : null, CO: existsSync(join(dir, "coast.u8")) ? rd("coast.u8") : null, BU: existsSync(join(dir, "badu.f32")) ? (() => { const b = readFileSync(join(dir, "badu.f32")); return new Float32Array(b.buffer, b.byteOffset, b.length / 4); })() : null, RILLS: existsSync(join(dir, "rills.json")) ? JSON.parse(readFileSync(join(dir, "rills.json"), "utf8")) : null, DOL: existsSync(join(dir, "dolines.json")) ? JSON.parse(readFileSync(join(dir, "dolines.json"), "utf8")).filter(([dx, dy]) => SPL.marks.every(([kd, mx, my]) => kd !== "hole" || Math.hypot(mx - dx, my - dy) > 0.04)) : null, FALLS: FALLS.length ? FALLS : null, SPRINGS: existsSync(join(dir, "springs.json")) ? JSON.parse(readFileSync(join(dir, "springs.json"), "utf8")) : null, GEO, GEOM, GEOL, DAML, SPL, STR: existsSync(join(dir, "strike.f32")) ? (() => { const b = readFileSync(join(dir, "strike.f32")); return new Float32Array(b.buffer, b.byteOffset, b.length / 4); })() : null }, rivers, count, { mpp: count * 1000 / PX, symbols: opt("symbols") || "screen", labels: process.argv.includes("--labels") });
  right = drawn.rgb;
} else {
  right = drawTerrain(E, (k) => W[k], N, 0.02, true, coverColour);
  // trees and marsh marks: a few pixels per cell, their number following the density
  if (!flags.includes("--relief")) {
    let r = 12345;
    const rnd = () => ((r = (r * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff);
    const cpx = PX / N;
    const dot = (x, y, col) => { for (const [dx, dy] of [[0, 0], [1, 0], [0, 1], [1, 1]]) { const X = Math.round(x + dx), Y = Math.round(y + dy); if (X >= 0 && Y >= 0 && X < PX && Y < PX) { const q = (Y * PX + X) * 3; right[q] = col[0]; right[q + 1] = col[1]; right[q + 2] = col[2]; } } };
    for (let k = 0; k < N * N; k++) {
      const i = k % N, j = Math.floor(k / N), v = V[k], d = VD[k] / 255, x = (i + rnd()) * cpx, y = (j + rnd()) * cpx;
      if ((v === 5 || v === 6 || v === 9 || v === 10) && rnd() < 0.15 + 0.35 * d) dot(x, y, v === 9 ? [70, 100, 60] : [80, 120, 72]);
      else if (v === 4 && rnd() < 0.25 * d) dot(x, y, [120, 140, 85]);
      else if ((G[k] === 5 || G[k] === 20) && rnd() < 0.25) for (let t = 0; t < 4; t++) { const X = Math.round(x + t), Y = Math.round(y); if (X < PX && Y < PX) { const q = (Y * PX + X) * 3; right[q] = 70; right[q + 1] = 130; right[q + 2] = 200; } }
    }
  }
  // river lines over the land (in lakes and the sea the water fill shows them)
  const DRYC = [127, 167, 196];
  for (const r of rivers) {
    let run = 0; // picture pixels along the line, for the dashes
    for (let s = 1; s < r.length; s++) {
      const [ax, ay, aw, dry] = r[s - 1], [bx, by] = r[s];
      const seg = Math.hypot(bx - ax, by - ay) / kmPx;
      run += seg;
      const i = Math.floor(ax / 0.02), j = Math.floor(ay / 0.02);
      if (i >= 0 && j >= 0 && i < N && j < N && (W[j * N + i] === 3 || W[j * N + i] === 4)) continue;
      if (dry) {
        const wash = aw >= 6, [on, off] = wash ? [6, 3] : [3, 2];
        if ((run - seg / 2) % (on + off) >= on) continue;
        stroke(right, ax / kmPx, ay / kmPx, bx / kmPx, by / kmPx, wash ? 1.5 : 0.8, DRYC);
        continue;
      }
      const w = aw, rad = Math.max(1.0, w / 1000 / kmPx / 2);
      const col = w >= 35 ? [40, 90, 170] : w >= 6 ? [50, 110, 200] : [70, 140, 220];
      stroke(right, ax / kmPx, ay / kmPx, bx / kmPx, by / kmPx, rad, col);
    }
  }

}
if (flags.includes("--grid")) for (let t = 1; t < count; t++) {
  const p = Math.round(t / kmPx);
  for (let s = 0; s < PX; s += 3) for (const q of [(s * PX + p) * 3, (p * PX + s) * 3]) { right[q] = 220; right[q + 1] = 40; right[q + 2] = 40; }
}

let out = right, TW = PX;
if (flags.includes("--compare")) {
  const gdir = join(OUT, "global_" + code);
  execFileSync(EXE, ["global", code, gdir]);
  const gm = JSON.parse(readFileSync(join(gdir, "meta.json"), "utf8"));
  const gb = readFileSync(join(gdir, "e.f32")), GE = new Float32Array(gb.buffer, gb.byteOffset, gb.length / 4);
  const gsea = new Uint8Array(readFileSync(join(gdir, "sea.u8"))), glake = new Uint8Array(readFileSync(join(gdir, "lake.u8")));
  const GA = (() => { const b = readFileSync(join(gdir, "area.f32")); return new Float32Array(b.buffer, b.byteOffset, b.length / 4); })();
  const gkm = gm.m / 1000, gn = Math.round(count / gkm), gi0 = Math.round(x0 / gkm), gj0 = Math.round(y0 / gkm);
  const sub = new Float32Array(gn * gn), sw = new Uint8Array(gn * gn);
  for (let j = 0; j < gn; j++) for (let i = 0; i < gn; i++) {
    const k = (gj0 + j) * gm.n + gi0 + i;
    sub[j * gn + i] = GE[k];
    sw[j * gn + i] = gsea[k] ? 4 : glake[k] ? 3 : GA[k] >= 1 ? 1 : 0;
  }
  const left = drawTerrain(sub, (k) => (sw[k] === 1 ? 0 : sw[k]), gn, gkm, true);
  for (let k = 0; k < gn * gn; k++) if (sw[k] === 1) {
    const i = k % gn, j = Math.floor(k / gn), s = PX / gn;
    stroke(left, (i + 0.5) * s, (j + 0.5) * s, (i + 0.5) * s, (j + 0.5) * s, 1, [70, 140, 220]);
  }
  TW = 2 * PX + 8;
  out = new Uint8Array(TW * PX * 3).fill(255);
  for (let y = 0; y < PX; y++) { out.set(left.subarray(y * PX * 3, (y + 1) * PX * 3), y * TW * 3); out.set(right.subarray(y * PX * 3, (y + 1) * PX * 3), (y * TW + PX + 8) * 3); }
}
// TILES_OUT=<file> writes the picture there (several renders of one window at once)
const path = process.env.TILES_OUT || join(OUT, `tiles_${code}_${x0}_${y0}_${count}${flags.includes("--compare") ? "_compare" : ""}.png`);
writePng(path, TW, PX, out);
console.log(path);
