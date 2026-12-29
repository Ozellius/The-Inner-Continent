// The sandbox's Test map tab (GM6a, GM6d): one fixed square of a world, the same at every
// launch, or the square of 10 km around a point of any generated world (opened from the Map
// library), with its places, the start of the explorer and the hash of the world state. The core
// draws the map (whole at 4 m a pixel, then 2 km sheets at 1 m a pixel, once); the graphics
// card lays the season, the plants, snow, ice and light over it (skymap.ts), moved by the live
// panel (live.ts); the marks, the grid and the explorer's cross are drawn here. Drag to pan, the wheel
// to zoom. Over the map lies the game's own interface (gameui.ts) with its keys (keys.ts); the
// sandbox's tools take Shift: F for the whole map, R for the grid, N to play the day, V for what
// the explorer has seen, D for the debug layer, A for the scenarios, X to fold the sandbox's
// column and tabs away and see the game's screen alone.
import { api, type Intent, type Knowledge, type Place, type TestDay, type TestMap, type TestState, type Update } from "./api";
import { cellAt, type DebugData, type Drawn, frameTimes, hover, rowsBox, rowsOf, textsBox, textsOf } from "./debug";
import { gameUi } from "./gameui";
import { drawGrid, gridRef } from "./grid";
import { gameKey, toolChip, toolKey } from "./keys";
import { legend } from "./legend";
import { type Live, livePanel, rowAt } from "./live";
import { tape } from "./look";
import { el, fmt, KINDS, MARK, rulesBox } from "./places";
import { ridgeHover } from "./ridges";
import { scenarios } from "./scenarios";
import { type Play, play } from "./play";
import { settings } from "./settings";
import { type ShadowStyle, type SkyMap, skyMap } from "./skymap";
import { type Walker, walker } from "./walk";

/** Side of a sheet, km (core/src/testmap.rs). */
const SHEET_KM = 2;
/** The zooms of the map, metres a pixel, and the first one (user, 14 and 26 Dec, TRANSMISSION
 * 384); the game knows no other. */
const STEPS = [4, 2, 1, 0.5];
const DEFAULT_STEP = 1;
/** Pixels a km of the sheets. */
const FULL = 1000;
/** The marks stand out of the night's dark ground: brightened this much. */
const NIGHT_LIT = 2.1;
/** The sheets are shown once a km is this wide on screen, px. */
const SHEETS_FROM = 380;
/** On the explorer's map, the sheets without symbols are shown from this width on: the ground
 * known at map detail keeps clean edges from close too. */
const GROUND_FROM = 600;
/** Sheets kept in memory. */
const KEEP = 14;
/** The pictures of the whole square: the map, its ground at map detail, its big shapes as seen
 * from afar, and where the forests are (core/src/testmap.rs). */
const GROUND = ["whole", "masses", "far", "woods"];
const NEAR_KM = 0.5;
const css = (c: number) => `#${c.toString(16).padStart(6, "0")}`;

export interface TestView {
  shown(): void;
  /** true when the key was used */
  onKey(ev: KeyboardEvent): boolean;
  /** Lets the player move the boxes of the interface. */
  moveBoxes(done: () => void): void;
  dispose(): void;
}

/** Cells a side of what the explorer knows, and a level of clarity in it (core/src/know.rs). */
const KNOW_N = 500;
const LEVEL = 84;

/** A point of a generated world, opened live with the 10 km around it. */
export interface LiveAt {
  code: string;
  label: string;
  x: number;
  y: number;
}

/** The test map, or with `at` the square of a generated world; `leave` goes back to the test map. */
export function showTestMap(host: HTMLElement, openSettings: () => void, at: LiveAt | null = null, leave: () => void = () => {}): TestView {
  const side = el("aside", "side");
  const about = el("div", "about");
  const card = el("div", "card");
  const layers = el("div", "layers");
  const boxed = (title: string, part: HTMLElement) => {
    const b = el("section", "box");
    const well = el("div", "well");
    well.append(part);
    b.append(tape(title), well);
    side.append(b);
    return b;
  };
  const tools = el("div", "test-btns");
  const where = el("div", "test-where");
  const aboutBox = boxed(at ? "Live view" : "Test map", about);
  aboutBox.querySelector(".well")?.append(where, tools);
  const liveWell = el("div");
  const liveBox = boxed("Live", liveWell);
  const sceneWell = el("div");
  const sceneBox = boxed("Scenarios", sceneWell);
  sceneBox.classList.add("scene-box");
  sceneBox.hidden = true;
  const cardBox = boxed("Place", card);
  cardBox.hidden = true;
  const layersBox = boxed("Layers", layers);

  const port = el("div", "paper-port test-port");
  const layer = el("div", "paper-layer");
  const marks = el("canvas", "paper-grid");
  const grid = el("canvas", "paper-grid");
  grid.hidden = true;
  port.append(layer, marks, grid);
  const wait = el("div", "well paper-wait");
  const btn = (key: string, text: string, run: () => void) => {
    const b = el("button", "small");
    b.type = "button";
    b.append(toolChip(key), ` ${text}`);
    b.addEventListener("click", run);
    return b;
  };
  const gridBtn = btn("R", "Grid", () => setGrid(grid.hidden !== false));
  const debugBtn = btn("D", "Debug", () => setDebug(!probe.on));
  debugBtn.setAttribute("aria-pressed", "false");
  // the scenarios take the place of the live panel and the layers, so the column still fits
  const sceneBtn = btn("A", "Scenarios", () => setScenes(sceneBox.hidden !== false));
  sceneBtn.setAttribute("aria-pressed", "false");
  sceneBtn.hidden = true;
  const setScenes = (yes: boolean) => {
    if (sceneBtn.hidden) return;
    sceneBox.hidden = !yes;
    liveBox.hidden = layersBox.hidden = yes;
    sceneBtn.setAttribute("aria-pressed", String(yes));
    if (yes) side.scrollTop = 0;
  };
  tools.append(gridBtn, btn("F", "Whole map", () => fit()), debugBtn);
  // (on the title's line: the column has no height to spare)
  sceneBtn.classList.add("scene-open");
  aboutBox.append(sceneBtn);
  if (at) tools.append(btn("B", "Back to the test map", leave));
  const box = el("div", "test-map");
  const gui = gameUi({ move: () => walk?.go(), settings: openSettings, centre: () => centre(), zoom: (closer) => zoomMiddle(closer), legend: () => keyed?.refresh() });
  // the sandbox's own parts fold away, by X or by the small key beside Surroundings
  const foldBtn = el("button", "small test-fold");
  foldBtn.type = "button";
  const setFold = (yes: boolean) => {
    const before = area();
    host.classList.toggle("folded", yes);
    foldBtn.replaceChildren(toolChip("X"), yes ? " ▸" : " ◂");
    foldBtn.title = yes ? "Show the sandbox's column" : "Fold the sandbox's column away";
    foldBtn.setAttribute("aria-label", foldBtn.title);
    if (!map) return;
    // what was in the middle stays there
    const after = area();
    ox += (before.width - after.width) / 2 / zoom;
    oy += (before.height - after.height) / 2 / zoom;
    apply();
  };
  foldBtn.addEventListener("click", () => setFold(!host.classList.contains("folded")));
  let debugData: (DebugData & Drawn) | null = null;
  const probe = hover(() => debugData);
  port.append(probe.box);
  const setDebug = (yes: boolean) => {
    probe.on = yes;
    debugBtn.setAttribute("aria-pressed", String(yes));
    if (!yes) probe.hide();
  };
  gui.box.append(foldBtn);
  gui.boxes.aside(foldBtn);
  box.append(port, gui.box, wait);
  host.append(side, box);

  let map: TestMap | null = null;
  let places: Place[] = [];
  let ridge: ReturnType<typeof ridgeHover> | null = null;
  const on = new Set(KINDS.filter((k) => k.on).map((k) => k.kind));
  let chosen: Place | null = null;
  let point: { x: number; y: number } | null = null;
  // view: screen px = (km from the square's corner - origin) * zoom
  let zoom = 1;
  /** Metres a pixel, one of `STEPS`; null: the whole map. */
  let step_: number | null = null;
  let seen = { width: 0, height: 0 };
  let ox = 0;
  let oy = 0;
  // the pictures drawn so far, and those shown (false: on their way)
  let there = new Set<string>();
  const sheets = new Map<string, boolean>();
  /** The day whose plant colours are shown. */
  let dyed = 0;
  let sky: SkyMap | null = null;
  /** The snow and the ice of the day, by cell. */
  let white: { n: number; snow: Uint8Array; ice: Uint8Array } | null = null;
  let live: Live | null = null;
  let keyed: ReturnType<typeof legend> | null = null;
  let keyLater = 0;
  /** The Legend follows the view, once it rests. */
  const relist = () => {
    window.clearTimeout(keyLater);
    if (gui.key.isOpen()) keyLater = window.setTimeout(() => keyed?.refresh(), 250);
  };
  let walk: Walker | null = null;
  let walks = false;
  /** The lines a scenario walked, km. */
  let sceneLines: [number, number][][] = [];
  // the explorer's state as the panel leaves it, and the light of its day
  let now: TestState | null = null;
  let table: TestDay | null = null;
  /** The game of this square, in the core. */
  let game: Play | null = null;
  /** The parts of the state the user has just changed, until the core has answered. */
  let asked: Partial<TestState> = {};
  let asking = 0;
  // what the explorer sees and has seen; whether the map shows no more
  let known: Knowledge | null = null;
  let only = false;
  let disposed = false;
  let timer = 0;
  let later = 0;

  /** How clearly a point shows now and how clearly it was ever seen, 0 to 3. */
  const clarity = (k: Knowledge, x: number, y: number) => {
    const { x0, y0, km } = (map as TestMap).state;
    const c = (v: number) => Math.min(KNOW_N - 1, Math.max(0, Math.floor((v / km) * KNOW_N)));
    const i = c(y - y0) * KNOW_N + c(x - x0);
    return { now: k.now[i] / LEVEL, best: k.best[i] / LEVEL };
  };
  const area = () => {
    const r = port.getBoundingClientRect();
    return { left: r.left + port.clientLeft, top: r.top + port.clientTop, width: port.clientWidth, height: port.clientHeight };
  };

  /** Colours the plants and the ground for a day. */
  const dye = async (day: number) => {
    const g = api();
    if (!g || !sky || dyed === day) return;
    const c = await g.testColours(day);
    if (disposed) return;
    dyed = day;
    sky.colours(new Int16Array(c.tint.slice().buffer), c.leaves);
    relist();
  };
  /** Puts a picture on the map, with what grows on its pixels. */
  const bring = async (name: string, x: number, y: number, km: number) => {
    const g = api();
    if (!g || !sky || sheets.has(name)) return;
    sheets.set(name, false);
    try {
      const read = async (f: string) => createImageBitmap(new Blob([await g.testPicture(f)], { type: "image/webp" }), { premultiplyAlpha: "none", colorSpaceConversion: "none" });
      const [im, season] = await Promise.all([read(name), name === "woods" || name.startsWith("ground_") ? null : read(`season_${name}`)]);
      if (disposed) return;
      sky.picture(name, im, season, x, y, km);
      relist();
      sheets.set(name, true);
    } catch (e) {
      // (asked again at the next move)
      console.warn(`picture ${name}:`, e);
      sheets.delete(name);
    }
    for (const k of sheets.keys()) {
      if (sheets.size <= KEEP + GROUND.length) break;
      if (k === name || GROUND.includes(k) || !sheets.get(k)) continue;
      sky.drop(k);
      sheets.delete(k);
    }
  };
  /** Asks for the sheets in view that are missing. */
  const showSheets = () => {
    if (!map) return;
    for (const name of GROUND) if (there.has(name) && !sheets.has(name)) void bring(name, 0, 0, map.state.km);
    if (zoom < SHEETS_FROM) return;
    const { width, height } = area();
    const last = Math.round(map.state.km / SHEET_KM) - 1;
    const at = (v: number) => Math.min(last, Math.max(0, Math.floor(v / SHEET_KM)));
    for (let j = at(oy); j <= at(oy + height / zoom); j++) {
      for (let i = at(ox); i <= at(ox + width / zoom); i++) {
        for (const name of only && zoom >= GROUND_FROM ? [`${i}_${j}`, `ground_${i}_${j}`] : [`${i}_${j}`]) {
          const shown = sheets.get(name);
          if (shown !== undefined) {
            // seen again: the last to go
            sheets.delete(name);
            sheets.set(name, shown);
          } else if (there.has(name)) void bring(name, i * SHEET_KM, j * SHEET_KM, SHEET_KM);
        }
      }
    }
  };

  let lit = 1;
  const drawMarks = () => {
    if (!map) return;
    const { x0, y0 } = map.state;
    const { width: w, height: h } = area();
    const dpr = window.devicePixelRatio;
    if (marks.width !== Math.round(w * dpr) || marks.height !== Math.round(h * dpr)) {
      marks.width = Math.round(w * dpr);
      marks.height = Math.round(h * dpr);
    }
    const g = marks.getContext("2d");
    if (!g) return;
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.clearRect(0, 0, w, h);
    const at = (x: number, y: number): [number, number] => [(x - x0 - ox) * zoom, (y - y0 - oy) * zoom];
    const trace = (line: [number, number][][], width: number, colour: string) => {
      g.beginPath();
      for (const seg of line) seg.forEach((q, i) => (i ? g.lineTo(...at(...q)) : g.moveTo(...at(...q))));
      g.lineWidth = width;
      g.strokeStyle = colour;
      g.stroke();
    };
    g.lineJoin = g.lineCap = "round";
    const r = MARK;
    const foggy = table !== null && table.veil >= 1;
    for (const k of KINDS) {
      if (!on.has(k.kind)) continue;
      const col = css(k.colour);
      for (const p of places) {
        if (p.kind !== k.kind) continue;
        // on the explorer's map a place shows once its ground was read (a summit is a big shape);
        // the whole map under fog shows only what is in view
        if (known && (only || foggy)) {
          const c = clarity(known, p.x, p.y);
          const need = k.kind === "summit" ? 0.8 : 1.5;
          if (only ? c.best < need : c.now < need) continue;
        }
        if (k.shape === "line" && p.line) {
          // a ridge is a natural shape on the map: its path shows only under the pointer
          if (k.kind !== "ridge") trace(p.line, k.kind === "canyon" || k.kind === "gorge" ? 4 : k.kind === "animal trail" ? 1.2 : 2.5, col);
          continue;
        }
        if (k.track && p.line) trace(p.line, k.kind === "lore" ? 2 : 1, k.kind === "lore" ? col : "#00a0d0");
        const [x, y] = at(p.x, p.y);
        g.beginPath();
        if (k.shape === "triangle") {
          g.moveTo(x, y - r);
          g.lineTo(x - r, y + r * 0.8);
          g.lineTo(x + r, y + r * 0.8);
          g.closePath();
        } else if (k.shape === "diamond") {
          g.moveTo(x, y - r);
          g.lineTo(x + r, y);
          g.lineTo(x, y + r);
          g.lineTo(x - r, y);
          g.closePath();
        } else if (k.shape === "square") g.rect(x - r * 0.8, y - r * 0.8, r * 1.6, r * 1.6);
        else if (k.shape === "cross") {
          g.moveTo(x - r, y - r);
          g.lineTo(x + r, y + r);
          g.moveTo(x - r, y + r);
          g.lineTo(x + r, y - r);
        } else g.arc(x, y, k.shape === "ring" ? Math.max(r, (p.m.radius_km ?? 0) * zoom) : r * 0.75, 0, 2 * Math.PI);
        if (k.shape === "ring" || k.shape === "cross") {
          g.lineWidth = 2;
          g.strokeStyle = col;
          g.stroke();
        } else {
          g.fillStyle = col;
          g.fill();
        }
      }
    }
    // the lines of a scenario replayed, dotted like the way come: the last one full, those before paler
    for (const [i, line] of sceneLines.entries()) {
      g.globalAlpha = i === sceneLines.length - 1 ? 1 : 0.75;
      for (const [width, colour] of [[5.4, "#f7f4ea"], [3.4, "#a3172a"]] as const) {
        g.setLineDash([0, 7]);
        trace([line], width, colour);
      }
      g.setLineDash([]);
      g.globalAlpha = 1;
    }
    // the way drawn and the way come, under the explorer's cross
    walk?.draw(g, at, lit);
    const who = now ?? map.state;
    const [ex, ey] = at(who.x, who.y);
    for (const [width, colour] of [[6, "#f7f4ea"], [2.5, "#c0182a"]] as const) {
      g.beginPath();
      g.moveTo(ex - 9, ey);
      g.lineTo(ex + 9, ey);
      g.moveTo(ex, ey - 9);
      g.lineTo(ex, ey + 9);
      g.lineWidth = width;
      g.strokeStyle = colour;
      g.stroke();
    }
    g.lineWidth = 2.5;
    g.strokeStyle = "#ff7a00";
    if (chosen) {
      g.beginPath();
      g.arc(...at(chosen.x, chosen.y), r * 2.2, 0, 2 * Math.PI);
      g.stroke();
    } else if (point) {
      const [x, y] = at(point.x, point.y);
      g.strokeRect(x - 6, y - 6, 12, 12);
    }
  };

  const apply = () => {
    if (!map) return;
    layer.style.transform = `scale(${zoom / FULL}) translate(${-ox * FULL}px, ${-oy * FULL}px)`;
    seen = { width: area().width, height: area().height };
    sky?.view(ox, oy, zoom, zoom >= SHEETS_FROM);
    let L = 0.05;
    for (const c of [0.05, 0.1, 0.2, 0.5, 1, 2, 5]) if (c * zoom <= 150 * Number(host.style.getPropertyValue("--fit"))) L = c;
    gui.scale(L * zoom, L >= 1 ? `${L} km` : `${Math.round(L * 1000)} m`);
    if (!grid.hidden) drawGrid(grid, map.state.world_km, map.state.x0 + ox, map.state.y0 + oy, zoom);
    drawMarks();
    showSheets();
    relist();
  };
  /** The interface was laid out for 1600 by 900: on a smaller page it all gets smaller, so that
   * everything fits (user, 24 Dec); the size chosen in Settings still counts. */
  const fitUi = () => {
    const size = settings().size / 100;
    host.style.setProperty("--fit", Math.max(0.6, Math.min(1, (window.innerWidth * size) / 1600, (window.innerHeight * size) / 900)).toFixed(3));
  };
  /** The zoom of a step, px a km: on a screen 1920 wide one pixel is `m` metres, and any other
   * screen shows as much ground (user, 14 and 26 Dec). */
  const zoomOf = (m: number) => window.innerWidth / 1.92 / m;
  /** The whole map, between the boxes when they leave it enough room (sandbox only: the game
   * keeps to its steps). */
  const fit = () => {
    if (!map) return;
    const { width, height } = area();
    const { km } = map.state;
    const f = gui.boxes.free();
    const [all, free] = [Math.min(width, height), Math.min(f.width, f.height)];
    const clear = free > 0.6 * all;
    step_ = null;
    zoom = (0.97 * (clear ? free : all)) / km;
    ox = -((clear ? 2 * f.left + f.width : width) / zoom - km) / 2;
    oy = -((clear ? 2 * f.top + f.height : height) / zoom - km) / 2;
    apply();
  };
  /** Shows these points between the boxes, from as near as the steps allow; else the whole map. */
  const frame = (points: [number, number][]) => {
    if (!map || !points.length) return;
    const { x0, y0 } = map.state;
    const span = (k: 0 | 1) => points.reduce(([a, b], p) => [Math.min(a, p[k]), Math.max(b, p[k])], [Infinity, -Infinity]);
    const [[a, b], [c, d]] = [span(0), span(1)];
    const f = gui.boxes.free();
    const near = STEPS.filter((m) => (b - a) * zoomOf(m) <= 0.9 * f.width && (d - c) * zoomOf(m) <= 0.9 * f.height && m >= DEFAULT_STEP).pop();
    if (near === undefined) return fit();
    step_ = near;
    zoom = zoomOf(near);
    ox = (a + b) / 2 - x0 - (f.left + f.width / 2) / zoom;
    oy = (c + d) / 2 - y0 - (f.top + f.height / 2) / zoom;
    apply();
  };
  /** Puts a point in the middle, close enough to see the full detail. */
  const centreOn = (x: number, y: number) => {
    if (!map) return;
    const { width, height } = area();
    step_ = Math.min(step_ ?? DEFAULT_STEP, DEFAULT_STEP);
    zoom = zoomOf(step_);
    ox = x - map.state.x0 - width / 2 / zoom;
    oy = y - map.state.y0 - height / 2 / zoom;
    apply();
  };
  const centre = () => now && centreOn(now.x, now.y);
  const setGrid = (yes: boolean) => {
    grid.hidden = !yes;
    box.classList.toggle("gridded", yes);
    gridBtn.setAttribute("aria-pressed", String(yes));
    apply();
  };
  /** One step closer or farther, about a point of the screen. */
  const zoomAt = (closer: boolean, sx: number, sy: number) => {
    if (!map) return;
    // (from the whole map: the farthest step)
    const i = step_ === null ? (closer ? 0 : -1) : STEPS.indexOf(step_) + (closer ? 1 : -1);
    if (i < 0 || i >= STEPS.length) return;
    step_ = STEPS[i];
    const nz = zoomOf(step_);
    ox += sx / zoom - sx / nz;
    oy += sy / zoom - sy / nz;
    zoom = nz;
    ridge?.clear();
    apply();
  };

  const zoomMiddle = (closer: boolean) => {
    const { width, height } = area();
    zoomAt(closer, width / 2, height / 2);
  };

  const nearList = (x: number, y: number) => {
    const list = el("div", "links");
    const near = places
      .map((q): [number, Place] => [Math.min(Math.hypot(q.x - x, q.y - y), ...(q.line ?? []).flat().map((c) => Math.hypot(c[0] - x, c[1] - y))), q])
      .filter(([d]) => d <= NEAR_KM)
      .sort((a, b) => a[0] - b[0]);
    for (const [d, q] of near.slice(0, 30)) {
      const b = el("button", "link", `${q.kind} ${q.id} · ${Math.round(d * 1000)} m`);
      b.type = "button";
      b.title = q.why;
      b.addEventListener("click", () => show(q));
      list.append(b);
    }
    if (!near.length) list.append(el("span", "count", "none"));
    return list;
  };
  const factsTable = (rows: [string, string][]) => {
    const t = el("table");
    for (const [a, b] of rows) {
      const tr = el("tr");
      tr.append(el("th", undefined, a), el("td", undefined, b));
      t.append(tr);
    }
    return t;
  };
  /** The values of a cell, the rows of data it points to and the texts of what is there. */
  const cellRows = async (x: number, y: number, kind: string | null, into: HTMLElement) => {
    into.textContent = "Reading the cell…";
    try {
      const c = await cellAt(x, y);
      const vals = el("div", "count");
      vals.append(factsTable(Object.entries(c).map(([k, v]) => [k.replace(/_/g, " "), Array.isArray(v) ? v.join(", ") : String(v)])));
      into.replaceChildren(vals);
      if (!debugData) return;
      const rows = rowsOf(c, debugData);
      const names = [...(kind ? [kind] : []), ...rows.map(([, r]) => String(r.id))];
      into.append(el("h4", undefined, "Data rows"), rowsBox(rows), el("h4", undefined, "Look texts"), textsBox(textsOf(names, debugData)));
    } catch (e) {
      into.textContent = `Could not read it: ${String(e)}`;
    }
  };

  /** The card of a place, or of the point clicked where there is none. */
  const show = (p: Place | null, at: { x: number; y: number } | null = null) => {
    chosen = p;
    point = p ? null : at;
    cardBox.hidden = !p && !at;
    const cell = el("div");
    if (p) {
      const t = el("h3");
      const sw = el("span", "swatch");
      sw.style.background = css(KINDS.find((k) => k.kind === p.kind)?.colour ?? 0);
      t.append(sw, `${p.kind} ${p.id}`);
      const rows: [string, string][] = [
        ["at", `${p.x.toFixed(2)}, ${p.y.toFixed(2)} km`],
        ["height", `${fmt(p.z)} m`],
        ["biome", p.biome],
        ...Object.entries(p.m).map(([k, v]): [string, string] => [k.replace(/_/g, " "), fmt(v)]),
        ["seed", p.seed],
      ];
      const links = el("div", "links");
      for (const id of p.links ?? []) {
        const q = places[id];
        if (!q) continue;
        const b = el("button", "link", `${q.kind} ${q.id}`);
        b.type = "button";
        b.addEventListener("click", () => {
          show(q);
          centreOn(q.x, q.y);
        });
        links.append(b);
      }
      card.replaceChildren(t, el("p", "why", p.why), factsTable(rows), rulesBox(p.kind, map?.rules), links);
    } else if (at) card.replaceChildren(el("h3", undefined, `Point ${at.x.toFixed(2)}, ${at.y.toFixed(2)} km`));
    const c = at ?? p;
    if (c) {
      const put = el("button", "small", "Put the explorer here");
      put.type = "button";
      put.addEventListener("click", () => change({ x: Math.round(c.x * 1000) / 1000, y: Math.round(c.y * 1000) / 1000 }));
      card.append(put, el("h4", undefined, "Ground there"), cell, el("h4", undefined, `Places within ${NEAR_KM * 1000} m`), nearList(c.x, c.y));
      void cellRows(c.x, c.y, p?.kind ?? null, cell);
      side.scrollTop = Math.max(0, cardBox.offsetTop - side.offsetTop);
    }
    drawMarks();
  };

  // (a notch of the wheel is a step; a trackpad's small moves add up to one)
  let turned = 0;
  let turnedAt = 0;
  port.addEventListener("wheel", (ev) => {
    ev.preventDefault();
    if (ev.timeStamp - turnedAt > 250 || Math.sign(ev.deltaY) !== Math.sign(turned)) turned = 0;
    turnedAt = ev.timeStamp;
    turned += ev.deltaMode ? ev.deltaY * 40 : ev.deltaY;
    if (Math.abs(turned) < 60) return;
    const r = area();
    zoomAt(turned < 0, ev.clientX - r.left, ev.clientY - r.top);
    turned = 0;
  });
  let drag: { x: number; y: number; moved: boolean } | null = null;
  const under = (ev: PointerEvent) => {
    const r = area();
    return { x: (map?.state.x0 ?? 0) + (ev.clientX - r.left) / zoom + ox, y: (map?.state.y0 ?? 0) + (ev.clientY - r.top) / zoom + oy };
  };
  const inside = (q: { x: number; y: number }) => {
    if (!map) return false;
    const { x0, y0, km } = map.state;
    return q.x >= x0 && q.y >= y0 && q.x < x0 + km && q.y < y0 + km;
  };
  port.addEventListener("pointerdown", (ev) => {
    port.setPointerCapture(ev.pointerId);
    drag = { x: ev.clientX, y: ev.clientY, moved: false };
  });
  /** The place marked at a point, if any. */
  const placeAt = (q: { x: number; y: number }): Place | null => {
    let best: Place | null = null;
    let bd = (MARK * 2) / zoom;
    for (const p of places) {
      if (!on.has(p.kind)) continue;
      const d = Math.min(Math.hypot(p.x - q.x, p.y - q.y), ...(p.line ?? []).flat().map((c) => Math.hypot(c[0] - q.x, c[1] - q.y)));
      if (d < bd) [bd, best] = [d, p];
    }
    return best;
  };
  /** The debug readout: the place, how clearly the explorer knows the ground, then the cell. */
  const read = (ev: PointerEvent, q: { x: number; y: number }) => {
    if (!probe.on) return;
    if (drag || !map || !inside(q)) {
      probe.hide();
      return;
    }
    const { x0, y0 } = map.state;
    const p = placeAt(q);
    const lines = [`x ${q.x.toFixed(3)}, y ${q.y.toFixed(3)} km`];
    if (p) {
      lines.unshift(`${p.kind} ${p.id}`);
      lines.push([`seed ${p.seed}`, ...Object.entries(p.m).map(([k, v]) => `${k.replace(/_/g, " ")} ${fmt(v)}`)].join(" · "));
    }
    if (white) {
      const at = (v: number) => Math.min(white!.n - 1, Math.floor((v / map!.state.km) * white!.n));
      const k = at(q.y - y0) * white.n + at(q.x - x0);
      // (kept as ten times the root of the centimetres: core/src/sky.rs)
      const [snow, ice] = [Math.round((white.snow[k] / 10) ** 2), white.ice[k]];
      const on = [snow && `snow ${snow} cm`, ice && `ice ${ice} cm`].filter(Boolean);
      if (on.length) lines.push(on.join(" · "));
    }
    const worn = walk?.crossings(q.x, q.y);
    if (worn) lines.push(worn);
    if (known) {
      const c = clarity(known, q.x, q.y);
      lines.push(`clarity now ${c.now.toFixed(1)}, best ${c.best.toFixed(1)} (of 3)`);
    }
    const r = area();
    probe.at(ev.clientX - r.left, ev.clientY - r.top, q.x, q.y, lines);
  };
  port.addEventListener("pointermove", (ev) => {
    const q = under(ev);
    where.textContent = map && inside(q) ? `${q.x.toFixed(2)} km E, ${q.y.toFixed(2)} km S · ${gridRef(q.x, q.y, map.state.world_km, true)}` : "";
    read(ev, q);
    if (!drag) {
      ridge?.move(q.x, q.y, 1 / zoom);
      return;
    }
    const [dx, dy] = [ev.clientX - drag.x, ev.clientY - drag.y];
    if (!drag.moved && Math.abs(dx) + Math.abs(dy) <= 3) return;
    ox -= dx / zoom;
    oy -= dy / zoom;
    drag = { x: ev.clientX, y: ev.clientY, moved: true };
    apply();
  });
  port.addEventListener("pointerup", (ev) => {
    const moved = drag?.moved ?? true;
    drag = null;
    const q = under(ev);
    if (moved || !inside(q)) return;
    // a click draws the way; with Shift, or with the debug layer on, it says what is there
    if (ev.shiftKey || probe.on || !walk) show(placeAt(q), q);
    else walk.add(q.x, q.y);
  });
  // the window test (shell, --shot-test-walk) moves the explorer
  port.addEventListener("put", (e) => {
    const [x, y] = (e as CustomEvent<[number, number]>).detail;
    change({ x, y });
  });
  // (and, --shot-test-debug, looks at a point)
  port.addEventListener("look", (e) => centreOn(...(e as CustomEvent<[number, number]>).detail));
  // (and, --shot-test-route, draws a way)
  port.addEventListener("route", (e) => {
    const [x, y] = (e as CustomEvent<[number, number]>).detail;
    walk?.add(x, y);
  });
  port.addEventListener("pointercancel", () => (drag = null));
  port.addEventListener("pointerleave", () => {
    ridge?.clear();
    probe.hide();
  });
  fitUi();
  setFold(false);
  const onResize = () => {
    fitUi();
    if (host.hidden || !map) return;
    // (the middle stays in the middle)
    if (step_ !== null) {
      const { width, height } = area();
      const nz = zoomOf(step_);
      ox += (seen.width / zoom - width / nz) / 2;
      oy += (seen.height / zoom - height / nz) / 2;
      zoom = nz;
    }
    apply();
  };
  window.addEventListener("resize", onResize);
  // (the shadows are chosen in Settings)
  const onSettings = () => {
    fitUi();
    light();
  };
  window.addEventListener("settings", onSettings);

  const fillLayers = () => {
    layers.replaceChildren();
    for (const k of KINDS) {
      const n = places.filter((p) => p.kind === k.kind).length;
      if (!n) continue;
      const lab = el("label", "layer");
      lab.title = k.name;
      const check = el("input");
      check.type = "checkbox";
      check.checked = on.has(k.kind);
      check.addEventListener("change", () => {
        if (check.checked) on.add(k.kind);
        else on.delete(k.kind);
        drawMarks();
      });
      const sw = el("span", "swatch");
      sw.style.background = css(k.colour);
      lab.append(check, sw, el("span", "layer-name", k.name), el("span", "count", String(n)));
      layers.append(lab);
    }
  };

  /** Lights the map for the state's hour, from the table of its day. */
  const light = () => {
    if (!sky || !now || !table || !map) return;
    const r = rowAt(table, now.hour);
    const id = now.weather;
    gui.show(now, table, map.weathers.find((w) => w.id === id)?.name ?? id);
    lit = r[0] < -4 ? NIGHT_LIT : 1;
    marks.style.filter = lit === 1 ? "" : `brightness(${lit}) saturate(0.85)`;
    const s = settings();
    sky.fog({ colour: s.fog, pattern: s.fogPattern, ink: s.fogInk });
    sky.light({
      sun: r[0],
      bearing: r[1],
      moon: table.moon_lit * Math.max(0, Math.sin((r[2] * Math.PI) / 180)),
      shadows: table.shadows,
      style: s.shadows,
      depth: s.skyShade,
      expose: s.sunlit === "on",
      saturation: s.saturation / 100,
      through: table.light_left,
      veil: table.veil,
      veilKnown: table.veil_known,
      riverIce: table.river_ice,
      walkIce: table.ice_walk,
    });
  };
  /** The state's hash under the map's name: the start's is the one approved. */
  const showHash = (hash: string) => {
    if (!map) return;
    if (at) {
      about.querySelector("[data-hash]")?.replaceChildren(hash);
      return;
    }
    const start = hash === map.expected;
    const cell = about.querySelector("[data-hash]");
    if (cell) cell.textContent = hash;
    const p = about.querySelector("p");
    if (!p) return;
    const broken = map.hash !== map.expected;
    p.className = broken ? "confirm" : "count";
    p.textContent = broken ? `This world has changed: ${map.expected} was expected.` : start ? "The same world as at every launch." : "The same world, in another state than the start.";
  };
  /** What the explorer knows, on the map. */
  const showKnown = () => {
    if (known) sky?.sight(KNOW_N, known.now, known.cover, known.detail, known.symbols, only);
  };
  /** The snow, the ice and the plant colours of the day: one day at a time, the last one asked is
   * the one shown. */
  let dressing: Promise<void> | null = null;
  const dress = (): Promise<void> => {
    dressing ??= (async () => {
      const g = api();
      let day = 0;
      while (g && sky && now && !disposed && day !== now.day) {
        day = now.day;
        const [snow] = await Promise.all([g.testSnow(day), dye(day)]);
        if (disposed) return;
        white = snow;
        sky.day(snow.n, snow.snow, snow.ice);
        light();
        drawMarks();
      }
    })()
      .catch(fail)
      .finally(() => (dressing = null));
    return dressing;
  };
  /** Shows another state: the light at once, the snow and the colours of another day once read. */
  const place = (s: TestState) => {
    const day = now?.day;
    now = s;
    live?.show(s, table);
    light();
    if (s.day !== day) void dress();
    rest();
  };
  /** Another moment or another place, by the user's hand: shown at once, then told to the core. */
  const change = (part: Partial<Pick<TestState, "x" | "y" | "day" | "hour" | "weather">>) => {
    if (!now || !game) return;
    asked = { ...asked, ...part };
    asking++;
    place({ ...now, ...part });
    drawMarks();
    void tell({ do: "set", ...part }).finally(() => {
      if (!--asking) asked = {};
    });
  };
  /** An intent that must not fail. */
  const tell = (intent: Intent) => (game?.do(intent) ?? Promise.resolve()).catch(fail);
  /** The hash follows once the hand, or the explorer, rests. */
  const rest = () => {
    window.clearTimeout(later);
    later = window.setTimeout(() => void game?.do({ do: "hash" }).then((h) => showHash(String(h))).catch(fail), 500);
  };
  /** The map follows the explorer once they come near its edge. */
  const follows = (from: TestState, to: TestState) => {
    const { width, height } = area();
    const follow = (o: number, a: number, b: number, size: number) => {
      const [p, q] = [(a - o) * zoom, (b - o) * zoom];
      const off = p > 0 && p < size && ((q < 0.12 * size && q < p) || (q > 0.88 * size && q > p));
      return off ? o + b - a : o;
    };
    const [nx, ny] = [follow(ox, from.x - to.x0, to.x - to.x0, width), follow(oy, from.y - to.y0, to.y - to.y0, height)];
    if (nx === ox && ny === oy) return drawMarks();
    [ox, oy] = [nx, ny];
    apply();
  };
  /** What changed in the game. */
  const hear = (u: Update, maps: Partial<Knowledge>) => {
    const old = now;
    if (maps.best) {
      known = maps as Knowledge;
      showKnown();
      relist();
    }
    if (u.day) table = u.day;
    if (u.state) {
      const s = { ...u.state, ...asked };
      const same = old && s.x === old.x && s.y === old.y && s.day === old.day && s.hour === old.hour && s.weather === old.weather;
      if (!same || u.day) place(s);
    } else if (u.day && now) place(now);
    walk?.hear(u);
    if (walks && old && now && u.state) follows(old, now);
    else drawMarks();
  };
  /** Asks for the pictures of the map, first those round the middle of the view: starts their
   * drawing if they are not kept. */
  const pictures = () => api()?.testPictures(ox + area().width / zoom / 2, oy + area().height / zoom / 2);
  /** Follows the drawing: the whole map first, the sheets as they come. */
  const follow = async () => {
    const p = map && !disposed ? await pictures() : undefined;
    if (!p) return;
    if (disposed) return;
    there = new Set(p.names);
    const any = sheets.has("whole") || there.has("whole");
    wait.hidden = any && !p.ended;
    wait.classList.toggle("corner", any);
    wait.textContent = p.ended ? `The map could not be drawn: ${p.ended}` : "Drawing the map for the first time (about 20 s)…";
    port.dataset.drawn = p.ended === "" ? "yes" : "";
    showSheets();
    if (p.ended === undefined) timer = window.setTimeout(() => void follow().catch(fail), 300);
  };
  const fail = (e: unknown) => {
    wait.hidden = false;
    wait.textContent = `The ${at ? "live view" : "test map"} could not be opened: ${e instanceof Error ? e.message : String(e)}`;
  };

  /** Gives the graphics card what it needs of this map and that no day changes. */
  let lay: ((to: SkyMap) => void) | null = null;
  let tries = 0;
  /** A new map on the graphics card, in place of the one it lost. */
  const raise = () => {
    const old = sky;
    sky = skyMap({
      lost() {
        wait.hidden = false;
        wait.classList.add("corner");
        wait.textContent = "The graphics card was reset: the map is being drawn again…";
      },
      back: () => void restore(),
    });
    old?.dispose();
    old?.canvas.remove();
    port.prepend(sky.canvas);
    sheets.clear();
    dyed = 0;
    lay?.(sky);
    showKnown();
  };
  const restore = async () => {
    if (disposed) return;
    try {
      raise();
    } catch (e) {
      // (not ready yet)
      if (tries++ < 20) window.setTimeout(() => void restore(), 500);
      else fail(e);
      return;
    }
    tries = 0;
    apply();
    await dressing;
    await dress();
    window.clearTimeout(timer);
    await follow().catch(fail);
  };

  let stopFrames = () => {};
  let opening = false;
  const open = async () => {
    const g = api();
    if (!g) {
      wait.textContent = "The test map needs the game window (npm start).";
      return;
    }
    wait.textContent = at ? `Cutting the 10 km around this point out of ${at.label} (about 10 s)…` : "Opening the test map…";
    const m = await g.testOpen(at && { code: at.code, x: at.x, y: at.y });
    if (disposed) return;
    map = m;
    places = m.index.places;
    debugData = { ...m.debug, legend: m.legend, cliffs: null };
    const s = m.state;
    now = { ...s };
    raise();
    live = livePanel(
      m.weathers,
      change,
      {
        start() {
          live?.play(false);
          void tell({ do: "start" });
        },
        loaded: () => live?.play(false),
      },
      {
        only(on) {
          only = on;
          showKnown();
          drawMarks();
          walk?.choose();
        },
        forget: () => void tell({ do: "forget" }),
      },
    );
    liveWell.append(live.box);
    walk = walker(m.walk, m.paths.map((p) => p.name), m.state, {
      state: () => now,
      do: (intent) => game?.do(intent) ?? Promise.resolve(),
      only: () => only,
      redraw: drawMarks,
      walking(on) {
        walks = on;
        gui.walking(on);
        if (on) live?.play(false);
      },
    });
    gui.route(walk.box);
    live.box.querySelectorAll(".live-weather")[1]?.after(walk.tools);
    void live.refresh();
    sceneBtn.hidden = !m.scenarios.length;
    sceneWell.replaceChildren(
      scenarios(m.scenarios, {
        open(c) {
          live?.play(false);
          const state = { ...m.state, x: c.x, y: c.y, day: c.day, hour: c.hour, weather: c.weather };
          void tell({ do: "open", state, skill: c.hiking, rig: c.rig, lamp: c.lamp }).then(centre);
        },
        moment(st) {
          live?.play(false);
          change({ x: st.x, y: st.y, day: st.day, hour: st.hour, weather: st.weather });
        },
        lines(all, whole) {
          sceneLines = all;
          if (whole && all.length) frame(all.flat());
          else drawMarks();
        },
      }),
    );
    ridge = ridgeHover(places, s.x0, s.y0, s.km);
    layer.style.width = layer.style.height = `${s.km * FULL}px`;
    layer.append(ridge.layer);
    const code = el("code", "code-small", s.code);
    const part = (c: string) => s.code.split("_").find((f) => f.startsWith(c))?.slice(1) ?? "";
    const facts = factsTable([
      ["generator", `${part("G")}, seed ${part("W")}`],
      ["frame", "…"],
      ["square", `${s.km} km at ${s.x0}, ${s.y0}`],
      ["hash", m.hash],
    ]);
    facts.querySelector("tr:last-child td")?.setAttribute("data-hash", "");
    about.replaceChildren(facts, el("p", "count", at ? `Part of ${at.label}.` : undefined), code);
    stopFrames = frameTimes(facts.querySelector("tr:nth-child(2) td") as HTMLElement);
    showHash(m.hash);
    fillLayers();
    centre();
    // (the first time, the pictures are drawn while the tables of the year are worked out)
    const [ground, plants, numbers] = await Promise.all([g.testGround(), g.testPlants(), g.testNumbers(), pictures()]);
    if (disposed) return;
    lay = (to) => {
      to.plants(plants);
      to.numbers(numbers);
      to.ground(ground.n, s.km, new Float32Array(ground.heights.slice().buffer), ground.veg, ground.water);
    };
    lay(sky as unknown as SkyMap);
    debugData.cliffs = ground.cliffs;
    const names = (t: string) => m.debug[t as keyof DebugData].map((r) => String((r as Record<string, unknown>).name));
    keyed = legend(ground, s.km, plants, m.legend, { grounds: names("ground_types"), covers: names("vegetation_types") }, {
      sky: () => sky,
      view: () => ({ x: ox, y: oy, width: area().width / zoom, height: area().height / zoom }),
      knows: (k) => !only || !known || known.best[k] >= 2 * LEVEL,
    });
    gui.key.list.append(keyed.box);
    live.show(now, null);
    const w = walk;
    const [p] = await Promise.all([
      play({
        rate: () => w.rate(),
        hear,
        step(s, gone, metres) {
          const old = now;
          place({ ...s, ...asked });
          w.step(gone, metres);
          if (old && now) follows(old, now);
        },
        ended: fail,
        busy: (yes) => w.busy(yes),
      }),
      dress(),
    ]);
    if (disposed) return p.dispose();
    game = p;
    await follow();
  };

  return {
    shown() {
      if (map) apply();
      else if (!opening) {
        opening = true;
        void open()
          .catch(fail)
          .finally(() => (opening = false));
      }
    },
    onKey(ev) {
      const [k, tool, act] = [ev.key, toolKey(ev), gameKey(ev)];
      if (k === "Escape" && (chosen || point)) show(null);
      else if (k === "Escape" && walk?.back()) return ev.preventDefault(), true;
      else if (tool === "X" || (k === "Escape" && host.classList.contains("folded"))) setFold(!host.classList.contains("folded"));
      else if (tool === "F") fit();
      else if (tool === "N") live?.play();
      else if (tool === "V") live?.toggleView();
      else if (tool === "D") setDebug(!probe.on);
      else if (tool === "A") setScenes(sceneBox.hidden !== false);
      else if (tool === "R") setGrid(grid.hidden !== false);
      else if (tool === "B" && at) leave();
      else if (act) gui.press(act);
      else if (k.startsWith("Arrow")) {
        const d = 120 / zoom;
        ox += k === "ArrowLeft" ? -d : k === "ArrowRight" ? d : 0;
        oy += k === "ArrowUp" ? -d : k === "ArrowDown" ? d : 0;
        apply();
      } else return false;
      ev.preventDefault();
      return true;
    },
    moveBoxes: (done) => gui.boxes.move(done),
    dispose() {
      disposed = true;
      window.clearTimeout(timer);
      window.clearTimeout(later);
      window.clearTimeout(keyLater);
      gui.boxes.dispose();
      live?.dispose();
      game?.dispose();
      stopFrames();
      probe.hide();
      sky?.dispose();
      window.removeEventListener("resize", onResize);
      window.removeEventListener("settings", onSettings);
    },
  };
}
