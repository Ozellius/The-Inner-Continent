// Colours of the forest stands and meadows through the year (M1 step 2c-5; user, 19 and 29 Nov),
// for the review pictures. Ported from the vegetation colours render
// (reference/prototypes/render/vegetation_colours.html): each tree follows its species' calendar
// (data/game/world/tree_calendar.json, shrub_calendar.json for shrubs), later in spring and earlier in autumn where it is colder
// and on north slopes (season_rules.json), with a small offset per tree; the ground under it takes the stand's mix.
import { readFileSync } from "node:fs";
import { join } from "node:path";

const hex = (s) => [1, 3, 5].map((i) => parseInt(s.slice(i, i + 2), 16));
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const mix = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
const CONIFER = 1, BROADLEAF = 0, TROPICAL = 2;

export function season(root, day) {
  const read = (f) => JSON.parse(readFileSync(join(root, "data", "game", "world", f), "utf8"));
  const rule = {};
  for (const r of read("season_rules.json")) rule[r.id] = r.value;
  const plant = (t) => ({
    form: t.form === "conifer" ? CONIFER : t.form === "tropical" ? TROPICAL : BROADLEAF, ever: t.evergreen,
    bud: t.bud, turn: t.turn, peak: t.peak, fall: t.fall,
    spring: t.spring_colour && hex(t.spring_colour), summer: hex(t.summer_colour), autumn: t.autumn_colour && hex(t.autumn_colour), bare: hex(t.bare_colour),
    show: t.show_colour && { from: t.show_from, to: t.show_to, colour: hex(t.show_colour) },
  });
  const mixes = (calendar, file) => {
    const plants = {};
    for (const t of read(calendar)) plants[t.id] = plant(t);
    return read(file).map((s) => {
      const m = (s.species_mix || "").split(";").map((p) => p.trim()).filter(Boolean).map((p) => { const [id, w] = p.split(":"); return [plants[id], +w]; });
      const sum = m.reduce((a, b) => a + b[1], 0);
      return { id: s.id, mix: m.map(([t, w]) => [t, w / sum]) };
    });
  };
  const stands = mixes("tree_calendar.json", "forest_stands.json");
  const shrubs = mixes("shrub_calendar.json", "shrub_stands.json");
  const grassKeys = read("ground_calendar.json").filter((r) => r.cover === "grass").map((r) => ({ day: r.day, move: r.days_moved_per_day_late, colour: hex(r.colour) }));
  const grassSummer = grassKeys.reduce((a, b) => (Math.abs(b.day - 190) < Math.abs(a.day - 190) ? b : a)).colour;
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
  // how much of its flowers or berries a plant shows on the day, 0 to 1
  function shows(s, shift) {
    if (!s.show) return 0;
    const a = s.show.from + (s.show.from < 183 ? shift : -shift), b = s.show.to + (s.show.to < 183 ? shift : -shift);
    return clamp((day - a) / 8 + 1, 0, 1) * clamp((b - day) / 8 + 1, 0, 1);
  }
  // meadow colours (ground calendar): the change from its summer colour
  function grass(shift) {
    let d0 = -1e9, c0 = grassKeys[0].colour;
    let c = null;
    for (const k of grassKeys) {
      const d = Math.max(k.day + k.move * shift, d0 + 1);
      if (c === null && day < d) c = d0 < 0 ? k.colour : mix(c0, k.colour, (day - d0) / (d - d0));
      d0 = d; c0 = k.colour;
    }
    return (c || c0).map((v, i) => v - grassSummer[i]);
  }
  const memo = new Map();
  const cached = (key, f) => { let v = memo.get(key); if (!v) memo.set(key, (v = f())); return v; };
  // days of delay from the mean temperature and the facing
  const delay = (t, north) => clamp((rule.reference_warmth - t) * rule.days_per_degree, -rule.days_early_max, rule.days_late_max) + rule.days_north * north;
  return {
    delay, rule,
    /** The species of one tree (or shrub) of a stand, from a draw u in [0, 1). */
    pick(stand, u, bush = false) {
      const at = (bush ? shrubs : stands)[stand], m = at ? at.mix : [];
      for (const [t, w] of m) { if (u < w) return t; u -= w; }
      return m.length ? m[0][0] : null;
    },
    /** A tree symbol's colour: the leaf's, lightened to the map's tone. */
    symbol: (tree, shift) => mix(leaf(tree, shift), [168, 182, 148], 0.3),
    /** The ground under a stand: how far its colour moves from the plain summer forest tint. */
    under: (stand, shift) => cached(stand * 1000 + Math.round(shift) + 500, () => {
      const c = [0, 0, 0];
      for (const [t, w] of stands[stand].mix) leaf(t, shift).forEach((v, i) => { c[i] += v * w; });
      return [c[0] - 80, c[1] - 126, c[2] - 64].map((v) => v * rule.share_forest);
    }),
    /** The ground under shrubs: their colour of the day, and how strongly it shows (0 in their
     * summer green: the more they have turned, the more). */
    scrub: (stand, shift) => cached("b" + (stand * 1000 + Math.round(shift) + 500), () => {
      const c = [0, 0, 0];
      let m = 0, show = 0;
      for (const [t, w] of shrubs[stand].mix) {
        const q = shows(t, shift), l = leaf(t, shift), l2 = q ? mix(l, t.show.colour, q * 0.5) : l;
        m += w * Math.min(1, Math.hypot(...l.map((v, i) => v - t.summer[i])) / 110);
        show += w * q;
        mix(l2, [255, 240, 200], 0.25).forEach((v, i) => { c[i] += w * v; }); // (paper tone)
      }
      return [c, Math.min(0.6, m * rule.share_shrub + show * rule.share_show)];
    }),
    /** A shrub symbol's colour; `u` in [0, 1) says whether this one is seen in flower or fruit. */
    bush: (s, shift, u) => mix(u < 0.5 * shows(s, shift) ? s.show.colour : leaf(s, shift), [168, 182, 148], 0.2),
    grass: (shift) => cached("g" + Math.round(shift), () => grass(shift)),
  };
}
