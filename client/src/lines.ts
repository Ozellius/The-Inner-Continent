// The places that are lines (ridges, rapids, portages, gorges, canyons, underground rivers): the
// map shows no line, only a discreet mark at each end of those that need one; the path appears
// while the pointer is on it (user, 22 and 30 Dec). A path along water that dries up part of the
// year is dashed, an underground one dotted. Used by the live map, the 20 m map and the paper map.
import type { Place } from "./api";

const SVG = "http://www.w3.org/2000/svg";

export type Pt = [number, number];

interface Path {
  colour: string;
  /** Shown from the place's own mark, not from its path: no one sees where it runs. */
  hidden?: boolean;
  dotted?: boolean;
}
const PATHS: Record<string, Path> = {
  ridge: { colour: "#4a3f36" },
  rapid: { colour: "#2468a8" },
  portage: { colour: "#1a4b7c" },
  gorge: { colour: "#6b4a2b" },
  canyon: { colour: "#6b4a2b" },
  "lava tube": { colour: "#b03a00", dotted: true },
  cave: { colour: "#2468a8", hidden: true, dotted: true },
  // (from the foot of a wall to its top, or the other way when it goes down)
  way: { colour: "#2b2622", hidden: true },
  crag: { colour: "#2b2622", hidden: true },
  lore: { colour: "#d0108a", hidden: true },
  geothermal: { colour: "#c26a00", hidden: true },
};
/** The kinds with a mark at each end: where the player can do something. A ridge and a gorge are
 * shapes of the land and have none; a gorge is only observed, collected and named (user, 30 Dec),
 * and its path shows in the sandbox alone, with its layer on. */
const ENDED = ["rapid", "portage", "canyon"];
export const isPath = (kind: string): boolean => kind in PATHS;
export const hasEnds = (kind: string): boolean => ENDED.includes(kind);

/** A line without the steps of the 20 m cells: evened out (the ends stay), then rounded. */
function smooth(line: Pt[]): Pt[] {
  let q = line.map(([x, y]): Pt => [x, y]);
  for (let pass = 0; pass < 4; pass++) {
    const p = q;
    q = p.map((c, i): Pt => (i === 0 || i === p.length - 1 ? c : [0.25 * p[i - 1][0] + 0.5 * c[0] + 0.25 * p[i + 1][0], 0.25 * p[i - 1][1] + 0.5 * c[1] + 0.25 * p[i + 1][1]]));
  }
  for (let pass = 0; pass < 2; pass++) {
    const o: Pt[] = [q[0]];
    for (let i = 1; i < q.length; i++) {
      const [a, b] = [q[i - 1], q[i]];
      for (const t of [0.25, 0.75]) o.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
    }
    o.push(q[q.length - 1]);
    q = o;
  }
  return q;
}

/** How far (x, y) is from a line, in the line's units. */
function away(line: Pt[], x: number, y: number): number {
  let best = Infinity;
  for (let i = 1; i < line.length; i++) {
    const [[ax, ay], [bx, by]] = [line[i - 1], line[i]];
    const [dx, dy] = [bx - ax, by - ay];
    const t = Math.min(1, Math.max(0, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1)));
    best = Math.min(best, Math.hypot(ax + t * dx - x, ay + t * dy - y));
  }
  return best;
}

const evened = new WeakMap<Place, Pt[][]>();
/** The lines of a place, evened out. */
function linesOf(p: Place): Pt[][] {
  let l = evened.get(p);
  if (!l) {
    l = (p.line ?? []).filter((s) => s.length > 1).map((s) => smooth(s as Pt[]));
    evened.set(p, l);
  }
  return l;
}

/** From an end of a path to the middle of its mark, px, so that those of two paths that touch
 * stay apart; and the shortest path that keeps two marks: a shorter one has a single one. */
const INSET = 9;
const APART = 34;
/** The marks of the ends of a place, px: where, and turned which way (down the stream). */
export function endMarks(p: Place, at: (x: number, y: number) => Pt): { x: number; y: number; turn: number }[] {
  const pts = linesOf(p)[0]?.map(([x, y]) => at(x, y));
  if (!pts) return [];
  const far = [0];
  for (let i = 1; i < pts.length; i++) far.push(far[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]));
  const long = far[far.length - 1];
  const on = (d: number): Pt => {
    let i = 1;
    while (i < far.length - 1 && far[i] < d) i++;
    const t = Math.min(1, Math.max(0, (d - far[i - 1]) / (far[i] - far[i - 1] || 1)));
    return [pts[i - 1][0] + (pts[i][0] - pts[i - 1][0]) * t, pts[i - 1][1] + (pts[i][1] - pts[i - 1][1]) * t];
  };
  return (long < APART ? [long / 2] : [INSET, long - INSET]).map((d) => {
    const [[x, y], [ax, ay], [bx, by]] = [on(d), on(d - 7), on(d + 7)];
    return { x, y, turn: Math.atan2(by - ay, bx - ax) };
  });
}

export interface LineHover {
  /** Laid over the map; takes no pointer events itself. */
  readonly layer: SVGSVGElement;
  /** The pointer is at (x, y) km; a screen pixel is `kmPx` km. */
  move(x: number, y: number, kmPx: number): void;
  clear(): void;
}
export interface LineRules {
  /** Whether the path of a place is shown; whether the ground at a point (km) is known. */
  shows(p: Place): boolean;
  knows(x: number, y: number): boolean;
  /** Whether the water along a place dries up part of the year. */
  dries(p: Place): boolean;
}
const RIDGES: LineRules = { shows: (p) => p.kind === "ridge", knows: () => true, dries: () => false };

/** The path under the pointer among `places`, over the square of `km` km whose corner is (x0, y0). */
export function lineHover(places: Place[], x0: number, y0: number, km: number, rules = RIDGES): LineHover {
  const layer = document.createElementNS(SVG, "svg");
  layer.classList.add("line-hover");
  layer.setAttribute("viewBox", `${x0} ${y0} ${km} ${km}`);
  const paths = places.filter((p) => isPath(p.kind) && p.line?.flat().some(([x, y]) => x >= x0 && y >= y0 && x <= x0 + km && y <= y0 + km));
  let shown: Place | undefined;
  const clear = () => {
    shown = undefined;
    layer.replaceChildren();
  };
  /** The parts of a place's path on known ground. */
  const partsOf = (p: Place): Pt[][] =>
    linesOf(p).flatMap((s) => {
      const parts: Pt[][] = [[]];
      for (const q of s) {
        if (rules.knows(...q)) parts[parts.length - 1].push(q);
        else if (parts[parts.length - 1].length) parts.push([]);
      }
      return parts.filter((q) => q.length > 1);
    });
  const draw = (p: Place, parts: Pt[][], kmPx: number) => {
    const { colour, dotted } = PATHS[p.kind];
    const nodes: SVGElement[] = [];
    for (const cls of ["line-edge", "line-path"]) {
      for (const s of parts) {
        const e = document.createElementNS(SVG, "polyline");
        e.setAttribute("points", s.map((q) => q.join(",")).join(" "));
        e.classList.add(cls);
        if (cls === "line-path") {
          e.style.stroke = colour;
          if (dotted) e.classList.add("dotted");
          else if (rules.dries(p)) e.classList.add("dashed");
        }
        nodes.push(e);
      }
    }
    // the two ends of a ridge, A and B (R9)
    const ends = p.kind === "ridge" ? ([["A", p.m?.a_x, p.m?.a_y], ["B", p.m?.b_x, p.m?.b_y]] as const) : [];
    for (const [name, x, y] of ends) {
      if (x === undefined || y === undefined || !rules.knows(x, y)) continue;
      const c = document.createElementNS(SVG, "circle");
      c.setAttribute("cx", String(x));
      c.setAttribute("cy", String(y));
      c.setAttribute("r", String(8 * kmPx));
      const t = document.createElementNS(SVG, "text");
      t.setAttribute("x", String(x));
      t.setAttribute("y", String(y + 3.8 * kmPx));
      t.setAttribute("font-size", String(11 * kmPx));
      t.textContent = name;
      nodes.push(c, t);
    }
    layer.replaceChildren(...nodes);
  };
  return {
    layer,
    clear,
    move(x, y, kmPx) {
      // on it: within 8 px on screen (12 of a mark), or 60 m of a ridge's crest when that is more
      let best: [Place, Pt[][]] | undefined;
      let bd = Infinity;
      for (const p of paths) {
        if (!rules.shows(p)) continue;
        const reach = PATHS[p.kind].hidden ? 12 * kmPx : p.kind === "ridge" ? Math.max(0.06, 8 * kmPx) : 8 * kmPx;
        if (PATHS[p.kind].hidden) {
          const d = Math.hypot(p.x - x, p.y - y);
          if (d < reach && d < bd && rules.knows(p.x, p.y)) [bd, best] = [d, [p, linesOf(p)]];
          continue;
        }
        const parts = partsOf(p);
        const d = Math.min(...parts.map((s) => away(s, x, y)));
        if (d < reach && d < bd) [bd, best] = [d, [p, parts]];
      }
      if (!best) {
        if (shown) clear();
      } else if (best[0] !== shown) {
        shown = best[0];
        draw(...best, kmPx);
      }
    },
  };
}
