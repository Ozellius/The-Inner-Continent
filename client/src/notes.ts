// What is written on the maps (design, Planning layer, PN0 and Unnamed landmarks; user, 31 Dec,
// TRANSMISSION 607): the player's lines, under their notes, under the names; the same on the live
// map and on the big paper map. Names are in EB Garamond, larger for greater places, and notes in
// IBM Plex Mono. A great place without a name says "Unnamed ...", small and pale. Where they are
// crowded the greater names stay. The core keeps the marks (core/src/game/notes.rs) and says where
// a name can lie (core/src/names.rs).
import type { Ink, Mark, Named, NameRow, Update } from "./api";
import { EDGE } from "./signs";
import { settings } from "./settings";

type Pt = [number, number];

/** One of the two maps, as it is drawn now. */
export interface Sheet {
  g: CanvasRenderingContext2D;
  /** Of a point (km), px. */
  at(x: number, y: number): Pt;
  /** Pixels a km, and the size of the map, px. */
  perKm: number;
  width: number;
  height: number;
  /** Changes a colour for the night, when the page makes the whole sheet brighter. */
  shade(c: string): string;
  night: boolean;
  /** Whether the ground of a point was seen well enough to show what lies there; `far`: as a big
   * shape, from afar. */
  knows(x: number, y: number, far?: boolean): boolean;
  /** Whether a hidden place shows, by its key. */
  found(key: string): boolean;
  /** The places of this map that can bear a name. */
  named: Named[];
}
/** What was drawn on a map, for the pointer. */
interface Spot {
  mark?: Mark;
  place?: Named;
  /** The middles of its letters or its box, with their half sizes; the points of a line. */
  boxes: [number, number, number, number][];
  line?: Pt[];
}
export interface Hit {
  mark?: Mark;
  place?: Named;
}

/** The sizes of the names by rank, px: those the player gave, and "Unnamed ...". */
const GIVEN = [27, 23, 20, 17.5, 16];
const UNNAMED = [17, 16, 15, 14, 14];
/** A rank shows from so many pixels a km on. */
const FROM = [0, 4, 9, 22, 45];
export const NOTE_PX = 14;
const LINE_PX = 2.4;
const NAMES = '"EB Garamond", Georgia, serif';
const NOTES = '"IBM Plex Mono", monospace';
/** The font of a name, of a note. */
export const fontOf = (kind: Mark["kind"], px: number): string => (kind === "name" ? `500 ${px}px ${NAMES}` : `400 ${px}px ${NOTES}`);
export const LEADING = { name: 1.02, note: 1.24 };
/** The sizes of the name of an area by how wide it is on screen, px. */
const AREA = { least: 15, most: 34, share: 0.15, hidden: 34 };
/** The ground of the areas already named, while another is drawn (user, 31 Dec). */
const TAKEN = "#7d3fc0";
/** A sign takes so much room round its middle, px. */
const SIGN = 9;

const INKS: Record<Exclude<Ink, "cross">, string> = { graphite: "#33302c", white: "#fffdf6" };
export const inkOf = (ink: Ink): string => (ink === "cross" ? settings().cross : INKS[ink]);
/** White ink has a dark edge, the others a pale one. */
const pale = (ink: Ink) => ink !== "white";

const middle = (a: Pt, b: Pt): Pt => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
const away = (a: Pt, b: Pt): number => Math.hypot(a[0] - b[0], a[1] - b[1]);

/** How far a point is from a line. */
export function toLine(line: Pt[], p: Pt): number {
  let best = Infinity;
  for (let i = 1; i < line.length; i++) {
    const [a, b] = [line[i - 1], line[i]];
    const d: Pt = [b[0] - a[0], b[1] - a[1]];
    const t = Math.min(1, Math.max(0, ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] ** 2 + d[1] ** 2 || 1)));
    best = Math.min(best, away([a[0] + t * d[0], a[1] + t * d[1]], p));
  }
  return best;
}
/** A line with fewer points, nowhere farther than `off` from what it was. */
export function thinned(line: Pt[], off: number): Pt[] {
  if (line.length < 3) return line;
  const [a, b] = [line[0], line[line.length - 1]];
  let [far, at] = [0, 0];
  for (let i = 1; i < line.length - 1; i++) {
    const d = toLine([a, b], line[i]);
    if (d > far) [far, at] = [d, i];
  }
  if (far <= off) return [a, b];
  return [...thinned(line.slice(0, at + 1), off).slice(0, -1), ...thinned(line.slice(at), off)];
}
export function inside(outline: Pt[], [x, y]: Pt): boolean {
  let yes = false;
  for (let i = 0, j = outline.length - 1; i < outline.length; j = i++) {
    const [[ax, ay], [bx, by]] = [outline[i], outline[j]];
    if (ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) yes = !yes;
  }
  return yes;
}
/** The place on the edge of an outline nearest to a point: along it (a side and the share of it). */
function edgeOf(outline: Pt[], p: Pt): { at: Pt; along: number } {
  let best = { at: outline[0], along: 0 };
  let far = Infinity;
  for (let i = 0; i < outline.length; i++) {
    const [a, b] = [outline[i], outline[(i + 1) % outline.length]];
    const d: Pt = [b[0] - a[0], b[1] - a[1]];
    const t = Math.min(1, Math.max(0, ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] ** 2 + d[1] ** 2 || 1)));
    const at: Pt = [a[0] + t * d[0], a[1] + t * d[1]];
    if (away(at, p) < far) [far, best] = [away(at, p), { at, along: i + t }];
  }
  return best;
}
/** Leads a pen round the areas already there: inside one, it slides along its edge. */
export function guide(areas: Pt[][]): (p: Pt) => Pt[] {
  let last: { on: Pt[]; along: number } | null = null;
  return (p) => {
    const on = areas.find((a) => inside(a, p));
    if (!on) {
      last = null;
      return [p];
    }
    const n = on.length;
    const { at, along } = edgeOf(on, p);
    const way: Pt[] = [];
    if (last?.on === on) {
      // the corners between, the shorter way round
      const [from, share] = [Math.floor(last.along), last.along % 1];
      const ahead = (along - last.along + n) % n;
      if (ahead <= n / 2) for (let k = 1; k <= ahead + share; k++) way.push(on[(from + k) % n]);
      else for (let k = 0; k <= n - ahead - share; k++) way.push(on[(from - k + n) % n]);
    }
    last = { on, along };
    return [...way, at];
  };
}
/** Where the name of an area goes: the middle of its widest level stretch near its middle height. */
export function heartOf(outline: Pt[]): Pt {
  const ys = outline.map((p) => p[1]);
  const [lo, hi] = [Math.min(...ys), Math.max(...ys)];
  let [best, at]: [number, Pt] = [-1, outline[0]];
  for (let s = 0; s <= 8; s++) {
    const t = 0.3 + s * 0.05;
    const y = lo + (hi - lo) * t;
    const xs: number[] = [];
    for (let i = 0, j = outline.length - 1; i < outline.length; j = i++) {
      const [[ax, ay], [bx, by]] = [outline[i], outline[j]];
      if (ay > y !== by > y) xs.push(((bx - ax) * (y - ay)) / (by - ay) + ax);
    }
    xs.sort((a, b) => a - b);
    for (let i = 0; i + 1 < xs.length; i += 2) {
      // (a little for the middle height)
      const w = (xs[i + 1] - xs[i]) * (1 - Math.abs(t - 0.5));
      if (w > best) [best, at] = [w, [(xs[i] + xs[i + 1]) / 2, y]];
    }
  }
  return at;
}
/** How wide and high the ground of an outline is. */
const span = (line: Pt[]): Pt => {
  const of = (k: 0 | 1) => Math.max(...line.map((p) => p[k])) - Math.min(...line.map((p) => p[k]));
  return [of(0), of(1)];
};
/** Whether a point is in the cells of a shape (50 a km). */
const covers = (p: Named, x: number, y: number): boolean => {
  const [c, r] = [Math.floor(x * 50), Math.floor(y * 50)];
  return !!p.cells?.some((q) => q[0] === r && c >= q[1] && c <= q[2]);
};

/** A smooth pen stroke through these points, px; `fill`: also what it goes round. */
export function stroke(g: CanvasRenderingContext2D, p: Pt[], closed = false, fill = false): void {
  g.beginPath();
  if (closed && p.length > 2) {
    g.moveTo(...middle(p[p.length - 1], p[0]));
    p.forEach((q, i) => g.quadraticCurveTo(...q, ...middle(q, p[(i + 1) % p.length])));
  } else {
    g.moveTo(...p[0]);
    for (let i = 1; i < p.length - 1; i++) g.quadraticCurveTo(...p[i], ...middle(p[i], p[i + 1]));
    g.lineTo(...p[p.length - 1]);
  }
  if (fill) g.fill();
  g.stroke();
}

export interface NotesLayer {
  /** What changed; whether anything did. */
  hear(u: Update): boolean;
  marks(): Mark[];
  /** The name the player gave a place, by its key. */
  nameOf(key: string): Mark | undefined;
  /** Draws all of it over a map; the mark being edited is left out. An area shows by its name
   * alone, but for the pen that draws another (`areas`): then its ground is taken. */
  draw(s: Sheet, but?: Set<number>, areas?: boolean): void;
  /** The outlines of the areas named. */
  areas(): Pt[][];
  /** What was drawn last at a point, px: first a mark, then the place whose name is there. */
  hit(x: number, y: number, reach?: number): Hit | null;
  /** The place under a point (km, px), among those shown on the map. */
  placeAt(s: Sheet, x: number, y: number): Named | null;
  row(p: Named): NameRow | undefined;
  /** The places that are points and show on a map as wide as this, with their rank: the big paper
   * map draws their signs. */
  points(s: Sheet): [Named, number][];
}

export function notesLayer(rows: NameRow[], rules: Record<string, number>, redraw: () => void): NotesLayer {
  const all = new Map<number, Mark>();
  const row = new Map(rows.map((r) => [r.id, r]));
  let spots: Spot[] = [];
  /** The letters each font was read for: a font is drawn once it is there. */
  const read = new Set<string>();
  const needs = (kind: Mark["kind"], text: string) => {
    const key = `${kind} ${[...new Set(text)].filter((c) => c > "~").sort().join("")}`;
    if (read.has(key)) return;
    read.add(key);
    void document.fonts.load(fontOf(kind, 16), text || "A").then(redraw);
  };

  const rankOf = (p: Named): number => {
    const r = row.get(p.id);
    if (!r) return 4;
    return r.rank - (r.greater !== undefined && (p.m ?? 0) >= r.greater ? 1 : 0);
  };
  const shows = (s: Sheet, p: Named): boolean => {
    const r = row.get(p.id);
    if (!r) return false;
    // (a summit is a big shape)
    return r.hidden ? s.found(p.key) : s.knows(...p.at) || s.knows(p.x, p.y, p.id === "summit");
  };

  const draw = (s: Sheet, but: Set<number> = new Set(), areas = false) => {
    const { g, at, perKm, width: w, height: h, shade, night } = s;
    needs("name", "");
    needs("note", "");
    spots = [];
    const taken: [number, number, number, number][] = [];
    const free = (b: [number, number, number, number][]) => !b.some((p) => taken.some((q) => Math.abs(p[0] - q[0]) < p[2] + q[2] && Math.abs(p[1] - q[1]) < p[3] + q[3]));
    const colour = (ink: Ink) => shade(night && ink === "white" ? "#d2cfc3" : inkOf(ink));
    const halo = (ink: Ink) => (pale(ink) ? shade(night ? EDGE.night : "#f3f1e4") : shade("#2f2c27"));
    g.save();
    g.textBaseline = "alphabetic";
    g.lineJoin = g.lineCap = "round";
    /** Letters with their thin edge: `put` draws them once for each. */
    const lettered = (ink: Ink, faint: number, px: number, put: (how: "strokeText" | "fillText") => void) => {
      g.strokeStyle = halo(ink);
      g.lineWidth = Math.max(3.2, px * 0.17);
      g.globalAlpha = (pale(ink) ? 0.8 : 0.65) * faint;
      put("strokeText");
      g.fillStyle = colour(ink);
      g.globalAlpha = faint;
      put("fillText");
      g.globalAlpha = 1;
    };
    const sized = (kind: Mark["kind"], lines: string[], px: number): Pt => {
      g.font = fontOf(kind, px);
      return [Math.max(...lines.map((l) => g.measureText(l).width)), lines.length * px * LEADING[kind === "name" ? "name" : "note"]];
    };
    const level = (kind: Mark["kind"], lines: string[], px: number, ink: Ink, [x, y]: Pt, faint = 1) => {
      const step = px * LEADING[kind === "name" ? "name" : "note"];
      g.font = fontOf(kind, px);
      g.textAlign = "center";
      lettered(ink, faint, px, (how) => lines.forEach((l, i) => g[how](l, x, y + (i - (lines.length - 1) / 2) * step + px * 0.31)));
    };

    // ---- the lines drawn; the areas taken, while another is drawn ----
    for (const m of all.values()) {
      const area = m.kind === "name";
      if (!m.line?.length || but.has(m.id) || (area && !areas)) continue;
      const p = m.line.map((q) => at(...q));
      const xs = p.map((q) => q[0]);
      const ys = p.map((q) => q[1]);
      if (Math.max(...xs) < -20 || Math.max(...ys) < -20 || Math.min(...xs) > w + 20 || Math.min(...ys) > h + 20) continue;
      if (area) {
        g.lineWidth = 1;
        g.fillStyle = g.strokeStyle = shade(TAKEN);
        g.globalAlpha = 0.3;
        stroke(g, p, true, true);
        g.globalAlpha = 1;
        continue;
      }
      g.lineWidth = LINE_PX + 2;
      g.strokeStyle = halo(m.ink);
      g.globalAlpha = 0.45;
      stroke(g, p);
      g.lineWidth = LINE_PX;
      g.strokeStyle = colour(m.ink);
      g.globalAlpha = 1;
      stroke(g, p);
      spots.push({ mark: m, boxes: [], line: p });
    }

    // ---- the notes: down to a few times smaller than where they were written, then a dot ----
    for (const m of all.values()) {
      if (m.kind !== "note" || but.has(m.id)) continue;
      const [x, y] = at(...m.at);
      if (x < -300 || y < -200 || x > w + 300 || y > h + 200) continue;
      needs("note", m.text ?? "");
      if (1000 / perKm > m.scale * rules.note_shows * 1.01) {
        for (const [r, c] of [[3.6, halo(m.ink)], [2.4, colour(m.ink)]] as const) {
          g.beginPath();
          g.arc(x, y, r, 0, 2 * Math.PI);
          g.fillStyle = c;
          g.fill();
        }
        spots.push({ mark: m, boxes: [[x, y, 5, 5]] });
        continue;
      }
      const lines = (m.text ?? "").split("\n");
      const [wide, high] = sized("note", lines, NOTE_PX);
      level("note", lines, NOTE_PX, m.ink, [x, y]);
      const box: [number, number, number, number] = [x, y, wide / 2 + 2, high / 2 + 1];
      taken.push(box);
      spots.push({ mark: m, boxes: [box] });
    }

    // ---- the names ----
    const bent = (text: string, px: number, ink: Ink, faint: number, line: Pt[], over: boolean): [number, number, number, number][] | null => {
      const path = arc(line, w, h, (p) => s.knows(...p), at, perKm);
      if (!path) return null;
      g.font = fontOf("name", px);
      g.textAlign = "center";
      const wide = g.measureText(text).width;
      const c = curve(path, wide, px, over);
      if (!c) return null;
      const boxes: [number, number, number, number][] = [];
      const letters: [string, Pt, number][] = [];
      const chars = [...text];
      let before = "";
      for (const ch of chars) {
        const from = g.measureText(before).width;
        before += ch;
        const to = g.measureText(before).width;
        const [p, turn] = c((from + to) / 2);
        letters.push([ch, p, turn]);
        boxes.push([p[0] + Math.sin(turn) * px * 0.3, p[1] - Math.cos(turn) * px * 0.3, px * 0.32, px * 0.42]);
      }
      if (!free(boxes)) return null;
      lettered(ink, faint, px, (how) => {
        for (const [ch, p, turn] of letters) {
          g.save();
          g.translate(...p);
          g.rotate(turn);
          g[how](ch, 0, 0);
          g.restore();
        }
      });
      return boxes;
    };
    interface Label {
      mark?: Mark;
      place?: Named;
      rank: number;
      great: number;
      px: number;
      lines: string[];
    }
    const labels: Label[] = [];
    const given = new Map<string, Mark>();
    for (const m of all.values()) {
      if (m.kind !== "name") continue;
      if (m.place) given.set(m.place, m);
      if (but.has(m.id)) continue;
      needs("name", m.text ?? "");
      const lines = (m.text ?? "").split("\n");
      if (m.line?.length) {
        const [sw, sh] = span(m.line);
        const across = Math.min(sw, 1.6 * sh) * perKm;
        if (across < AREA.hidden) continue;
        labels.push({ mark: m, rank: 0, great: across, px: Math.min(AREA.most, Math.max(AREA.least, across * AREA.share)), lines });
      } else {
        const p = s.named.find((q) => q.key === m.place);
        const rank = p ? rankOf(p) : 4;
        labels.push({ mark: m, place: p, rank, great: p?.m ?? 0, px: GIVEN[rank] ?? GIVEN[4], lines });
      }
    }
    // (the first names: the player's, then by rank)
    const own = labels.length;
    if (settings().unnamed === "on") {
      for (const p of s.named) {
        const r = row.get(p.id);
        if (!r || given.has(p.key) || (r.least !== undefined && (p.m ?? 0) < r.least)) continue;
        const rank = rankOf(p);
        if (perKm < (FROM[rank] ?? 0) || !shows(s, p)) continue;
        labels.push({ place: p, rank, great: p.m ?? 0, px: UNNAMED[rank] ?? 14, lines: [r.label] });
      }
    }
    const order = (a: Label, b: Label) => a.rank - b.rank || b.great - a.great;
    for (const l of [...labels.slice(0, own).sort(order), ...labels.slice(own).sort(order)]) {
      const { mark: m, place: p, px, lines } = l;
      const [ink, faint]: [Ink, number] = m ? [m.ink, 1] : ["graphite", 0.74];
      const spot = p?.at ?? (m as Mark).at;
      const [x, y] = at(...spot);
      const lies = p ? row.get(p.id)?.lies : undefined;
      if (lies === "line" && p?.line && p.line.length > 1) {
        const boxes = bent(lines.join(" "), px, ink, faint, p.line, p.cells === undefined);
        if (boxes) {
          taken.push(...boxes);
          spots.push({ mark: m, place: p, boxes });
          continue;
        }
        // (too short on the map to carry its name: beside it, the player's own only)
        if (!m) continue;
      }
      if (x < -200 || y < -100 || x > w + 200 || y > h + 100) continue;
      const [wide, high] = sized("name", lines, px);
      const [a, b] = [wide / 2, high / 2];
      // in its lake, its area or its glacier when it holds there, else round its sign
      const across = (p?.wide ?? 0) * perKm;
      const rows = p?.cells;
      const [up, down] = rows ? [(spot[1] - rows[0][0] / 50) * perKm, ((rows[rows.length - 1][0] + 1) / 50 - spot[1]) * perKm] : [SIGN, SIGN];
      const holds = m?.line?.length || (across > wide * 1.08 && up + down > high * 1.3);
      const aside = (rows ? across / 2 : SIGN) + a + 4;
      const round: Pt[] = [[x, y - up - b + 2], [x, y + down + b], [x + aside, y], [x - aside, y]];
      const seats = holds ? [[x, y] as Pt] : round;
      const box = (q: Pt): [number, number, number, number] => [q[0], q[1], a + 2, b];
      const q = seats.find((c) => free([box(c)]));
      if (!q) continue;
      level("name", lines, px, ink, q, faint);
      taken.push(box(q));
      spots.push({ mark: m, place: p, boxes: [box(q)] });
    }
    g.restore();
  };

  return {
    hear(u) {
      if (!u.marks) return false;
      if (u.marks.all) all.clear();
      for (const m of u.marks.set) all.set(m.id, m);
      for (const id of u.marks.gone) all.delete(id);
      return true;
    },
    marks: () => [...all.values()],
    areas: () => [...all.values()].filter((m) => m.kind === "name" && (m.line?.length ?? 0) > 2).map((m) => m.line as Pt[]),
    nameOf: (key) => [...all.values()].find((m) => m.kind === "name" && m.place === key),
    draw,
    hit(x, y, reach = 7) {
      const on = (s: Spot) => (s.line ? toLine(s.line, [x, y]) <= reach : s.boxes.some((b) => Math.abs(x - b[0]) <= b[2] + 1 && Math.abs(y - b[1]) <= b[3] + 1));
      const s = spots.filter(on).pop();
      return s ? { mark: s.mark, place: s.place } : null;
    },
    placeAt(s, x, y) {
      const p = s.at(x, y);
      let best: [number, Named] | null = null;
      for (const q of s.named) {
        // on its sign, then on its line, then in its cells, the smallest first
        const d = away(s.at(q.x, q.y), p);
        const lies = row.get(q.id)?.lies;
        const line = lies === "line" && q.line ? toLine(q.line.map((c) => s.at(...c)), p) : Infinity;
        const far = !q.cells && d <= 12 ? d : !q.cells && line <= 10 ? 20 + line : covers(q, x, y) ? 100 + q.cells!.length : Infinity;
        if (far < (best?.[0] ?? Infinity) && shows(s, q)) best = [far, q];
      }
      return best?.[1] ?? null;
    },
    row: (p) => row.get(p.id),
    points: (s) => s.named.filter((p) => row.get(p.id)?.lies === "point" && s.perKm >= FROM[rankOf(p)] && shows(s, p)).map((p) => [p, rankOf(p)]),
  };
}

/** The part of a line (km) that can carry a name on the screen now, px. A long one carries it at
 * even places, and the one nearest to the middle of the screen shows. */
const EVERY = 700;
function arc(line: Pt[], w: number, h: number, knows: (p: Pt) => boolean, at: (x: number, y: number) => Pt, perKm: number): Pt[] | null {
  const far = [0];
  for (let i = 1; i < line.length; i++) far.push(far[i - 1] + away(line[i], line[i - 1]) * perKm);
  const long = far[far.length - 1];
  const seats = Math.max(1, Math.round(long / EVERY));
  let best: [number, number] | null = null;
  const on = (d: number): Pt => {
    const i = Math.max(1, far.findIndex((v) => v >= d));
    const t = (d - far[i - 1]) / (far[i] - far[i - 1] || 1);
    const [a, b] = [line[i - 1], line[i]];
    return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
  };
  for (let k = 0; k < seats; k++) {
    const d = ((k + 0.5) / seats) * long;
    const q = on(d);
    if (!knows(q)) continue;
    const off = away(at(...q), [w / 2, h / 2]);
    if (off < (best?.[0] ?? Infinity)) best = [off, d];
  }
  if (!best || best[0] > Math.hypot(w, h) / 2 + 200) return null;
  const half = long / seats / 2;
  const out: Pt[] = [];
  for (let k = 0; k <= 40; k++) out.push(at(...on(Math.min(long, Math.max(0, best[1] - half + (k / 40) * 2 * half)))));
  return out;
}
/** A gentle curve along a line, as wide as a text, read from the left: for a distance along the
 * text, the place on its foot and the turn there. `over`: above the line, else on it. */
function curve(path: Pt[], wide: number, px: number, over: boolean): ((d: number) => [Pt, number]) | null {
  const far = [0];
  for (let i = 1; i < path.length; i++) far.push(far[i - 1] + away(path[i], path[i - 1]));
  const long = far[far.length - 1];
  if (long < wide * 0.85) return null;
  const on = (d: number): Pt => {
    const i = Math.max(1, far.findIndex((v) => v >= d));
    const t = (d - far[i - 1]) / (far[i] - far[i - 1] || 1);
    return [path[i - 1][0] + (path[i][0] - path[i - 1][0]) * t, path[i - 1][1] + (path[i][1] - path[i - 1][1]) * t];
  };
  const reach = Math.min(long, wide * 1.3) / 2;
  let [a, b] = [on(long / 2 - reach), on(long / 2 + reach)];
  if (b[0] < a[0]) [a, b] = [b, a];
  const chord = away(a, b);
  if (chord < wide * 0.7) return null;
  // through the middle of the stretch, never much bent
  const mid = [-0.5, -0.25, 0, 0.25, 0.5].map((t) => on(long / 2 + t * reach)).reduce((s, p) => [s[0] + p[0] / 5, s[1] + p[1] / 5], [0, 0]);
  const n: Pt = [-(b[1] - a[1]) / chord, (b[0] - a[0]) / chord];
  const m = middle(a, b);
  const bend = Math.max(-0.16, Math.min(0.16, ((mid[0] - m[0]) * n[0] + (mid[1] - m[1]) * n[1]) / chord)) * chord;
  // (n points down the page: the foot of the letters goes over the line, or a little under it)
  const lift = over ? -px * 0.42 : px * 0.31;
  const c: Pt = [m[0] + n[0] * 2 * bend, m[1] + n[1] * 2 * bend];
  const p = (t: number): Pt => [(1 - t) ** 2 * a[0] + 2 * t * (1 - t) * c[0] + t * t * b[0], (1 - t) ** 2 * a[1] + 2 * t * (1 - t) * c[1] + t * t * b[1]];
  const sum = [0];
  for (let i = 1; i <= 32; i++) sum.push(sum[i - 1] + away(p(i / 32), p((i - 1) / 32)));
  const start = (sum[32] - wide) / 2;
  return (d) => {
    const v = start + d;
    // (a text a little longer than its curve goes straight on)
    const i = Math.min(32, Math.max(1, sum.findIndex((q) => q >= v) === -1 ? 32 : sum.findIndex((q) => q >= v)));
    const [q, r] = [p((i - 1) / 32), p(i / 32)];
    const t = (v - sum[i - 1]) / (sum[i] - sum[i - 1] || 1);
    const turn = Math.atan2(r[1] - q[1], r[0] - q[0]);
    return [[q[0] + (r[0] - q[0]) * t - Math.sin(turn) * lift, q[1] + (r[1] - q[1]) * t + Math.cos(turn) * lift], turn];
  };
}
