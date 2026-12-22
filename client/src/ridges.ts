// The path of a ridge, shown over a map only while the pointer is on the ridge (user, 22 Dec):
// the map itself draws the ridge as a natural shape, with no line over it. Used by the 20 m map
// and the paper map of the sandbox.
import type { Place } from "./api";

const SVG = "http://www.w3.org/2000/svg";

type Pt = [number, number];

/** A ridge's lines without the steps of the 20 m cells: evened out (the ends stay), then rounded. */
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

export interface RidgeHover {
  /** Laid over the map; takes no pointer events itself. */
  readonly layer: SVGSVGElement;
  /** The pointer is at (x, y) km; a screen pixel is `kmPx` km. */
  move(x: number, y: number, kmPx: number): void;
  clear(): void;
}

/** The hover path of the ridges among `places`, over the square of `km` km whose corner is (x0, y0). */
export function ridgeHover(places: Place[], x0: number, y0: number, km: number): RidgeHover {
  const layer = document.createElementNS(SVG, "svg");
  layer.classList.add("ridge-hover");
  layer.setAttribute("viewBox", `${x0} ${y0} ${km} ${km}`);
  const ridges = places
    .filter((p) => p.kind === "ridge" && p.line)
    .map((p) => ({ p, lines: (p.line ?? []).filter((s) => s.length > 1).map((s) => smooth(s as Pt[])) }))
    .filter((r) => r.lines.some((s) => s.some(([x, y]) => x >= x0 && y >= y0 && x <= x0 + km && y <= y0 + km)));
  let shown: Place | undefined;
  const clear = () => {
    shown = undefined;
    layer.replaceChildren();
  };
  const draw = (r: (typeof ridges)[number], kmPx: number) => {
    const nodes: SVGElement[] = [];
    for (const cls of ["ridge-edge", "ridge-path"]) {
      for (const s of r.lines) {
        const e = document.createElementNS(SVG, "polyline");
        e.setAttribute("points", s.map((q) => q.join(",")).join(" "));
        e.classList.add(cls);
        nodes.push(e);
      }
    }
    // its two ends, A and B (R9)
    for (const [name, x, y] of [["A", r.p.m?.a_x, r.p.m?.a_y], ["B", r.p.m?.b_x, r.p.m?.b_y]] as const) {
      if (x === undefined || y === undefined) continue;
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
      // on the ridge: within 60 m of its crest, or 8 px on screen when that is more
      let best: (typeof ridges)[number] | undefined;
      let bd = Math.max(0.06, 8 * kmPx);
      for (const r of ridges) {
        const d = Math.min(...r.lines.map((s) => away(s, x, y)));
        if (d < bd) [bd, best] = [d, r];
      }
      if (!best) {
        if (shown) clear();
      } else if (best.p !== shown) {
        shown = best.p;
        draw(best, kmPx);
      }
    },
  };
}
