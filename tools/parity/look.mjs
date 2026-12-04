// Draws worlds side by side for a visual review, from the Rust generator only.
//
//   node tools/parity/look.mjs [--grain] [--strike] <picture.png> <world settings> [world settings ...]
//
// --grain draws the structural grain (v2) over each map: a short dark stroke along the direction
// ridges run, wherever that direction is clear. --strike draws the tectonic strike the same way.
// With both, each world is drawn twice: grain, then strike.
//
// Settings in the Atlas notation, with an optional generator version in front:
// S200_R3_T26_P2600_C1_W10_Arift_D1 (version 1) next to G2_S200_R3_T26_P2600_C1_W10_Arift_D1_Y0.5
// (version 2 adds Y, the age diversity).
// Build first: cargo build --release --bin worldgen. Picture written under target/parity/.

import { readFileSync, mkdirSync, existsSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { overviewPixels, writePng, sideBySide } from "./render.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const OUT = join(ROOT, "target", "parity");
const EXE = join(ROOT, "target", "release", process.platform === "win32" ? "worldgen.exe" : "worldgen");

const argv = process.argv.slice(2), withGrain = argv.includes("--grain"), withStrike = argv.includes("--strike");
const [name, ...codes] = argv.filter((a) => !a.startsWith("--"));
if (!name || !codes.length) { console.error("usage: node tools/parity/look.mjs <picture.png> <world settings> ..."); process.exit(2); }
mkdirSync(OUT, { recursive: true });
const colours = Object.fromEntries(JSON.parse(readFileSync(join(ROOT, "data", "game", "world", "atlas_biomes.json"), "utf8")).map((b) => [b.id, b.map_colour]));

function readDump(dir) {
  const meta = JSON.parse(readFileSync(join(dir, "meta.json"), "utf8"));
  const f32 = (n) => { const b = readFileSync(join(dir, n + ".f32")); return new Float32Array(b.buffer, b.byteOffset, b.length / 4); };
  const u8 = (n) => new Uint8Array(readFileSync(join(dir, n + ".u8")));
  const lake = existsSync(join(dir, "lake.u8")) ? u8("lake") : undefined;
  const grain = existsSync(join(dir, "grain.f32")) ? f32("grain") : undefined;
  const grainK = existsSync(join(dir, "grain_k.f32")) ? f32("grain_k") : undefined;
  const strike = existsSync(join(dir, "strike.f32")) ? f32("strike") : undefined;
  const strikeK = existsSync(join(dir, "strike_k.f32")) ? f32("strike_k") : undefined;
  return { N: meta.n, kmpp: meta.kmpp, accT: meta.accT, cand: meta.cand, E: f32("e"), T: f32("t"), P: f32("p"), acc: f32("acc"), W: f32("w"), sea: u8("sea"), lake, grain, grainK, strike, strikeK };
}

const worlds = codes.map((code) => {
  const dir = join(OUT, code);
  execFileSync(EXE, ["dump", code, dir]);
  return readDump(dir);
});
const N = worlds[0].N;
if (worlds.some((w) => w.N !== N)) { console.error("all worlds must have the same grid size"); process.exit(2); }
const strokes = withGrain || withStrike;
// with strokes, panels are drawn at 600 px so the strokes stay readable
const scale = strokes ? Math.max(1, Math.round(600 / N)) : N <= 100 ? 4 : N <= 200 ? 2 : 1;
function enlarge(px) {
  const M = N * scale, out = new Uint8Array(M * M * 3);
  for (let y = 0; y < M; y++) for (let x = 0; x < M; x++) {
    const s = (((y / scale) | 0) * N + ((x / scale) | 0)) * 3, d = (y * M + x) * 3;
    out[d] = px[s]; out[d + 1] = px[s + 1]; out[d + 2] = px[s + 2];
  }
  return out;
}
// strokes along a direction field, on a grid of about 30 × 30, length by how clear it is
function drawGrain(px, w, dir = w.grain, clear = w.grainK) {
  const M = N * scale, img = enlarge(px), step = M / 30;
  for (let gy = 0; gy < 30; gy++) for (let gx = 0; gx < 30; gx++) {
    const cx = (gx + 0.5) * step, cy = (gy + 0.5) * step;
    const i = Math.min(N - 1, (cx / scale) | 0), j = Math.min(N - 1, (cy / scale) | 0), k = j * N + i, c = clear[k];
    if (w.sea[k] || c < 0.15) continue;
    const a = dir[k], L = step * 0.42 * Math.min(1, c * 1.2), v = c > 0.5 ? 20 : 70;
    for (let t = -L; t <= L; t += 0.5) {
      const x = Math.round(cx + t * Math.cos(a)), y = Math.round(cy + t * Math.sin(a));
      for (const [ox, oy] of [[0, 0], [1, 0], [0, 1]]) {
        const X = x + ox, Y = y + oy;
        if (X < 0 || Y < 0 || X >= M || Y >= M) continue;
        const q = (Y * M + X) * 3; img[q] = v; img[q + 1] = v; img[q + 2] = v;
      }
    }
  }
  return img;
}
const panels = worlds.flatMap((w) => {
  const out = [];
  if (withGrain && w.grain) out.push(drawGrain(overviewPixels(w, colours), w));
  if (withStrike && w.strike) out.push(drawGrain(overviewPixels(w, colours), w, w.strike, w.strikeK));
  return out.length ? out : [overviewPixels(w, colours)];
});
const img = strokes ? sideBySide(panels, N * scale, 1) : sideBySide(panels, N, scale);
const path = join(OUT, name);
writePng(path, img.W, img.H, img.rgb);
console.log(path);
