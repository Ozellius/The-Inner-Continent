// The map grid for sharing positions (design, Map grid for sharing positions, 26 Nov): columns A
// to Y and rows 1 to 25 over the whole world, a 0 to 9 sub-grid inside a square once zoomed in
// ("M14 3-7": the third tenth from the west, the seventh from the north, both counted from 0).
// Drawn over a map by the client: the map's picture is never drawn again for it.
const SIDE = 25;
const LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXY";
/** A square at least this wide on screen (pixels) carries its ID, then its sub-grid. */
const ID_FROM = 52;
const SUB_FROM = 420;
/** Height of the strip with the letters, width of the one with the numbers. */
const TOP = 20;
const LEFT = 24;

const inside = (v: number, km: number) => Math.min(km * (1 - 1e-9), Math.max(0, v));

/** The grid square of a point: "M14", or "M14 3-7" with its tenths. */
export function gridRef(x: number, y: number, km: number, tenths = false): string {
  const [u, v] = [inside(x, km), inside(y, km)].map((p) => (p / km) * SIDE);
  const ref = `${LETTERS[Math.floor(u)]}${Math.floor(v) + 1}`;
  return tenths ? `${ref} ${Math.floor((u % 1) * 10)}-${Math.floor((v % 1) * 10)}` : ref;
}

/** Draws the grid of a world of `km` km on a canvas laid over the map. The canvas's corner shows
 * the point (x0, y0) km and a kilometre is `scale` pixels. */
export function drawGrid(canvas: HTMLCanvasElement, km: number, x0: number, y0: number, scale: number): void {
  const [w, h, dpr] = [canvas.clientWidth, canvas.clientHeight, window.devicePixelRatio];
  if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
  }
  const g = canvas.getContext("2d");
  if (!g) return;
  const css = getComputedStyle(document.documentElement);
  const [ink, screen] = [css.getPropertyValue("--text"), css.getPropertyValue("--screen")];
  g.setTransform(dpr, 0, 0, dpr, 0, 0);
  g.clearRect(0, 0, w, h);
  const cell = (km / SIDE) * scale;
  const [left, top] = [-x0 * scale, -y0 * scale];
  const [right, bottom] = [left + SIDE * cell, top + SIDE * cell];
  const sub = cell >= SUB_FROM;

  // the lines, dark with a light edge so they read on any ground; the tenths thinner
  const lines = (step: number, width: number, colour: string) => {
    g.beginPath();
    const n = Math.round((SIDE * cell) / step);
    for (let i = Math.max(0, Math.floor(-left / step)); i <= n && left + i * step <= w; i++) {
      const x = Math.round(left + i * step) + 0.5;
      g.moveTo(x, Math.max(0, top));
      g.lineTo(x, Math.min(h, bottom));
    }
    for (let i = Math.max(0, Math.floor(-top / step)); i <= n && top + i * step <= h; i++) {
      const y = Math.round(top + i * step) + 0.5;
      g.moveTo(Math.max(0, left), y);
      g.lineTo(Math.min(w, right), y);
    }
    g.lineWidth = width;
    g.strokeStyle = colour;
    g.stroke();
  };
  if (sub) lines(cell / 10, 1, "rgb(43 38 32 / 32%)");
  lines(cell, 3, "rgb(247 244 236 / 55%)");
  lines(cell, 1, "rgb(43 38 32 / 85%)");

  const squares = (from: number, size: number) => {
    const out: number[] = [];
    for (let i = Math.max(0, Math.floor(-from / cell)); i < SIDE && from + i * cell < size; i++) out.push(i);
    return out;
  };
  const [cols, rows] = [squares(left, w), squares(top, h)];

  // each square's ID in its corner, or in the corner of the part in view
  if (cell >= ID_FROM) {
    const size = cell >= 110 ? 14 : 11;
    g.font = `600 ${size}px "IBM Plex Mono", monospace`;
    g.textAlign = "left";
    g.textBaseline = "top";
    g.lineJoin = "round";
    g.lineWidth = 3;
    g.strokeStyle = "rgb(247 244 236 / 85%)";
    g.fillStyle = "#2b2620";
    for (const c of cols) {
      for (const r of rows) {
        const id = LETTERS[c] + (r + 1);
        const [x, y] = [Math.max(left + c * cell, LEFT) + 5, Math.max(top + r * cell, TOP) + 5];
        // no room left beside the strips
        if (x + id.length * size * 0.6 > left + (c + 1) * cell || y + size > top + (r + 1) * cell) continue;
        g.strokeText(id, x, y);
        g.fillText(id, x, y);
      }
    }
  }

  // the letters along the top and the numbers along the left, always in view: in the middle of
  // their square, or as a tab at its start once the tenths are there
  g.fillStyle = screen;
  g.fillRect(0, 0, w, TOP);
  g.fillRect(0, 0, LEFT, h);
  g.textAlign = "center";
  g.textBaseline = "middle";
  const [bold, small] = ['600 12px "IBM Plex Mono", monospace', '400 11px "IBM Plex Mono", monospace'];
  const strip = (list: number[], from: number, size: number, start: number, tab: number, name: (i: number) => string, put: (text: string, at: number) => void, block: (at: number) => void) => {
    for (const i of list) {
      const a = Math.max(start, from + i * cell);
      const b = Math.min(size, from + (i + 1) * cell);
      if (b - a < tab) continue;
      g.font = bold;
      g.fillStyle = ink;
      if (!sub) {
        put(name(i), (a + b) / 2);
        continue;
      }
      block(a);
      g.fillStyle = screen;
      put(name(i), a + tab / 2);
      g.font = small;
      g.fillStyle = ink;
      for (let k = 0; k < 10; k++) {
        const at = from + (i + (k + 0.5) / 10) * cell;
        if (at > a + tab + 5 && at < b) put(String(k), at);
      }
    }
  };
  strip(cols, left, w, LEFT, 15, (i) => LETTERS[i], (t, at) => g.fillText(t, at, TOP / 2 + 1), (at) => g.fillRect(at, 0, 15, TOP));
  strip(rows, top, h, TOP, 15, (i) => String(i + 1), (t, at) => g.fillText(t, LEFT / 2, at + 1), (at) => g.fillRect(0, at, LEFT, 15));
}
