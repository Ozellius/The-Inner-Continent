// The signs of the places laid over the maps, as topographic maps draw them: a dark line or shape
// on a pale edge. Each is a path (SVG), in screen pixels round the place.

/** The pale edge of the symbols, by day and at night: dim enough not to shine (user, 30 Dec). */
export const EDGE = { day: "#dedbcf", night: "#8f8e88" };

interface Sign {
  d: string;
  colour: string;
  /** Filled; else drawn as a line. */
  full?: boolean;
  /** Smaller and thinner than the others. */
  light?: boolean;
}

const INK = "#2b2622";
const WATER = "#2468a8";
/** A round of radius `r` whose middle is `y` down. */
const round = (r: number, y = 0) => `M${r} ${y}A${r} ${r} 0 1 1 ${-r} ${y}A${r} ${r} 0 1 1 ${r} ${y}`;
const steam = [-4, 0, 4].map((x) => `M${x} -3C${x + 2.5} -5 ${x - 2.5} -7 ${x} -9`).join("");

const SIGNS: Record<string, Sign> = {
  // a dark arch
  cave: { d: "M-6 5V-1A6 6 0 0 1 6 -1V5H2.5V0A2.5 2.5 0 0 0 -2.5 0V5Z", colour: INK, full: true },
  spring: { d: round(3.4), colour: WATER },
  geothermal: { d: round(3.4, 3) + steam, colour: WATER },
  // the toothed line of the cliffs, teeth downhill: three teeth for several ways side by side, one
  // for a single way (Proposed, 30 Dec)
  crag: { d: "M-9 -5H9V-2L6 5L3 -2L0 5L-3 -2L-6 5L-9 -2Z", colour: INK, full: true },
  way: { d: "M-5 -6H5V-3H3L0 6L-3 -3H-5Z", colour: INK, full: true },
  // the two ends of a stretch of water: ">>" downstream, a cross where no boat may go (user, 30 Dec)
  rapid: { d: "M-4 -3.4L-0.6 0L-4 3.4M0.6 -3.4L4 0L0.6 3.4", colour: WATER, light: true },
  // a canyon between its walls, down the stream (Proposed, 30 Dec)
  canyon: { d: "M-6.5 -6H6.5M-6.5 6H6.5M-2 -2.8L1.4 0L-2 2.8", colour: INK, light: true },
  portage: { d: "M-3.2 -3.2L3.2 3.2M-3.2 3.2L3.2 -3.2", colour: "#a3172a", light: true },
};
const OTHER: Sign = { d: "M-4 -4H4V4H-4Z", colour: INK };

export const hasSign = (kind: string): boolean => kind in SIGNS;

/** The sign of a kind as a small picture for a list; none for a kind without a sign. */
export function signIcon(kind: string): SVGSVGElement | null {
  const s = SIGNS[kind];
  if (!s) return null;
  const NS = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(NS, "svg");
  svg.setAttribute("viewBox", "-10 -10 20 20");
  svg.setAttribute("aria-hidden", "true");
  const p = document.createElementNS(NS, "path");
  p.setAttribute("d", s.d);
  p.setAttribute("fill", s.full ? s.colour : "none");
  if (!s.full) p.setAttribute("stroke", s.colour);
  p.setAttribute("stroke-width", "2.4");
  p.setAttribute("stroke-linejoin", "round");
  p.setAttribute("stroke-linecap", "round");
  svg.append(p);
  return svg;
}

/** Draws the sign of a kind of place at (x, y), turned by `turn`; `shade` changes its colours (the
 * live map is made brighter at night). */
export function drawSign(g: CanvasRenderingContext2D, kind: string, x: number, y: number, edge: string, turn = 0, shade = (c: string) => c): void {
  const s = SIGNS[kind] ?? OTHER;
  const path = new Path2D(s.d);
  g.save();
  g.translate(x, y);
  g.rotate(turn);
  g.lineJoin = g.lineCap = "round";
  g.strokeStyle = shade(edge);
  g.lineWidth = s.full ? 3 : s.light ? 3.6 : 5;
  g.stroke(path);
  if (s.full) {
    g.fillStyle = shade(s.colour);
    g.fill(path);
  } else {
    g.strokeStyle = shade(s.colour);
    g.lineWidth = s.light ? 1.6 : 1.9;
    g.stroke(path);
  }
  g.restore();
}
