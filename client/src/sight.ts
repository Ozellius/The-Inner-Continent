// What the explorer sees and knows of the test map: from the ground in view (core/src/see.rs)
// and the distances of the moment (sky.rs), how clearly each cell shows now, and the clearest it
// was ever seen, which stays on the map for good (design v65 to v69; user, 23 Dec). Clarity:
// 0 nothing, 1 big shapes, 2 map detail, 3 every symbol. In the game itself this belongs to the
// core, with the rest of the player's knowledge (M3).

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
/** Clarity 0 to 3 in a byte. */
const UNIT = 84;
/** Unknown pockets of so few cells (2 ha) are cleared: they show as clearly as the ground around
 * them (user, 23 and 24 Dec; the prototype cleared 4 cells). */
const POCKET = 50;
/** Known ground of so few cells (1 ha) lost in the unknown is not drawn, though it is kept. */
const SPECK = 25;
/** The edge of the known ground is smoothed over so many cells each way, twice. */
const ROUND = 2;
/** The known ground ends at this cover (skymap.ts draws the line at .42). */
const EDGE = 107;
/** The map detail and the symbols are drawn from these clarities on (user, 24 Dec: sharp edges,
 * no blur between the levels). */
const DETAIL = 1.55 * UNIT;
const SYMBOLS = 2.5 * UNIT;

export class Sight {
  readonly now: Uint8Array;
  /** The clearest each cell was ever seen, the cleared pockets filled in. */
  readonly best: Uint8Array;
  /** The same without the pockets: only what was truly seen. */
  private readonly seen: Uint8Array;
  /** To draw: the ground known, known at map detail and known at every symbol, each with a
   * smooth edge (0 to 255, the edge at 107). */
  readonly cover: Uint8Array;
  readonly detail: Uint8Array;
  readonly symbols: Uint8Array;
  private at = 0;
  private stale = true;
  /** The cells in view: their number, how far each seems (m; 0 by one's feet) and the share of
   * a level that the plants in between take away. */
  private cells = new Int32Array(0);
  private far = new Float32Array(0);
  private less = new Float32Array(0);
  constructor(
    private readonly n: number,
    private readonly cellM: number,
  ) {
    this.now = new Uint8Array(n * n);
    this.best = new Uint8Array(n * n);
    this.seen = new Uint8Array(n * n);
    this.cover = new Uint8Array(n * n);
    this.detail = new Uint8Array(n * n);
    this.symbols = new Uint8Array(n * n);
  }

  /** The ground in view from a point, km from the square's corner. */
  stand(x: number, y: number, ground: { clear: Uint8Array; stretch: Uint8Array }): void {
    const [x0, y0] = [(x * 1000) / this.cellM - 0.5, (y * 1000) / this.cellM - 0.5];
    const c = (v: number) => Math.min(this.n - 1, Math.max(0, Math.round(v)));
    this.at = c(y0) * this.n + c(x0);
    this.stale = true;
    const cells: number[] = [];
    for (let k = 0; k < ground.clear.length; k++) if (ground.clear[k]) cells.push(k);
    this.cells = Int32Array.from(cells);
    // the distance is stretched by a slow noise, so the zones are never circles
    this.far = Float32Array.from(cells, (k) => {
      const d = Math.hypot((k % this.n) - x0, Math.floor(k / this.n) - y0);
      return d <= 2.3 ? 0 : d * this.cellM * (0.75 + (0.5 * ground.stretch[k]) / 255);
    });
    this.less = Float32Array.from(cells, (k) => smooth(0.85, 0.5, ground.clear[k] / 255));
    this.now.fill(0);
  }
  forget(): void {
    this.best.fill(0);
    this.seen.fill(0);
    this.stale = true;
  }
  /** Looks round with these distances (m): big shapes, map detail, every symbol. */
  look(shapes: number, detail: number, symbols: number): void {
    const { now, best, seen, cells, far, less } = this;
    let more = this.stale;
    for (let q = 0; q < cells.length; q++) {
      const m = far[q];
      let c = 3;
      if (m > 0) {
        const there = 1 - smooth(0.75 * shapes, 1.15 * shapes, m);
        c = there * (3 - smooth(0.75 * detail, 1.2 * detail, m) - smooth(0.67 * symbols, 1.54 * symbols, m));
        // through plants, up to one level less, never below big shapes
        if (c > 1) c = Math.max(1, c - less[q]);
      }
      const v = Math.round(c * UNIT);
      now[cells[q]] = v;
      if (v > seen[cells[q]]) {
        seen[cells[q]] = v;
        best[cells[q]] = Math.max(best[cells[q]], v);
        more = true;
      }
    }
    if (more) this.tidy();
    this.stale = false;
  }
  /** How clearly a point shows now and how clearly it was ever seen, 0 to 3. */
  of(x: number, y: number): { now: number; best: number } {
    const c = (v: number) => Math.min(this.n - 1, Math.max(0, Math.floor((v * 1000) / this.cellM)));
    const k = c(y) * this.n + c(x);
    return { now: this.now[k] / UNIT, best: this.best[k] / UNIT };
  }
  /** Clears the small pockets of unknown, then draws the edges of the three levels. */
  private tidy(): void {
    const { n, best, seen, cover } = this;
    // (the pockets cleared before again too: the ground around them may show more clearly now)
    const pockets = new Set(this.small((q) => seen[q] === 0, POCKET));
    for (let k = 0; k < n * n; k++) if (best[k] && !seen[k]) pockets.add(k);
    this.fill([...pockets]);
    // (rounding the edge shrinks some pockets under the limit: those are cleared as well)
    for (let turn = 0; turn < 3; turn++) {
      this.round(1, cover);
      const left = this.small((q) => cover[q] < EDGE, POCKET);
      if (!left.length) break;
      this.fill(left.filter((k) => !best[k]));
      if (turn === 2) for (const k of left) cover[k] = Math.max(cover[k], EDGE + 10);
    }
    this.round(DETAIL, this.detail);
    this.round(SYMBOLS, this.symbols);
  }
  /** Fills cells from the known ground around them inward: each as clear as the mean of its
   * known neighbours, never less than it was. */
  private fill(cells: number[]): void {
    const { n, best } = this;
    const open = new Set(cells);
    while (open.size) {
      const ring: [number, number][] = [];
      for (const k of open) {
        const [i, j] = [k % n, Math.floor(k / n)];
        let [sum, count] = [0, 0];
        for (let y = Math.max(0, j - 1); y <= Math.min(n - 1, j + 1); y++) {
          for (let x = Math.max(0, i - 1); x <= Math.min(n - 1, i + 1); x++) {
            const q = y * n + x;
            if (open.has(q) || !best[q]) continue;
            sum += best[q];
            count++;
          }
        }
        if (count) ring.push([k, sum / count]);
      }
      if (!ring.length) break;
      for (const [k, v] of ring) {
        best[k] = Math.max(best[k], Math.round(v));
        open.delete(k);
      }
    }
  }
  /** The ground known at least this clearly, without its specks, its edge smoothed. */
  private round(least: number, cover: Uint8Array): void {
    const { n, best } = this;
    let v: Float32Array = Float32Array.from(best, (b) => (b >= least ? 255 : 0));
    for (const k of this.small((q) => best[q] >= least, SPECK)) v[k] = 0;
    // (inside the known ground, small dimmer pockets are drawn as clearly as around them)
    if (least > 1) for (const k of this.small((q) => v[q] === 0, POCKET)) v[k] = 255;
    let to: Float32Array = new Float32Array(n * n);
    const wide = 2 * ROUND + 1;
    for (const step of [1, n, 1, n]) {
      for (let a = 0; a < n; a++) {
        const first = step === 1 ? a * n : a;
        const last = first + step * (n - 1);
        // a running sum along the row or the column; the border cells count again past the end
        let t = v[first] * (ROUND + 1);
        for (let d = 1; d <= ROUND; d++) t += v[first + step * d];
        for (let b = 0, k = first; b < n; b++, k += step) {
          to[k] = t / wide;
          t += (b + ROUND + 1 < n ? v[k + step * (ROUND + 1)] : v[last]) - (b >= ROUND ? v[k - step * ROUND] : v[first]);
        }
      }
      [v, to] = [to, v];
    }
    for (let k = 0; k < n * n; k++) cover[k] = v[k];
  }
  /** The cells of the patches of at most `most` cells where `is` holds (diagonals touch), but
   * never the patch the explorer stands on. */
  private small(is: (k: number) => boolean, most: number): number[] {
    const { n } = this;
    // 1 where it holds, 0 elsewhere and once visited
    const left = new Uint8Array(n * n);
    for (let k = 0; k < n * n; k++) left[k] = is(k) ? 1 : 0;
    const queue = new Int32Array(n * n);
    const out: number[] = [];
    for (let c = 0; c < n * n; c++) {
      if (!left[c]) continue;
      let end = 0;
      let here = false;
      queue[end++] = c;
      left[c] = 0;
      for (let q = 0; q < end; q++) {
        const k = queue[q];
        if (k === this.at) here = true;
        const i = k % n;
        const [w, e] = [i > 0 ? -1 : 0, i < n - 1 ? 1 : 0];
        for (let row = k >= n ? k - n : k; row <= k + n && row < n * n; row += n) {
          for (let m = row + w; m <= row + e; m++) {
            if (!left[m]) continue;
            left[m] = 0;
            queue[end++] = m;
          }
        }
      }
      if (end <= most && !here) for (let q = 0; q < end; q++) out.push(queue[q]);
    }
    return out;
  }
}
