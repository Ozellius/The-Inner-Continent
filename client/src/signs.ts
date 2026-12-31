// The signs of the places laid over the maps, as topographic maps draw them: a dark line or shape
// on a pale edge (user, 30 and 31 Dec). Each is a path (SVG), in screen pixels round the place. A
// place already used has an orange dot at its lower left; one that is done, a green check there.
import type { Cairn, Progress } from "./api";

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
/** Ground that goes down. */
const DOWN = "M-4 -1.8L0 2.2L4 -1.8";

const SIGNS: Record<string, Sign> = {
  // a dark arch; a rock shelter has half of it: a roof, not a hole
  cave: { d: "M-6 5V-1A6 6 0 0 1 6 -1V5H2.5V0A2.5 2.5 0 0 0 -2.5 0V5Z", colour: INK, full: true },
  shelter: { d: "M-6.5 5V0.5A7 7 0 0 1 0.5 -6.5H6.5V-3.4H1A4 4 0 0 0 -3 0.6V5Z", colour: INK, full: true },
  sinkhole: { d: DOWN, colour: INK, light: true },
  "swallow hole": { d: DOWN, colour: WATER, light: true },
  spring: { d: round(3.4), colour: WATER },
  geothermal: { d: round(3.4, 3) + steam, colour: WATER },
  // the triangle of a summit, and a smaller one, burgundy, for a way onto a ridge
  summit: { d: "M0 -6.4L6.4 4.6H-6.4Z", colour: INK, full: true },
  "ridge way": { d: "M0 -4L4 2.9H-4Z", colour: "#7a1c38", full: true },
  // the way goes between the two curves
  col: { d: "M-5.4 -6C-1 -3 -1 3 -5.4 6M5.4 -6C1 -3 1 3 5.4 6", colour: INK },
  // the toothed line of the cliffs, teeth downhill: three teeth for several ways side by side, one
  // for a single way
  crag: { d: "M-9 -5H9V-2L6 5L3 -2L0 5L-3 -2L-6 5L-9 -2Z", colour: INK, full: true },
  way: { d: "M-5 -6H5V-3H3L0 6L-3 -3H-5Z", colour: INK, full: true },
  // the two ends of a stretch of water: ">>" downstream, a cross where no boat may go
  rapid: { d: "M-4 -3.4L-0.6 0L-4 3.4M0.6 -3.4L4 0L0.6 3.4", colour: WATER, light: true },
  portage: { d: "M-3.2 -3.2L3.2 3.2M-3.2 3.2L3.2 -3.2", colour: "#1a4b7c", light: true },
  // where the way goes through a stream: two waves, on a disc of the colour of its difficulty
  ford: { d: "M-5 -2C-3.3 -4 -1.7 -4 0 -2S3.3 0 5 -2M-5 2.4C-3.3 0.4 -1.7 0.4 0 2.4S3.3 4.4 5 2.4", colour: WATER, light: true },
  // a canyon between its walls, down the stream
  canyon: { d: "M-6.5 -6H6.5M-6.5 6H6.5M-2 -2.8L1.4 0L-2 2.8", colour: INK, light: true },
  // what is found: a cut stone, a coiled shell, a ruin with a gap in its wall, one object
  crystal: { d: "M0 -6L3.8 -1.8L0 6L-3.8 -1.8Z", colour: INK },
  fossil: { d: "M-1 0.4A1.4 1.4 0 0 1 1.8 0.4A2.9 2.9 0 0 1 -4 0.4A4.6 4.6 0 0 1 5.2 0.4A5.4 5.4 0 0 1 2.4 5", colour: INK, light: true },
  lore: { d: "M-1.6 -5H-5V5H5V-5H2.4", colour: INK },
  remains: { d: "M-3 -3H3V3H-3Z", colour: INK, full: true },
  // the explorer's own cairns: a pile of flat stones, without its top once worn, then on the ground
  cairn: { d: "M-5.8 5H5.8L4.9 1.7H-4.9ZM-4 0.9H4.2L3.3 -2H-3.3ZM-2.4 -2.8H2.3L1.2 -5.8H-1.4Z", colour: INK, full: true },
  "worn cairn": { d: "M-5.8 5H5.8L4.9 1.7H-4.9ZM-3.2 0.9H4.4L3.8 -1.9H-2.4Z", colour: INK, full: true },
  "fallen cairn": { d: "M-7 5H-2.9L-3.6 2.2H-6ZM-1.6 5H2.4L1.7 1.8H-1ZM3.8 5H7.4L6.8 2.6H4.5Z", colour: "#6b625a", full: true },
};
/** The sign of a cairn of the explorer, and its size. */
export const cairnSign = (c: Cairn): string => (c.state === "whole" ? "cairn" : `${c.state} cairn`);
export const cairnSize = (c: Cairn): number => (c.kind === "large" ? 1.15 : 0.85);
/** Where the sign of a cairn shows: beside the explorer's cross while that would cover it. */
export function cairnAt([x, y]: [number, number], cross: [number, number]): [number, number] {
  const [dx, dy] = [x - cross[0], y - cross[1]];
  const far = Math.hypot(dx, dy);
  const least = 19;
  if (far >= least) return [x, y];
  return far < 0.5 ? [cross[0] + least, cross[1]] : [cross[0] + (dx / far) * least, cross[1] + (dy / far) * least];
}
const OTHER: Sign = { d: "M-4 -4H4V4H-4Z", colour: INK };
/** The marks of a place used, and of one that is done (user, 31 Dec): where, from its middle. */
const MARKS: Record<Progress, Sign & { at: [number, number] }> = {
  used: { d: round(2.2), colour: "#e8762c", full: true, at: [-8, 6.5] },
  done: { d: "M-4 -0.4L-1.2 2.6L4.2 -4", colour: "#2f9440", at: [-9, 6] },
};

/** What a place needs to be drawn: its kind, its place, its measures. */
interface Marked {
  kind: string;
  x: number;
  y: number;
  m?: Record<string, number>;
}
/** The name by which the game keeps a place (core/src/look.rs). */
export const keyOf = (p: Marked): string => `${p.kind} ${p.x.toFixed(3)} ${p.y.toFixed(3)}`;
/** The name under which the game keeps how far the player is with a place: several finds may lie on
 * one spot, so theirs has their number too. */
export const stageOf = (p: Marked): string => `${keyOf(p)}${p.m?.entry ? ` ${p.m.entry}` : ""}`;
/** The climbing ways that are also a way onto a ridge: that one alone has a sign. */
export function twins<P extends Marked>(places: P[]): Set<P> {
  const ridge = new Set(places.filter((p) => signOf(p) === "ridge way").map(keyOf));
  return new Set(places.filter((p) => signOf(p) === "way" && ridge.has(keyOf(p))));
}
/** The sign of a place, by name: that of its kind, but for the ways that end on a ridge. */
export const signOf = (p: Marked): string => (p.kind === "way" && p.m?.face_route ? "ridge way" : p.kind === "lava tube" ? "cave" : p.kind);
/** Major, notable and minor summits: three sizes. */
const summitSize = (p: Marked): number => [0.62, 0.62, 0.82, 1.05][p.m?.tier ?? 1] ?? 1;

export const hasSign = (name: string): boolean => name in SIGNS;

/** A sign as a small picture for a list; none for a kind without a sign. */
export function signIcon(name: string): SVGSVGElement | null {
  const s = SIGNS[name];
  if (!s) return null;
  const NS = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(NS, "svg");
  svg.setAttribute("viewBox", "-10 -10 20 20");
  svg.setAttribute("aria-hidden", "true");
  const p = document.createElementNS(NS, "path");
  p.setAttribute("d", s.d);
  p.setAttribute("fill", s.full ? s.colour : "none");
  if (!s.full) p.setAttribute("stroke", s.colour);
  p.setAttribute("stroke-width", s.light ? "2" : "2.4");
  p.setAttribute("stroke-linejoin", "round");
  p.setAttribute("stroke-linecap", "round");
  svg.append(p);
  return svg;
}

export interface SignLook {
  /** The colour round it. */
  edge: string;
  turn?: number;
  size?: number;
  /** Changes its colours (the live map is made brighter at night). */
  shade?: (c: string) => string;
  progress?: Progress;
}
const plain = (c: string) => c;

function ink(g: CanvasRenderingContext2D, s: Sign, edge: string, shade: (c: string) => string): void {
  const path = new Path2D(s.d);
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
}

/** Places on one spot (the crystals of a hot spring): their signs stand side by side. */
export class Seats {
  private readonly count = new Map<string, number>();
  private readonly shift = new Map<Marked, number>();

  private readonly step: number;

  constructor(step = 15) {
    this.step = step;
  }

  /** How far to the right of its spot the next sign goes, px. */
  take(p: Marked): number {
    const spot = `${p.x.toFixed(3)} ${p.y.toFixed(3)}`;
    const n = this.count.get(spot) ?? 0;
    this.count.set(spot, n + 1);
    this.shift.set(p, n * this.step);
    return n * this.step;
  }

  /** How far a sign was put, px. */
  of(p: Marked): number {
    return this.shift.get(p) ?? 0;
  }
}

/** Draws a sign at (x, y), px. */
export function drawSign(g: CanvasRenderingContext2D, name: string, x: number, y: number, look: SignLook): void {
  const { edge, turn = 0, size = 1, shade = plain, progress } = look;
  g.save();
  g.translate(x, y);
  g.save();
  g.rotate(turn);
  g.scale(size, size);
  ink(g, SIGNS[name] ?? OTHER, edge, shade);
  g.restore();
  if (progress) {
    const m = MARKS[progress];
    g.translate(...m.at);
    ink(g, m, edge, shade);
  }
  g.restore();
}

/** Draws the sign of a place; a summit has its size and, with `heights`, its height beside it. */
export function drawPlace(g: CanvasRenderingContext2D, p: Marked & { z?: number }, x: number, y: number, look: SignLook, heights = true): void {
  if (p.kind !== "summit") return drawSign(g, signOf(p), x, y, look);
  const size = (look.size ?? 1) * summitSize(p);
  drawSign(g, "summit", x, y, { ...look, size });
  if (!heights || p.z === undefined) return;
  const shade = look.shade ?? plain;
  g.save();
  g.font = '600 11px "IBM Plex Mono", monospace';
  g.textBaseline = "middle";
  g.lineJoin = "round";
  g.lineWidth = 3;
  g.strokeStyle = shade(look.edge);
  const text = String(Math.round(p.z));
  g.strokeText(text, x + 7 * size + 3, y);
  g.fillStyle = shade(INK);
  g.fillText(text, x + 7 * size + 3, y);
  g.restore();
}
