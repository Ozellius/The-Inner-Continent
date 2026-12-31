// The big paper map of the game (M; user, 29 Dec, TRANSMISSION 585): blank paper on which only the
// discovered ground shows, over the whole world. What was read at map detail has the full map;
// what was only seen from afar, its big shapes. Over it the places found, the paths, what the
// player wrote (notes.ts), the explorer's cross and the grid. Time goes on while it is open. A
// click adds no point to the way; the pen writes there (pen.ts).
import { api, type Cairn, type Find, type PaperPart, type PathLine, type Progress, type TestState, type Update, type WorldMaps } from "./api";
import { drawGrid } from "./grid";
import type { NotesLayer, Sheet } from "./notes";
import { INKS } from "./paper";
import type { MenuRow, Pen, Surface } from "./pen";
import { el } from "./places";
import { settings } from "./settings";
import { cairnAt, cairnSign, cairnSize, drawPlace, drawSign, EDGE, keyOf, stageOf } from "./signs";
import { drawPaths, drawTrails } from "./walk";

/** Pixels a km of the paper map; cells of a tile of 1 km (the same); pixels of a far cell. */
const PER_KM = 50;
const FAR = 5;
/** Side of a part, km (core/src/testmap.rs). */
const PART_KM = 20;
/** Clarity from which the ground has its whole map (core/src/know.rs, DETAIL). */
const DETAIL = 131;
/** The zooms, screen pixels a pixel of the map. */
const [LEAST, MOST] = [0.1, 6];
/** From so many pixels a km on, the places found and the cairns have their signs. */
const SIGNS_FROM = 28;
/** While it is open, what is known is asked for again after so many ms. */
const AGAIN = 1500;

export interface WorldMapHost {
  /** The world's side, km, and the part of it there is, km (the test map: its square). */
  km: number;
  square: { x0: number; y0: number; km: number } | null;
  state(): TestState | null;
  /** The paths of the ground around. */
  paths(): PathLine[];
  /** Asks the game for what is known of the world. */
  ask(): void;
  scale(px: number, text: string): void;
  /** It was opened, or closed. */
  shown(open: boolean): void;
  notes: NotesLayer;
  pen: Pen;
  /** The hidden places found, and how far the player is with each place, by its key. */
  finds(): Find[];
  progress(): Record<string, Progress>;
  cairns(): Cairn[];
  /** The animal trails found, and how the Legend draws them. */
  trails(): { lines: [number, number][][]; colour: string; width: number };
  /** The menu of a right click. */
  menu(rows: MenuRow[], at: [number, number]): void;
  /** A press anywhere on the map: whether it only closed a menu. */
  pressed(): boolean;
  /** It was drawn: what is said goes to its place. */
  placed(): void;
}
interface Part {
  at: PaperPart | null;
  /** Both pictures, and what is shown of them. */
  full: Uint8ClampedArray;
  far: Uint8ClampedArray;
  sheet: HTMLCanvasElement;
  /** 0 unknown, 1 big shapes, 2 the whole map. */
  level: Uint8Array;
}

/** A fixed noise, 0 to 1. */
const hash = (x: number, y: number): number => {
  let h = Math.imul(x, 374761393) + Math.imul(y, 668265263);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const soft = (x: number, y: number): number => {
  const [i, j] = [Math.floor(x), Math.floor(y)];
  const s = (t: number) => t * t * (3 - 2 * t);
  const [u, v] = [s(x - i), s(y - j)];
  const row = (b: number) => hash(i, b) + (hash(i + 1, b) - hash(i, b)) * u;
  return row(j) + (row(j + 1) - row(j)) * v;
};

export function worldMap(host: WorldMapHost) {
  const box = el("div", "world-map");
  box.hidden = true;
  const sheet = el("canvas", "paper-grid");
  const grid = el("canvas", "paper-grid");
  const wait = el("div", "well paper-wait corner");
  wait.hidden = true;
  box.append(sheet, grid, wait);
  // view: screen = (map px - origin) * zoom
  let [zoom, ox, oy] = [1, 0, 0];
  let known: { at: Map<string, number>; tiles: Uint8Array; far: Uint8Array; n: number; lines: PathLine[] } | null = null;
  const parts = new Map<string, Part | "drawing" | "none">();
  let frame = 0;
  let timer = 0;
  let framed = false;
  let failed = "";
  /** The map as it was drawn last. */
  let drawn: Sheet | null = null;

  const levelAt = (x: number, y: number): number => {
    if (!known) return 0;
    const [i, j] = [Math.floor(x / PER_KM), Math.floor(y / PER_KM)];
    const t = known.at.get(`${i}_${j}`);
    const v = t === undefined ? 0 : known.tiles[t + (y - j * PER_KM) * PER_KM + x - i * PER_KM];
    if (v >= DETAIL) return 2;
    if (v) return 1;
    if (!known.n) return 0;
    // (the far cells are 100 m wide: their edge is frayed, so that no square shows)
    const off = (s: number) => (soft(x / 7 + s, y / 7) + soft(x / 2.5, y / 2.5 + s) * 0.5 - 0.75) * 2.4 * FAR;
    const c = (w: number) => Math.min(known!.n - 1, Math.max(0, Math.floor(w / FAR)));
    return known.far[c(y + off(40)) * known.n + c(x + off(0))] ? 1 : 0;
  };
  /** Shows of a part what is known. */
  const reveal = (p: Part) => {
    if (!p.at) return;
    const m = Math.round(p.at.km * PER_KM);
    const [x0, y0] = [Math.round(p.at.x * PER_KM), Math.round(p.at.y * PER_KM)];
    // (one pixel more all round, for the smoothing)
    const w = m + 2;
    const raw = new Uint8Array(w * w);
    for (let j = 0; j < w; j++) for (let i = 0; i < w; i++) raw[j * w + i] = levelAt(x0 + i - 1, y0 + j - 1);
    const g = p.sheet.getContext("2d");
    if (!g) return;
    const out = g.createImageData(m, m);
    for (let j = 0; j < m; j++) {
      for (let i = 0; i < m; i++) {
        // single cells lost in the other side go with those around them
        let [one, two] = [0, 0];
        for (let b = 0; b < 3; b++) {
          for (let a = 0; a < 3; a++) {
            const v = raw[(j + b) * w + i + a];
            if (v) one++;
            if (v === 2) two++;
          }
        }
        const k = j * m + i;
        const level = two >= 5 ? 2 : one >= 5 ? 1 : 0;
        p.level[k] = level;
        if (!level) continue;
        const from = level === 2 ? p.full : p.far;
        for (let c = 0; c < 3; c++) out.data[4 * k + c] = from[4 * k + c];
        out.data[4 * k + 3] = 255;
      }
    }
    g.putImageData(out, 0, 0);
  };
  const fetchPart = async (key: string, i: number, j: number) => {
    parts.set(key, "drawing");
    note();
    try {
      const at = (await api()?.testPaper(i, j)) ?? null;
      if (!at) {
        parts.set(key, "none");
        failed = "This world has no bake yet: its paper map is drawn from it.";
        return;
      }
      const px = Math.round(at.km * PER_KM);
      const read = async (b: Uint8Array<ArrayBuffer>) => {
        const im = await createImageBitmap(new Blob([b], { type: "image/webp" }));
        const c = new OffscreenCanvas(px, px).getContext("2d", { willReadFrequently: true }) as OffscreenCanvasRenderingContext2D;
        c.drawImage(im, 0, 0);
        im.close();
        return c.getImageData(0, 0, px, px).data;
      };
      const [full, far] = await Promise.all([read(at.paper), read(at.far)]);
      const own = el("canvas");
      own.width = own.height = px;
      const p: Part = { at, full, far, sheet: own, level: new Uint8Array(px * px) };
      reveal(p);
      parts.set(key, p);
    } catch (e) {
      // (asked again when the map is opened again)
      parts.delete(key);
      failed = `A part of the paper map could not be drawn: ${e instanceof Error ? e.message : String(e)}`;
    } finally {
      note();
      ask();
    }
  };
  const note = () => {
    const left = [...parts.values()].filter((p) => p === "drawing").length;
    wait.textContent = left ? "Drawing the paper map (once for each part of the world)…" : failed;
    wait.hidden = !wait.textContent;
    box.dataset.drawn = left ? "" : "yes";
  };
  /** The parts on which something is known, those near the explorer first. */
  const needed = (): [number, number][] => {
    if (!known) return [];
    if (host.square) return [[0, 0]];
    const all = new Map<string, [number, number]>();
    const add = (x: number, y: number) => {
      const c: [number, number] = [Math.floor(x / PART_KM), Math.floor(y / PART_KM)];
      all.set(c.join("_"), c);
    };
    for (const k of known.at.keys()) add(...(k.split("_").map(Number) as [number, number]));
    for (let k = 0; k < known.far.length; k++) if (known.far[k]) add(((k % known.n) * FAR) / PER_KM, (Math.floor(k / known.n) * FAR) / PER_KM);
    const s = host.state();
    const far = ([i, j]: [number, number]) => (s ? Math.hypot((i + 0.5) * PART_KM - s.x, (j + 0.5) * PART_KM - s.y) : 0);
    return [...all.values()].sort((a, b) => far(a) - far(b));
  };

  const area = () => ({ width: box.clientWidth, height: box.clientHeight });
  const draw = () => {
    frame = 0;
    if (box.hidden) return;
    const { width: w, height: h } = area();
    const dpr = window.devicePixelRatio;
    if (sheet.width !== Math.round(w * dpr) || sheet.height !== Math.round(h * dpr)) {
      sheet.width = Math.round(w * dpr);
      sheet.height = Math.round(h * dpr);
    }
    const g = sheet.getContext("2d");
    const s = host.state();
    if (!g || !s) return;
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.clearRect(0, 0, w, h);
    const side = host.km * PER_KM * zoom;
    g.fillStyle = settings().fog;
    g.fillRect(-ox * zoom, -oy * zoom, side, side);
    g.filter = `saturate(${settings().saturation}%)`;
    g.imageSmoothingEnabled = zoom < 3;
    g.imageSmoothingQuality = "high";
    for (const p of parts.values()) {
      if (typeof p === "string" || !p.at) continue;
      const px = p.at.km * PER_KM * zoom;
      const [x, y] = [(p.at.x * PER_KM - ox) * zoom, (p.at.y * PER_KM - oy) * zoom];
      if (x < w && y < h && x + px > 0 && y + px > 0) g.drawImage(p.sheet, x, y, px, px);
    }
    g.filter = "none";
    // the altitudes on the contours of the ground known, always the same size
    g.font = '600 11px "IBM Plex Mono", monospace';
    g.textAlign = "center";
    g.textBaseline = "middle";
    g.lineWidth = 4;
    g.lineJoin = g.lineCap = "round";
    for (const p of parts.values()) {
      if (typeof p === "string" || !p.at) continue;
      const m = Math.round(p.at.km * PER_KM);
      const on = (x: number, y: number) => x >= 0 && y >= 0 && x < m && y < m && p.level[Math.floor(y) * m + Math.floor(x)] === 2;
      for (const [x, y, turn, alt, from, ink, ground] of p.at.numbers) {
        if (from > zoom * 1.01) break;
        const [sx, sy] = [(p.at.x * PER_KM + x - ox) * zoom, (p.at.y * PER_KM + y - oy) * zoom];
        if (sx < -20 || sy < -20 || sx > w + 20 || sy > h + 20) continue;
        const a = (turn * Math.PI) / 180;
        const [ex, ey] = [(Math.cos(a) * 16) / zoom, (Math.sin(a) * 16) / zoom];
        if (![-1, 0, 1].every((e) => on(x + e * ex, y + e * ey))) continue;
        g.save();
        g.translate(sx, sy);
        g.rotate(a);
        g.strokeStyle = ground;
        g.strokeText(String(alt), 0, 0.5);
        g.fillStyle = INKS[ink] ?? INKS[0];
        g.fillText(String(alt), 0, 0.5);
        g.restore();
      }
    }
    const at = (x: number, y: number): [number, number] => [(x * PER_KM - ox) * zoom, (y * PER_KM - oy) * zoom];
    const [size, perKm] = [Math.min(1.2, Math.max(0.55, zoom / 2)), PER_KM * zoom];
    const trails = host.trails();
    drawTrails(g, trails.lines, at, size, trails.colour, trails.width);
    drawPaths(g, [...(known?.lines ?? []), ...host.paths()], at, size);
    // the signs of the places that can bear a name, of all that was found, of the cairns
    const finds = host.finds();
    const keys = new Set(finds.map(keyOf));
    const parted = [...parts.values()].flatMap((p) => (typeof p === "string" || !p.at ? [] : p.at.names));
    drawn = {
      g,
      at,
      perKm,
      width: w,
      height: h,
      shade: (c) => c,
      night: false,
      knows: (x, y, far) => levelAt(Math.floor(x * PER_KM), Math.floor(y * PER_KM)) >= (far ? 1 : 2),
      found: (key) => keys.has(key),
      named: parted,
    };
    const look = { edge: EDGE.day, size: Math.min(1, Math.max(0.6, perKm / 90)) };
    const on = ([x, y]: [number, number]) => x > -20 && y > -20 && x < w + 20 && y < h + 20;
    const stages = host.progress();
    for (const [p, rank] of host.notes.points(drawn)) {
      const q = at(p.x, p.y);
      const kind = host.notes.row(p)?.kind ?? "";
      if (on(q) && !keys.has(p.key)) drawPlace(g, { kind, x: p.x, y: p.y, z: p.z, m: { tier: rank < 3 ? 3 : 1 } }, ...q, look, perKm > 90);
    }
    if (perKm >= SIGNS_FROM) {
      for (const f of finds) {
        const q = at(f.x, f.y);
        if (on(q)) drawPlace(g, f, ...q, { ...look, progress: stages[stageOf(f)] });
      }
      for (const c of host.cairns()) {
        const q = cairnAt(at(c.x, c.y), at(s.x, s.y));
        if (on(q)) drawSign(g, cairnSign(c), ...q, { ...look, size: cairnSize(c) * look.size });
      }
    }
    host.notes.draw(drawn, host.pen.but(), host.pen.areas());
    host.pen.draw();
    const [ex, ey] = at(s.x, s.y);
    crossAt = [ex, ey];
    host.placed();
    for (const [width, colour] of [[6, "#f7f4ea"], [2.5, settings().cross]] as const) {
      g.beginPath();
      g.moveTo(ex - 9, ey);
      g.lineTo(ex + 9, ey);
      g.moveTo(ex, ey - 9);
      g.lineTo(ex, ey + 9);
      g.lineWidth = width;
      g.strokeStyle = colour;
      g.stroke();
    }
    drawGrid(grid, host.km, ox / PER_KM, oy / PER_KM, zoom * PER_KM);
    let L = 0.1;
    for (const c of [0.1, 0.2, 0.5, 1, 2, 5, 10, 20, 50, 100]) if (c * PER_KM * zoom <= 150) L = c;
    host.scale(L * PER_KM * zoom, L >= 1 ? `${L} km` : `${L * 1000} m`);
  };
  /** Where the explorer is, px. */
  let crossAt: [number, number] | null = null;
  const ask = () => {
    if (!frame) frame = requestAnimationFrame(draw);
  };
  const centre = () => {
    const s = host.state();
    if (!s) return;
    const { width, height } = area();
    ox = s.x * PER_KM - width / 2 / zoom;
    oy = s.y * PER_KM - height / 2 / zoom;
    ask();
  };
  /** The explorer in the middle, as much of the known ground as fits around them. */
  const frameIt = () => {
    const s = host.state();
    if (!s || !known) return;
    let far = 3;
    for (const k of known.at.keys()) {
      const [i, j] = k.split("_").map(Number);
      far = Math.max(far, Math.abs(i + 0.5 - s.x) + 0.5, Math.abs(j + 0.5 - s.y) + 0.5);
    }
    const { width, height } = area();
    zoom = Math.min(2, Math.max(0.35, (0.47 * Math.min(width, height)) / (far * PER_KM)));
    centre();
  };
  const zoomAt = (f: number, x: number, y: number) => {
    const nz = Math.min(MOST, Math.max(LEAST, zoom * f));
    ox += x / zoom - x / nz;
    oy += y / zoom - y / nz;
    zoom = nz;
    ask();
  };
  const zoomMiddle = (closer: boolean) => zoomAt(closer ? 1.25 : 0.8, area().width / 2, area().height / 2);

  box.addEventListener("wheel", (ev) => {
    ev.preventDefault();
    const r = box.getBoundingClientRect();
    zoomAt(ev.deltaY < 0 ? 1.25 : 0.8, ev.clientX - r.left, ev.clientY - r.top);
  });
  let drag: { x: number; y: number; moved: boolean } | null = null;
  /** The pen has the pointer. */
  let writes = false;
  const spot = (ev: MouseEvent): [number, number] => {
    const r = box.getBoundingClientRect();
    return [ev.clientX - r.left, ev.clientY - r.top];
  };
  const surface: Surface = {
    sheet: () => (box.hidden ? null : drawn),
    km: (x, y) => [(x / zoom + ox) / PER_KM, (y / zoom + oy) / PER_KM],
    live: false,
    redraw: () => ask(),
  };
  box.addEventListener("contextmenu", (ev) => {
    ev.preventDefault();
    host.menu(host.pen.rows(...spot(ev)), spot(ev));
  });
  /** The press only closed a menu. */
  let shut = false;
  box.addEventListener("pointerdown", (ev) => {
    shut = host.pressed();
    // (the right button opens the menu, the middle one always moves the map)
    if (ev.button === 2) return;
    box.setPointerCapture(ev.pointerId);
    if (ev.button === 0 && !shut && host.pen.down(...spot(ev))) writes = true;
    else drag = { x: ev.clientX, y: ev.clientY, moved: false };
  });
  box.addEventListener("pointermove", (ev) => {
    if (writes) return host.pen.move(...spot(ev));
    if (!drag || (!drag.moved && Math.abs(ev.clientX - drag.x) + Math.abs(ev.clientY - drag.y) <= 3)) return;
    ox -= (ev.clientX - drag.x) / zoom;
    oy -= (ev.clientY - drag.y) / zoom;
    drag = { x: ev.clientX, y: ev.clientY, moved: true };
    ask();
  });
  for (const e of ["pointerup", "pointercancel"] as const) {
    box.addEventListener(e, (ev) => {
      const still = e === "pointerup" && drag && !drag.moved;
      drag = null;
      if (writes) host.pen.up();
      writes = false;
      if (still && !shut) host.pen.click(...spot(ev));
    });
  }
  window.addEventListener("resize", ask);
  window.addEventListener("settings", ask);

  let stale = false;
  const open = (yes: boolean) => {
    if (yes === !box.hidden) return;
    box.hidden = !yes;
    window.clearInterval(timer);
    host.shown(yes);
    if (!yes) return;
    failed = "";
    framed = false;
    for (const [k, p] of parts) if (p === "none") parts.delete(k);
    note();
    host.ask();
    timer = window.setInterval(() => {
      if (stale) host.ask();
      stale = false;
    }, AGAIN);
  };

  return {
    box,
    surface,
    /** Draws it again, if it is open. */
    redraw: () => ask(),
    isOpen: () => !box.hidden,
    cross: () => crossAt,
    toggle: () => open(box.hidden !== false),
    close: () => open(false),
    centre,
    zoom: zoomMiddle,
    /** The explorer moved, or a path changed. */
    moved: () => {
      if (!box.hidden) ask();
    },
    /** Something new was seen. */
    learnt: () => (stale = true),
    hear(a: NonNullable<Update["atlas"]>, maps: Partial<WorldMaps>) {
      const cells = PER_KM * PER_KM;
      known = { at: new Map(a.tiles.map((t, k) => [t.join("_"), k * cells])), tiles: maps.tiles ?? new Uint8Array(), far: maps.far ?? new Uint8Array(), n: a.far ?? 0, lines: a.lines };
      for (const p of parts.values()) if (typeof p !== "string") reveal(p);
      if (!framed && !box.hidden) {
        framed = true;
        frameIt();
      }
      for (const [i, j] of needed()) if (!parts.has(`${i}_${j}`)) void fetchPart(`${i}_${j}`, i, j);
      ask();
    },
    /** The key was used. */
    onKey(ev: KeyboardEvent): boolean {
      if (box.hidden) return false;
      if (ev.key === "Escape") open(false);
      else if (ev.key.startsWith("Arrow")) {
        const d = 120 / zoom;
        ox += ev.key === "ArrowLeft" ? -d : ev.key === "ArrowRight" ? d : 0;
        oy += ev.key === "ArrowUp" ? -d : ev.key === "ArrowDown" ? d : 0;
        ask();
      } else return false;
      return true;
    },
    dispose() {
      window.clearInterval(timer);
      cancelAnimationFrame(frame);
      window.removeEventListener("resize", ask);
      window.removeEventListener("settings", ask);
    },
  };
}
