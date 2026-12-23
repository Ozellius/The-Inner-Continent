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
/** Unknown pockets of so few cells are noise: they are cleared (prototype, walkFogClean). */
const POCKET = 4;

export class Sight {
  readonly now: Uint8Array;
  readonly best: Uint8Array;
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
  }

  /** The ground in view from a point, km from the square's corner. */
  stand(x: number, y: number, ground: { clear: Uint8Array; stretch: Uint8Array }): void {
    const [x0, y0] = [(x * 1000) / this.cellM - 0.5, (y * 1000) / this.cellM - 0.5];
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
  }
  /** Looks round with these distances (m): big shapes, map detail, every symbol. */
  look(shapes: number, detail: number, symbols: number): void {
    const { now, best, cells, far, less } = this;
    let more = false;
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
      if (v > best[cells[q]]) {
        best[cells[q]] = v;
        more = true;
      }
    }
    if (more) this.clean();
  }
  /** How clearly a point shows now and how clearly it was ever seen, 0 to 3. */
  of(x: number, y: number): { now: number; best: number } {
    const c = (v: number) => Math.min(this.n - 1, Math.max(0, Math.floor((v * 1000) / this.cellM)));
    const k = c(y) * this.n + c(x);
    return { now: this.now[k] / UNIT, best: this.best[k] / UNIT };
  }
  private clean(): void {
    const { n, best } = this;
    const seen = new Uint8Array(n * n);
    const stack: number[] = [];
    for (let c = 0; c < n * n; c++) {
      if (best[c] || seen[c]) continue;
      const pocket: number[] = [];
      stack.push(c);
      seen[c] = 1;
      let size = 0;
      while (stack.length) {
        const q = stack.pop() as number;
        if (++size <= POCKET) pocket.push(q);
        const [i0, j0] = [q % n, Math.floor(q / n)];
        for (let j = Math.max(0, j0 - 1); j <= Math.min(n - 1, j0 + 1); j++) {
          for (let i = Math.max(0, i0 - 1); i <= Math.min(n - 1, i0 + 1); i++) {
            const k = j * n + i;
            if (best[k] || seen[k]) continue;
            seen[k] = 1;
            stack.push(k);
          }
        }
      }
      if (size <= POCKET) for (const k of pocket) best[k] = UNIT;
    }
  }
}
