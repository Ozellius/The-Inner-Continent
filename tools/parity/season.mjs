// Colours of the forest stands and meadows through the year (M1 step 2c-5; user, 19 and 29 Nov),
// for the review pictures. Ported from the vegetation colours render
// (reference/prototypes/render/vegetation_colours.html): each tree follows its species' calendar
// (data/game/world/tree_calendar.json), later in spring and earlier in autumn where it is colder
// and on north slopes, with a small offset per tree; the ground under it takes the stand's mix.
import { readFileSync } from "node:fs";
import { join } from "node:path";

const hex = (s) => [1, 3, 5].map((i) => parseInt(s.slice(i, i + 2), 16));
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const mix = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
const CONIFER = 1, BROADLEAF = 0, TROPICAL = 2;

export function season(root, day) {
  const read = (f) => JSON.parse(readFileSync(join(root, "data", "game", "world", f), "utf8"));
  const trees = {};
  for (const t of read("tree_calendar.json")) trees[t.id] = {
    form: t.form === "conifer" ? CONIFER : t.form === "tropical" ? TROPICAL : BROADLEAF, ever: t.evergreen,
    bud: t.bud, turn: t.turn, peak: t.peak, fall: t.fall,
    spring: t.spring_colour && hex(t.spring_colour), summer: hex(t.summer_colour), autumn: t.autumn_colour && hex(t.autumn_colour), bare: hex(t.bare_colour),
  };
  const stands = read("forest_stands.json").map((s) => {
    const m = (s.species_mix || "").split(";").map((p) => p.trim()).filter(Boolean).map((p) => { const [id, w] = p.split(":"); return [trees[id], +w]; });
    const sum = m.reduce((a, b) => a + b[1], 0);
    return { id: s.id, mix: m.map(([t, w]) => [t, w / sum]) };
  });
  // a tree's colour on the day, `shift` days late in spring and early in autumn
  function leaf(s, shift) {
    if (s.ever) return mix(s.summer, s.bare, (Math.cos((day - 15) / 365 * 2 * Math.PI) * 0.5 + 0.5) * 0.8);
    const bud = s.bud + shift, turn = s.turn - shift, peak = s.peak - shift, fall = s.fall - shift;
    if (day < bud - 6) return s.bare;
    if (day < bud + 8) return mix(s.bare, s.spring, (day - bud + 6) / 14);
    if (day < turn && day < bud + 40) return mix(s.spring, s.summer, (day - bud - 8) / 32);
    if (day < turn) return s.summer;
    if (day < peak) return mix(s.summer, s.autumn, (day - turn) / (peak - turn));
    if (day < fall) return mix(s.autumn, s.bare, Math.pow((day - peak) / (fall - peak), 1.6));
    return s.bare;
  }
  // meadow colours (grass calendar): the change from its summer colour
  function grass(shift) {
    const sp = [214, 232, 180], sm = [198, 222, 160], straw = [222, 222, 166], tawny = [214, 198, 150], dull = [206, 200, 176];
    const bud = 100 + shift, dry = 225 - shift * 0.3, aut = Math.max(dry + 10, 280 - shift), win = Math.max(aut + 20, 320 - shift);
    let c;
    if (day < bud) c = dull;
    else if (day < bud + 30) c = mix(dull, sp, (day - bud) / 30);
    else if (day < bud + 60) c = mix(sp, sm, (day - bud - 30) / 30);
    else if (day < dry) c = sm;
    else if (day < aut) c = mix(sm, mix(sm, straw, 0.6), clamp((day - dry) / 25, 0, 1));
    else if (day < win) c = mix(mix(sm, straw, 0.6), tawny, (day - aut) / (win - aut));
    else c = mix(tawny, dull, clamp((day - win) / 30, 0, 1));
    return c.map((v, i) => v - sm[i]);
  }
  const memo = new Map();
  const cached = (key, f) => { let v = memo.get(key); if (!v) memo.set(key, (v = f())); return v; };
  // days of delay from the mean temperature (4 days per 120 m, 0.78 °C) and the facing
  const delay = (t, north) => clamp((8 - t) * 5.1, -32, 40) + 7 * north;
  return {
    delay,
    /** The species of one tree of a stand, from a draw u in [0, 1); of one form if given. */
    pick(stand, u) {
      const m = stands[stand] ? stands[stand].mix : [];
      for (const [t, w] of m) { if (u < w) return t; u -= w; }
      return m.length ? m[0][0] : null;
    },
    /** A tree symbol's colour: the leaf's, lightened to the map's tone. */
    symbol: (tree, shift) => mix(leaf(tree, shift), [168, 182, 148], 0.3),
    /** The ground under a stand: how far its colour moves from the plain summer forest tint. */
    under: (stand, shift) => cached(stand * 1000 + Math.round(shift) + 500, () => {
      const c = [0, 0, 0];
      for (const [t, w] of stands[stand].mix) leaf(t, shift).forEach((v, i) => { c[i] += v * w; });
      return [c[0] - 80, c[1] - 126, c[2] - 64].map((v) => v * 0.36);
    }),
    grass: (shift) => cached("g" + Math.round(shift), () => grass(shift)),
  };
}
