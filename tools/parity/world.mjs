// M1 parity check of the world sheet: the Rust port against the Biome Atlas prototype.
//
//   node tools/parity/world.mjs [--pictures] [world settings ...]
//
// With no settings, checks the 20 fixed worlds of tools/parity/worlds.txt (the M1 gate).
// For each world: runs the Atlas genWorld in Node and the Rust generator (target/release/worldgen),
// compares them cell by cell, prints one line, and with --pictures writes
// target/parity/<settings>.png: Atlas | Rust | differences (red: sea or leading biome differ).
// Exit code 1 if any world is outside the tolerances below.

import { readFileSync, mkdirSync, existsSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { atlasWorld } from "./atlas.mjs";
import { overviewPixels, writePng, sideBySide } from "./render.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const OUT = join(ROOT, "target", "parity");
const EXE = join(ROOT, "target", "release", process.platform === "win32" ? "worldgen.exe" : "worldgen");

// Tolerances: how far the port may drift from the Atlas. The math library and the browser can
// differ in the last digit of a few functions; the shares below absorb that and nothing more.
const TOL = {
  heightM: 1, // a cell's height may differ by at most 1 m ...
  heightShare: 0.002, // ... except in at most 0.2 % of cells
  seaShare: 0.001, // land/sea differs in at most 0.1 % of cells
  biomeShare: 0.005, // leading biome differs in at most 0.5 % of land cells
  riverShare: 0.005, // river / no river differs in at most 0.5 % of cells
};

function readDump(dir) {
  const meta = JSON.parse(readFileSync(join(dir, "meta.json"), "utf8"));
  const f32 = (n) => { const b = readFileSync(join(dir, n + ".f32")); return new Float32Array(b.buffer, b.byteOffset, b.length / 4); };
  const u8 = (n) => new Uint8Array(readFileSync(join(dir, n + ".u8")));
  const i32 = (n) => { const b = readFileSync(join(dir, n + ".i32")); return new Int32Array(b.buffer, b.byteOffset, b.length / 4); };
  return { N: meta.n, kmpp: meta.kmpp, setting: meta.setting, volc: meta.volc, trend: meta.trend, accT: meta.accT, cand: meta.cand, edifices: meta.edifices,
    E: f32("e"), T: f32("t"), P: f32("p"), ASP: f32("asp"), acc: f32("acc"), VH: f32("vh"), W: f32("w"), sea: u8("sea"), lith: u8("lith"), down: i32("down") };
}

function dominant(d, k) { const nc = d.cand.length; let m = 0; for (let c = 1; c < nc; c++) if (d.W[k * nc + c] > d.W[k * nc + m]) m = c; return d.cand[m]; }

function compare(a, r) {
  const NN = a.N * a.N, out = { problems: [] };
  if (a.N !== r.N) { out.problems.push(`size ${a.N} vs ${r.N}`); return out; }
  if (a.setting !== r.setting) out.problems.push(`setting ${a.setting} vs ${r.setting}`);
  if (JSON.stringify(a.volc) !== JSON.stringify(r.volc)) out.problems.push(`volcanism ${a.volc} vs ${r.volc}`);
  if (a.ED.length !== r.edifices) out.problems.push(`volcanoes ${a.ED.length} vs ${r.edifices}`);
  const aCand = a.cand.map((b) => b.id);
  if (aCand.join() !== r.cand.join()) out.problems.push(`biomes ${aCand} vs ${r.cand}`);
  let hMax = 0, hOver = 0, seaDiff = 0, land = 0, biomeDiff = 0, rivDiff = 0, tMax = 0, pRel = 0, lithDiff = 0;
  for (let k = 0; k < NN; k++) {
    const dh = Math.abs(a.E[k] - r.E[k]) * 1000; hMax = Math.max(hMax, dh); if (dh > TOL.heightM) hOver++;
    if (a.sea[k] !== r.sea[k]) { seaDiff++; continue; }
    if (a.sea[k]) continue;
    land++;
    tMax = Math.max(tMax, Math.abs(a.T[k] - r.T[k]));
    pRel = Math.max(pRel, Math.abs(a.P[k] - r.P[k]) / Math.max(1, a.P[k]));
    if (a.lith[k] !== r.lith[k]) lithDiff++;
    if ((a.acc[k] > a.accT) !== (r.acc[k] > r.accT)) rivDiff++;
    if (aCand.join() === r.cand.join() && dominant({ ...a, cand: aCand }, k) !== dominant(r, k)) biomeDiff++;
  }
  // bit-exact: every stored value identical (the expected case: same algorithm, same math)
  let exact = a.N === r.N;
  for (const f of ["E", "T", "P", "ASP", "acc", "VH", "W", "sea", "lith", "down"]) {
    const x = a[f], y = r[f];
    if (!x || !y || x.length !== y.length) { exact = false; break; }
    for (let k = 0; k < x.length && exact; k++) if (x[k] !== y[k] && !(Number.isNaN(x[k]) && Number.isNaN(y[k]))) exact = false;
  }
  out.exact = exact;
  Object.assign(out, { hMax, hShare: hOver / NN, seaShare: seaDiff / NN, biomeShare: biomeDiff / Math.max(1, land), riverShare: rivDiff / Math.max(1, land), tMax, pRel, lithShare: lithDiff / Math.max(1, land) });
  if (out.hShare > TOL.heightShare) out.problems.push(`height off by more than ${TOL.heightM} m in ${(out.hShare * 100).toFixed(2)} % of cells (max ${hMax.toFixed(1)} m)`);
  if (out.seaShare > TOL.seaShare) out.problems.push(`land/sea differs in ${(out.seaShare * 100).toFixed(2)} % of cells`);
  if (out.biomeShare > TOL.biomeShare) out.problems.push(`leading biome differs in ${(out.biomeShare * 100).toFixed(2)} % of land`);
  if (out.riverShare > TOL.riverShare) out.problems.push(`rivers differ in ${(out.riverShare * 100).toFixed(2)} % of land`);
  return out;
}

function pictures(code, a, r, colours) {
  const N = a.N, aCand = a.cand.map((b) => b.id);
  const pa = overviewPixels({ ...a, cand: aCand }, colours), pr = overviewPixels(r, colours), pd = new Uint8Array(N * N * 3);
  for (let k = 0; k < N * N; k++) {
    const bad = a.sea[k] !== r.sea[k] || (!a.sea[k] && dominant({ ...a, cand: aCand }, k) !== dominant(r, k));
    const g = a.sea[k] ? 200 : 235;
    pd[k * 3] = bad ? 220 : g; pd[k * 3 + 1] = bad ? 30 : g; pd[k * 3 + 2] = bad ? 30 : g;
  }
  const scale = N <= 100 ? 4 : N <= 200 ? 2 : 1, img = sideBySide([pa, pr, pd], N, scale);
  writePng(join(OUT, code + ".png"), img.W, img.H, img.rgb);
}

const args = process.argv.slice(2), withPictures = args.includes("--pictures");
let codes = args.filter((x) => !x.startsWith("--"));
if (!codes.length) codes = readFileSync(join(ROOT, "tools", "parity", "worlds.txt"), "utf8").split("\n").map((l) => l.trim()).filter((l) => l && !l.startsWith("#"));
if (!existsSync(EXE)) { console.error(`build the generator first: cargo build --release --bin worldgen (${EXE} not found)`); process.exit(2); }
mkdirSync(OUT, { recursive: true });
const colours = Object.fromEntries(JSON.parse(readFileSync(join(ROOT, "data", "game", "world", "atlas_biomes.json"), "utf8")).map((b) => [b.id, b.map_colour]));
let failed = 0;
for (const code of codes) {
  const dir = join(OUT, code);
  execFileSync(EXE, ["dump", code, dir]);
  const a = atlasWorld(code), r = readDump(dir), c = compare(a, r);
  const line = `${code}  ${a.setting}  ${c.exact ? "bit-exact" : "within tolerance"}  height max ${c.hMax?.toFixed(2)} m  sea ${(c.seaShare * 100).toFixed(2)} %  biome ${(c.biomeShare * 100).toFixed(2)} %  river ${(c.riverShare * 100).toFixed(2)} %  rock ${(c.lithShare * 100).toFixed(2)} %  T ${c.tMax?.toFixed(3)} °C  P ${(c.pRel * 100).toFixed(3)} %`;
  if (c.problems.length) { failed++; console.log(`FAIL ${line}\n     ${c.problems.join("\n     ")}`); } else console.log(`ok   ${line}`);
  if (withPictures) pictures(code, a, r, colours);
}
console.log(`${codes.length - failed} of ${codes.length} worlds match the Atlas`);
process.exit(failed ? 1 : 0);
