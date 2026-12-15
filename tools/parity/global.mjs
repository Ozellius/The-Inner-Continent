// Draws the global pass (the world at 100 m) for review: height tints with hillshade, sea,
// lakes (blue, salt pale), and rivers by class (design water table): brooks light and thin,
// rivers and bigger darker; streams that run only part of the year dashed, paler.
//
//   node tools/parity/global.mjs <world settings> [x0 y0 size]   (window in km, optional)
//   add --contour to orient the ground by the old contour grain, --compare for contour | strike,
//   --before=<other worldgen executable> for that generator's pass | this one (before and after a change)
//
// Writes target/parity/global_<settings>.png. Build first: cargo build --release --bin worldgen.

import { readFileSync, mkdirSync, existsSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { writePng } from "./render.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const OUT = join(ROOT, "target", "parity");
const EXE = join(ROOT, "target", "release", process.platform === "win32" ? "worldgen.exe" : "worldgen");
const flags = process.argv.slice(2).filter((a) => a.startsWith("--"));
const [code, wx0, wy0, wsz] = process.argv.slice(2).filter((a) => !a.startsWith("--"));
const before = flags.find((f) => f.startsWith("--before="))?.slice(9);
const modes = flags.includes("--compare") ? ["contour", "strike"] : before ? ["before", "strike"] : [flags.includes("--contour") ? "contour" : "strike"];
if (!code) { console.error("usage: node tools/parity/global.mjs <world settings> [x0 y0 size km]"); process.exit(2); }
mkdirSync(OUT, { recursive: true });
const STOPS = [[0, [120, 160, 100]], [0.3, [170, 185, 120]], [0.8, [200, 180, 130]], [1.5, [170, 150, 130]], [2.2, [185, 180, 175]], [3.0, [220, 220, 222]]];
function tint(h) {
  for (let s = 1; s < STOPS.length; s++) if (h < STOPS[s][0]) { const [a, ca] = STOPS[s - 1], [b, cb] = STOPS[s], t = (h - a) / (b - a); return ca.map((v, i) => v + (cb[i] - v) * t); }
  return STOPS[STOPS.length - 1][1];
}

function draw(mode) {
const dir = join(OUT, "global_" + code + (mode === "strike" ? "" : "_" + mode));
if (mode === "before") execFileSync(before, ["global", code, dir]);
else execFileSync(EXE, ["global", code, dir, ...(mode === "strike" ? [] : [mode])]);
const meta = JSON.parse(readFileSync(join(dir, "meta.json"), "utf8"));
const f32 = (n) => { const b = readFileSync(join(dir, n + ".f32")); return new Float32Array(b.buffer, b.byteOffset, b.length / 4); };
const u8 = (n) => new Uint8Array(readFileSync(join(dir, n + ".u8")));
const N = meta.n, km = meta.m / 1000, E = f32("e"), Q = f32("q"), A = f32("area"), FL = existsSync(join(dir, "flow.f32")) ? f32("flow") : null, sea = u8("sea"), lake = u8("lake");

// the window to draw, in cells
const x0 = wx0 ? Math.round(+wx0 / km) : 0, y0 = wy0 ? Math.round(+wy0 / km) : 0;
const S = wsz ? Math.min(N - Math.max(x0, y0), Math.round(+wsz / km)) : N;
const scale = Math.max(1, Math.floor(1000 / S));

const W = S * scale, rgb = new Uint8Array(W * W * 3);
for (let j = 0; j < S; j++) for (let i = 0; i < S; i++) {
  const gi = x0 + i, gj = y0 + j, k = gj * N + gi;
  let c;
  if (sea[k]) c = [62, 108, 160];
  else if (lake[k]) c = lake[k] === 2 ? [225, 220, 200] : [110, 165, 215];
  else {
    c = tint(E[k]);
    const ex = E[gj * N + Math.min(N - 1, gi + 1)] - E[gj * N + Math.max(0, gi - 1)];
    const ey = E[Math.min(N - 1, gj + 1) * N + gi] - E[Math.max(0, gj - 1) * N + gi];
    // Lambert shading, light from the north-west at 45°, true slopes: 1 on flat ground
    const gx = ex / (2 * km), gy = ey / (2 * km), L = [-0.5, -0.5, 0.7071];
    const dot = (-gx * L[0] - gy * L[1] + L[2]) / Math.sqrt(gx * gx + gy * gy + 1);
    const sh = Math.max(0.35, Math.min(1.45, dot / L[2]));
    c = c.map((v) => v * sh);
    const w = 1.6 * Math.sqrt(Math.max(0, Q[k])); // channel width, m
    // big rivers drawn wider (1 cell either side from 35 m, 2 from 80 m), so their size shows
    let big = false;
    for (let dj = -2; dj <= 2 && !big; dj++) for (let di = -2; di <= 2 && !big; di++) {
      const ii = gi + di, jj = gj + dj; if (ii < 0 || jj < 0 || ii >= N || jj >= N) continue;
      const k2 = jj * N + ii, w2 = 1.6 * Math.sqrt(Math.max(0, Q[k2])), r = w2 >= 80 ? 2 : w2 >= 35 ? 1 : 0;
      if (A[k2] >= 1 && !sea[k2] && r > 0 && Math.hypot(di, dj) <= r + 0.2) big = true;
    }
    // a stream that runs only part of the year (flow under 1) is drawn dashed, in a paler blue
    // (G6 review, 15 Dec: the overview did not show seasonal rivers)
    const seas = FL && FL[k] < 1, dash = (gi + gj) % 3 === 0;
    if (big) c = seas ? (dash ? c : [120, 165, 210]) : [40, 90, 170];
    else if (A[k] >= 1) {
      if (seas && (w >= 6 || A[k] >= 4)) { if (!dash) c = c.map((v, t) => v * 0.35 + [120, 165, 210][t] * 0.65); }
      else if (w >= 35) c = [40, 90, 170];
      else if (w >= 6) c = [60, 120, 200];
      else if (A[k] >= 4) c = c.map((v, t) => v * 0.55 + [90, 150, 220][t] * 0.45);
    }
  }
  for (let b = 0; b < scale; b++) for (let a = 0; a < scale; a++) {
    const q = ((j * scale + b) * W + i * scale + a) * 3;
    rgb[q] = Math.min(255, c[0]); rgb[q + 1] = Math.min(255, c[1]); rgb[q + 2] = Math.min(255, c[2]);
  }
}
return { W, rgb, info: `${N}×${N} cells of ${meta.m} m` };
}

const parts = modes.map(draw);
const W = parts[0].W, GAP = parts.length > 1 ? 8 : 0, TW = W * parts.length + GAP * (parts.length - 1);
const out = new Uint8Array(TW * W * 3).fill(255);
parts.forEach((p, n) => { for (let y = 0; y < W; y++) out.set(p.rgb.subarray(y * W * 3, (y + 1) * W * 3), (y * TW + n * (W + GAP)) * 3); });
const tag = before ? "_before_after" : modes.length > 1 ? "_compare" : modes[0] === "strike" ? "" : "_" + modes[0];
const path = join(OUT, `global_${code}${tag}${wx0 ? `_${wx0}_${wy0}_${wsz}` : ""}.png`);
writePng(path, TW, W, out);
console.log(path, parts[0].info);
