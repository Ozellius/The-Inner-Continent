// Draws worlds side by side for a visual review, from the Rust generator only.
//
//   node tools/parity/look.mjs [--grain] <picture.png> <world settings> [world settings ...]
//
// --grain draws the structural grain (v2) over each map: a short dark stroke along the direction
// ridges run, wherever that direction is clear.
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

const argv = process.argv.slice(2), withGrain = argv.includes("--grain");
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
  return { N: meta.n, kmpp: meta.kmpp, accT: meta.accT, cand: meta.cand, E: f32("e"), T: f32("t"), P: f32("p"), acc: f32("acc"), W: f32("w"), sea: u8("sea"), lake, grain, grainK };
}

const worlds = codes.map((code) => {
  const dir = join(OUT, code);
  execFileSync(EXE, ["dump", code, dir]);
  return readDump(dir);
});
const N = worlds[0].N;
if (worlds.some((w) => w.N !== N)) { console.error("all worlds must have the same grid size"); process.exit(2); }
const scale = N <= 100 ? 4 : N <= 200 ? 2 : 1;
// strokes along the grain, every `step` cells, length and darkness by how clear it is
function drawGrain(px, w) {
  const step = Math.max(4, Math.round(N / 40));
  for (let j = step >> 1; j < N; j += step) for (let i = step >> 1; i < N; i += step) {
    const k = j * N + i, c = w.grainK[k];
    if (w.sea[k] || c < 0.3) continue;
    const a = w.grain[k], L = step * 0.45 * Math.min(1, c * 1.3);
    for (let t = -L; t <= L; t += 0.25) {
      const x = Math.round(i + t * Math.cos(a)), y = Math.round(j + t * Math.sin(a));
      if (x < 0 || y < 0 || x >= N || y >= N) continue;
      const q = (y * N + x) * 3; px[q] = 30; px[q + 1] = 30; px[q + 2] = 30;
    }
  }
  return px;
}
const img = sideBySide(worlds.map((w) => { const px = overviewPixels(w, colours); return withGrain && w.grain ? drawGrain(px, w) : px; }), N, scale);
const path = join(OUT, name);
writePng(path, img.W, img.H, img.rgb);
console.log(path);
