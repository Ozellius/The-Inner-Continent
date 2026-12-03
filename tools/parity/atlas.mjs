// Runs the Biome Atlas prototype's own world generator (genWorld) outside the browser,
// for the M1 parity checks. The code is read from reference/prototypes/biomes.html
// (read-only, never edited) and run as is.
//
// World settings are written as the Atlas sheet code without its tile part:
//   S100_R3_T10_P900_C1_W1_Acollision_D0.85
//   S size (km)  R relief  T base temperature (°C)  P base rain (mm)  C coast (1/0)
//   W world seed  A tectonic setting (auto, stable, collision, subduction, rift)  D diversity (0..1)

import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const ATLAS = join(ROOT, "reference", "prototypes", "biomes.html");

/** Lines of the Atlas from the first line that starts with `from` up to (not including) the first after it that starts with `to`. */
function slice(lines, from, to) {
  const a = lines.findIndex((l) => l.startsWith(from));
  const b = lines.findIndex((l, i) => i > a && l.startsWith(to));
  if (a < 0 || b < 0) throw new Error(`Atlas markers not found: ${from} .. ${to}`);
  return lines.slice(a, b).join("\n");
}

let cached = null;
function atlasCode() {
  if (cached) return cached;
  const lines = readFileSync(ATLAS, "utf8").split("\n");
  const biomes = slice(lines, "  var B = [", "  var FAM = ");
  const byId = lines.find((l) => l.startsWith("  var byId = {}; B.forEach"));
  const noise = slice(lines, "  function h2(i, j, s)", "  var ov = {");
  const world = slice(lines, "  function erode(", "  function paintOverview()");
  cached = [biomes, byId, noise, world].join("\n");
  return cached;
}

export function parseSettings(code) {
  const m = {};
  for (const part of String(code).trim().split("_")) if (part.length > 1) m[part[0]] = part.slice(1);
  for (const key of "SRTPCWAD") if (!(key in m)) throw new Error(`world settings ${code}: ${key} is missing`);
  return {
    st: { S: +m.S, R: +m.R, T0: +m.T, P0: +m.P, coast: +m.C, base: 0 },
    ov: { seed: +m.W, set: m.A, div: +m.D },
  };
}

/** The Atlas world for these settings: the object genWorld returns. */
export function atlasWorld(code) {
  const { st, ov } = parseSettings(code);
  const run = new Function("st", "ov", atlasCode() + "\nreturn genWorld();");
  return run(st, ov);
}
