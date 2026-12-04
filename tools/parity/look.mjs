// Draws worlds side by side for a visual review, from the Rust generator only.
//
//   node tools/parity/look.mjs <picture.png> <world settings> [world settings ...]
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

const [name, ...codes] = process.argv.slice(2);
if (!name || !codes.length) { console.error("usage: node tools/parity/look.mjs <picture.png> <world settings> ..."); process.exit(2); }
mkdirSync(OUT, { recursive: true });
const colours = Object.fromEntries(JSON.parse(readFileSync(join(ROOT, "data", "game", "world", "atlas_biomes.json"), "utf8")).map((b) => [b.id, b.map_colour]));

function readDump(dir) {
  const meta = JSON.parse(readFileSync(join(dir, "meta.json"), "utf8"));
  const f32 = (n) => { const b = readFileSync(join(dir, n + ".f32")); return new Float32Array(b.buffer, b.byteOffset, b.length / 4); };
  const u8 = (n) => new Uint8Array(readFileSync(join(dir, n + ".u8")));
  const lake = existsSync(join(dir, "lake.u8")) ? u8("lake") : undefined;
  return { N: meta.n, kmpp: meta.kmpp, accT: meta.accT, cand: meta.cand, E: f32("e"), T: f32("t"), P: f32("p"), acc: f32("acc"), W: f32("w"), sea: u8("sea"), lake };
}

const worlds = codes.map((code) => {
  const dir = join(OUT, code);
  execFileSync(EXE, ["dump", code, dir]);
  return readDump(dir);
});
const N = worlds[0].N;
if (worlds.some((w) => w.N !== N)) { console.error("all worlds must have the same grid size"); process.exit(2); }
const scale = N <= 100 ? 4 : N <= 200 ? 2 : 1;
const img = sideBySide(worlds.map((w) => overviewPixels(w, colours)), N, scale);
const path = join(OUT, name);
writePng(path, img.W, img.H, img.rgb);
console.log(path);
