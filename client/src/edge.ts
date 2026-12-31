// Where what is said about the explorer goes when their cross is out of the map, or under a box: at
// the border, on the way to them, with an arrow that points at them (user, 31 Dec).

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}
type Point = [number, number];

/** Room between the border of the map and the arrow, and round the boxes, px. */
const MARGIN = 14;
const PAD = 10;
/** Half the size of the arrow, and the room between it and the text, px. */
const ARROW = 9;
const GAP = 7;
/** One step inward, when a box is in the way, px. */
const STEP = 6;

const meet = (a: Rect, b: Rect) => a.x < b.x + b.w + PAD && b.x < a.x + a.w + PAD && a.y < b.y + b.h + PAD && b.y < a.y + a.h + PAD;

/** Whether a point of a map of this size does not show. */
export const unseen = ([x, y]: Point, [w, h]: Point, boxes: Rect[]): boolean => x < 0 || y < 0 || x > w || y > h || boxes.some((b) => x > b.x && y > b.y && x < b.x + b.w && y < b.y + b.h);

/** The place of the arrow and its direction (radians), then the corner of the text beside it, of
 * this size, for a point that does not show. */
export function aside(to: Point, size: Point, map: Point, boxes: Rect[]): { arrow: Point; turn: number; at: Point } {
  const mid = map.map((v) => v / 2);
  const [dx, dy] = [to[0] - mid[0], to[1] - mid[1]];
  const far = Math.hypot(dx, dy) || 1;
  const [ux, uy] = [dx / far, dy / far];
  const room = [0, 1].map((c) => mid[c] - MARGIN - ARROW);
  const most = Math.min(room[0] / Math.max(1e-6, Math.abs(ux)), room[1] / Math.max(1e-6, Math.abs(uy)), Math.max(STEP, far - 2 * ARROW));
  // (the text begins where its own box, at that angle, is clear of the arrow)
  const back = ARROW + GAP + (Math.abs(ux) * size[0] + Math.abs(uy) * size[1]) / 2;
  const put = (t: number) => {
    const arrow: Point = [mid[0] + ux * t, mid[1] + uy * t];
    const at = [ux, uy].map((u, c) => Math.min(Math.max(MARGIN, arrow[c] - u * back - size[c] / 2), Math.max(MARGIN, map[c] - MARGIN - size[c]))) as Point;
    return { arrow, turn: Math.atan2(uy, ux), at };
  };
  for (let t = most; t > 0; t -= STEP) {
    const p = put(t);
    const all = [
      { x: p.at[0], y: p.at[1], w: size[0], h: size[1] },
      { x: p.arrow[0] - ARROW, y: p.arrow[1] - ARROW, w: 2 * ARROW, h: 2 * ARROW },
    ];
    if (!boxes.some((b) => all.some((a) => meet(a, b)))) return p;
  }
  return put(most);
}
