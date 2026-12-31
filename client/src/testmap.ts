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
import { api, type Cairn, type GroundCells, type Intent, type Knowledge, type Named, type Place, type Progress, type TestDay, type TestMap, type TestState, type Update, type WorldMaps } from "./api";
import { cellAt, type DebugData, type Drawn, frameTimes, hover, rowsBox, rowsOf, textsBox, textsOf } from "./debug";
import { gameUi } from "./gameui";
import { drawGrid, gridRef } from "./grid";
import { gameKey, toolChip, toolKey } from "./keys";
import { legend } from "./legend";
import { type Live, livePanel, rowAt } from "./live";
import { rgb, tape } from "./look";
import { endMarks, hasEnds, isPath, type LineHover, lineHover } from "./lines";
import { looks } from "./looks";
import { type NotesLayer, notesLayer, type Sheet } from "./notes";
import { type Pen, pen as penOf, type Surface } from "./pen";
import { el, fmt, KINDS, MARK, rulesBox } from "./places";
import { scenarios } from "./scenarios";
import { type Play, play } from "./play";
import { settings } from "./settings";
import { cairnAt, cairnSign, cairnSize, drawPlace, drawSign, EDGE, hasSign, keyOf, Seats, signIcon, signOf, stageOf, twins } from "./signs";
import { voices } from "./voices";
import { type ShadowStyle, type SkyMap, skyMap } from "./skymap";
import { drawTrails, type Walker, walker } from "./walk";
import { worldMap } from "./worldmap";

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
/** The dark marks of hot ground, made lighter at night within sight (user, 30 Dec). */
const HOT_DARK = ["fumarole", "mud pot", "gas hollow"];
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
/** The places on the water: they show by the rule chosen in Settings (user, 31 Dec). */
const ON_WATER = ["rapid", "portage"];
/** The sign of a cave in a sinkhole takes the place of the hole's, smaller, within so many km. */
const IN_HOLE = 0.04;
const SMALL = 0.78;
/** The signs of the sinkholes by the width of a km on screen, px: none, then half, then whole. */
const holeSize = (zoom: number) => (zoom < 200 ? 0 : Math.min(1, 0.4 + zoom / 1600));
/** The places the player acts on: those with a sign, but for the shapes of the land. */
const acts = (p: Place) => hasSign(signOf(p)) && !["summit", "col"].includes(p.kind);
const css = (c: number) => `#${c.toString(16).padStart(6, "0")}`;

interface TestView {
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

/** The square on screen, or the next one, made ready behind it: what the graphics card holds of it. */
interface Ground {
  /** Its name for the shell, its corner, km, its places. */
  key: string;
  x0: number;
  y0: number;
  places: Place[];
  sky: SkyMap | null;
  /** The pictures drawn so far, the number of the first sheet, and those shown (false: on their
   * way). */
  there: Set<string>;
  first: [number, number];
  sheets: Map<string, boolean>;
  /** The day whose snow, ice and plant colours are shown; its snow and ice, by cell. */
  day: number;
  white: { n: number; snow: Uint8Array; ice: Uint8Array } | null;
  /** Gives the graphics card what no day changes. */
  lay: ((to: SkyMap) => void) | null;
  cells: GroundCells | null;
  plants: Uint8Array | null;
  /** The places that can bear a name. */
  names: Named[];
  /** All of it is there. */
  ready?: boolean;
}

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
  layersBox.classList.add("layers-box");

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
  const gui = gameUi({ move: () => walk?.go(), observe: () => looking.observe(), actions: (b) => looking.actions(over(b)), map: () => world?.toggle(), settings: openSettings, centre: () => (world?.isOpen() ? world.centre() : centre()), zoom: (closer) => (world?.isOpen() ? world.zoom(closer) : zoomMiddle(closer)), legend: () => keyed?.refresh(), log: () => talk.toggle(), note: () => pen?.toggle() }, true);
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
  // the game stands still until the next ground is there
  const halt = el("div", "well paper-wait corner", "The ground ahead is being drawn: the walk goes on in a moment…");
  halt.hidden = true;
  /** Where the menu of a button goes: over it, px of the map. */
  const over = (b: HTMLElement): [number, number] => {
    const [r, a] = [b.getBoundingClientRect(), area()];
    return [r.left - a.left, r.top - a.top - 4];
  };
  const looking = looks({
    do: (intent) => game?.do(intent) ?? Promise.reject(new Error("The game is not ready yet")),
    feet: () => (now ? [now.x, now.y] : null),
    centre: (x, y) => centreOn(x, y),
    said: gui.said,
    ids: true,
    observing: gui.observing,
    redraw: () => drawMarks(),
    cairns: () => map?.cairns ?? [],
  });
  const talk = voices({
    cross: () => (world?.isOpen() ? world.cross() : crossAt),
    boxes: () => {
      const a = area();
      const all = [...gui.box.children].map((e) => e.getBoundingClientRect()).filter((r) => r.width && r.height && r.width * r.height < 0.6 * a.width * a.height);
      return all.map((r) => ({ x: r.left - a.left, y: r.top - a.top, w: r.width, h: r.height }));
    },
    bar: looking.bar,
    menu: looking.isOpen,
    redraw: () => drawMarks(),
    // (it is sent again when a game opens: one that has just closed need not hear it)
    often: (often) => void game?.do({ do: "voices", often }).catch(() => {}),
    shown: gui.logOpen,
    ids: true,
  });
  gui.log(talk.log);
  box.append(port, looking.box, gui.box, talk.box, wait, halt);
  host.append(side, box);

  let map: TestMap | null = null;
  let places: Place[] = [];
  let here: Ground | null = null;
  let ahead: Ground | null = null;
  /** The corner of the square that the walk needs next. */
  let wanted: [number, number] | null = null;
  let world: ReturnType<typeof worldMap> | null = null;
  /** What the player writes on the maps, and the pen; the explorer's cairns; the animal trails
   * found, by trail. */
  let notes: NotesLayer | null = null;
  let pen: Pen | null = null;
  let cairns: Cairn[] = [];
  const trails = new Map<string, [number, number][][]>();
  /** The live map as it was drawn last. */
  let drawn: Sheet | null = null;
  const surface: Surface = {
    sheet: () => (world?.isOpen() ? null : drawn),
    km: (x, y) => [(map?.state.x0 ?? 0) + x / zoom + ox, (map?.state.y0 ?? 0) + y / zoom + oy],
    live: true,
    redraw: () => drawMarks(),
  };
  /** How the Legend draws the animal trails. */
  const trailLook = () => {
    const r = map?.legend.find((l) => l.value === "trail");
    return { lines: [...trails.values()].flat(), colour: r?.colour ?? "#000000", width: r?.width ?? 1 };
  };
  let paths: LineHover | null = null;
  // (and the canyons: they show by themselves, OA3c)
  const on = new Set(KINDS.filter((k) => k.on || k.kind === "canyon" || ON_WATER.includes(k.kind)).map((k) => k.kind));
  /** A canoe or a kayak on the rig; the places used or done, by key. */
  let boat = false;
  let progress: Record<string, Progress> = {};
  /** The sinkholes of the square, km: whether water sinks there, the cave in it. */
  let holes: { x: number; y: number; sinks: boolean; cave: Place | null }[] = [];
  /** The signs on the screen, by name, for the Legend. */
  let signsShown = new Set<string>();
  let seats = new Seats();
  let twin = new Set<Place>();
  let chosen: Place | null = null;
  let point: { x: number; y: number } | null = null;
  // view: screen px = (km from the square's corner - origin) * zoom
  let zoom = 1;
  /** Metres a pixel, one of `STEPS`; null: the whole map. */
  let step_: number | null = null;
  let seen = { width: 0, height: 0 };
  let ox = 0;
  let oy = 0;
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
  /** Where the explorer's cross is on the map, px; null under the paper map. */
  let crossAt: [number, number] | null = null;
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

  /** Puts the snow, the ice and the plant colours of a day on a square. */
  const dressIn = async (q: Ground, day: number) => {
    const g = api();
    if (!g) return;
    const [snow, c] = await Promise.all([g.testSnow(day, q.key), g.testColours(day, q.key)]);
    if (disposed || !q.sky) return;
    q.white = snow;
    q.day = day;
    q.sky.day(snow.n, snow.snow, snow.ice);
    q.sky.colours(new Int16Array(c.tint.slice().buffer), c.leaves);
  };
  /** Puts a picture on the map, with what grows on its pixels. */
  const bring = async (q: Ground, name: string, x: number, y: number, km: number) => {
    const g = api();
    const { sky, sheets } = q;
    if (!g || !sky || sheets.has(name)) return;
    sheets.set(name, false);
    try {
      const read = async (f: string) => createImageBitmap(new Blob([await g.testPicture(f, q.key)], { type: "image/webp" }), { premultiplyAlpha: "none", colorSpaceConversion: "none" });
      const [im, season] = await Promise.all([read(name), name === "woods" || name.startsWith("ground_") ? null : read(`season_${name}`)]);
      // (another map on the card by now: it asks for its own)
      if (disposed || q.sky !== sky) return;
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
  const showSheets = (q = here) => {
    if (!map || !q) return;
    const { there, sheets, first } = q;
    // (the view, from this square's corner)
    const [vx, vy] = [ox + map.state.x0 - q.x0, oy + map.state.y0 - q.y0];
    for (const name of GROUND) if (there.has(name) && !sheets.has(name)) void bring(q, name, 0, 0, map.state.km);
    if (zoom < SHEETS_FROM) return;
    const { width, height } = area();
    const last = Math.round(map.state.km / SHEET_KM) - 1;
    const at = (v: number) => Math.min(last, Math.max(0, Math.floor(v / SHEET_KM)));
    for (let j = at(vy); j <= at(vy + height / zoom); j++) {
      for (let i = at(vx); i <= at(vx + width / zoom); i++) {
        const id = `${i + first[0]}_${j + first[1]}`;
        for (const name of only && zoom >= GROUND_FROM ? [id, `ground_${id}`] : [id]) {
          const shown = sheets.get(name);
          if (shown !== undefined) {
            // seen again: the last to go
            sheets.delete(name);
            sheets.set(name, shown);
          } else if (there.has(name)) void bring(q, name, i * SHEET_KM, j * SHEET_KM, SHEET_KM);
        }
      }
    }
  };

  let lit = 1;
  /** On the explorer's map a place shows once its ground was read (a summit is a big shape); the
   * whole map under fog shows only what is in view. */
  const inView = (x: number, y: number, need = 1.5): boolean => {
    if (!known || !(only || (table !== null && table.veil >= 1))) return true;
    const c = clarity(known, x, y);
    return (only ? c.best : c.now) >= need;
  };
  /** Whether a place on the water shows: with a boat on the rig, near it, or always. */
  const afloat = (p: Place): boolean => {
    if (!ON_WATER.includes(p.kind)) return true;
    const rule = settings().waterSigns;
    if (rule !== "near") return rule === "always" || boat;
    const near = Number((map?.rules?.land_index?.rapid as Record<string, unknown> | undefined)?.sign_near_m ?? 0) / 1000;
    const at = now ?? map?.state;
    return !!at && (p.line ?? []).flat().some(([x, y]) => Math.hypot(x - at.x, y - at.y) <= near);
  };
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
    // (the whole sheet is made brighter at night: the edge is dimmed by as much first)
    const shade = (c: string) => (lit === 1 ? c : `rgb(${rgb(c).map((v) => Math.round(v / lit)).join(" ")})`);
    const rim = lit === 1 ? EDGE.day : EDGE.night;
    const edge = shade(rim);
    const look = { edge: rim, shade };
    const off = (x: number, y: number) => x < -40 || y < -40 || x > w + 40 || y > h + 40;
    const found = new Map(looking.finds().map((f) => [keyOf(f), f]));
    const mineAll = new Set(found.keys());
    // the animal trails found, under all signs
    const trail = trailLook();
    drawTrails(g, trail.lines, at, Math.min(1.25, Math.max(0.6, zoom / 800)), shade(trail.colour), trail.width);
    const shown = new Set<string>();
    seats = new Seats();
    // the sinkholes, unless the cave in one is found: it has its own sign then, small
    const inHole = new Set<Place>();
    const size = holeSize(zoom);
    for (const q of holes) {
      if (q.cave && (on.has("cave") || found.has(keyOf(q.cave)))) {
        inHole.add(q.cave);
        continue;
      }
      const [x, y] = at(q.x, q.y);
      if (!size || off(x, y) || !inView(q.x, q.y)) continue;
      const name = q.sinks ? "swallow hole" : "sinkhole";
      drawSign(g, name, x, y, { ...look, size });
      shown.add(name);
    }
    for (const k of KINDS) {
      const all = on.has(k.kind);
      if (!all && !found.size) continue;
      const col = css(k.colour);
      for (const p of places) {
        if (p.kind !== k.kind) continue;
        const key = keyOf(p);
        const mine = found.delete(key);
        if ((!all && !mine) || !afloat(p) || twin.has(p)) continue;
        const done = progress[stageOf(p)];
        // what is a line has no line on the map: its path shows under the pointer (lines.ts), and
        // some have a mark at each end
        if (hasEnds(k.kind)) {
          for (const e of endMarks(p, at)) {
            if (off(e.x, e.y) || !inView(e.x / zoom + ox + x0, e.y / zoom + oy + y0)) continue;
            drawSign(g, k.kind, e.x, e.y, { ...look, turn: k.kind === "portage" ? 0 : e.turn, progress: done });
            shown.add(k.kind);
          }
          continue;
        }
        const name = signOf(p);
        if (isPath(k.kind) && !hasSign(name)) continue;
        if (!mine && !inView(p.x, p.y, k.kind === "summit" ? 0.8 : 1.5)) continue;
        if (k.shape === "line" && p.line && !hasSign(name)) {
          trace(p.line, 1.2, col);
          continue;
        }
        const [x, y] = at(p.x, p.y);
        if (hasSign(name)) {
          // (the map draws the ring of a big spring itself)
          if (off(x, y) || (k.kind === "spring" && p.m.on_map && !done)) continue;
          drawPlace(g, p, x + seats.take(p), y, { ...look, progress: done, size: inHole.has(p) ? SMALL : 1 }, zoom >= SHEETS_FROM);
          shown.add(name);
          continue;
        }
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
        // a pale edge, as the signs of the places found: a dark symbol reads on dark ground too
        const open = k.shape === "ring" || k.shape === "cross";
        g.lineWidth = open ? 4.5 : 2.6;
        g.strokeStyle = edge;
        g.stroke();
        if (open) {
          g.lineWidth = 2;
          g.strokeStyle = col;
          g.stroke();
        } else {
          g.fillStyle = col;
          g.fill();
        }
      }
    }
    // (what was found on another square and lies in view)
    for (const f of found.values()) drawPlace(g, f, ...at(f.x, f.y), { ...look, progress: progress[stageOf(f)] });
    const me = now ?? map.state;
    for (const c of cairns) {
      const [x, y] = cairnAt(at(c.x, c.y), at(me.x, me.y));
      if (off(x, y)) continue;
      drawSign(g, cairnSign(c), x, y, { ...look, size: cairnSize(c) });
      shown.add("cairn");
    }
    // the paths worn, then what the player wrote: lines, notes, names
    walk?.ground(g, at, lit);
    if (walk?.wades()) shown.add("ford");
    drawn = {
      g,
      at,
      perKm: zoom,
      width: w,
      height: h,
      shade,
      night: lit !== 1,
      knows: (x, y, far) => inView(x, y, far ? 0.8 : 1.5),
      found: (key) => mineAll.has(key) || (on.has(key.replace(/( [\d.]+){2}$/, "")) && inView(...(key.split(" ").slice(-2).map(Number) as [number, number]))),
      named: here?.names ?? [],
    };
    if (!world?.isOpen()) {
      notes?.draw(drawn, pen?.but(), pen?.areas());
      pen?.draw();
    }
    if (shown.size !== signsShown.size || [...shown].some((n) => !signsShown.has(n))) {
      signsShown = shown;
      relist();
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
    // the places found, then the way drawn and the way come, under the explorer's cross
    looking.draw(at);
    walk?.draw(g, at, lit);
    const who = now ?? map.state;
    const [ex, ey] = at(who.x, who.y);
    crossAt = [ex, ey];
    if (!world?.isOpen()) talk.place();
    // (for the window tests)
    marks.dataset.at = `${who.x} ${who.y}`;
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
    here?.sky?.view(ox, oy, zoom, zoom >= SHEETS_FROM);
    let L = 0.05;
    for (const c of [0.05, 0.1, 0.2, 0.5, 1, 2, 5]) if (c * zoom <= 150 * Number(host.style.getPropertyValue("--fit"))) L = c;
    if (!world?.isOpen()) gui.scale(L * zoom, L >= 1 ? `${L} km` : `${Math.round(L * 1000)} m`);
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
    paths?.clear();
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

  /** Sets how far the player is with a place (sandbox: nothing does it in play yet). */
  const stages = (p: Place) => {
    const list = el("div", "live-weather stages");
    list.setAttribute("role", "group");
    list.setAttribute("aria-label", "How far the player is with it");
    for (const [name, to] of [["New", null], ["Used", "used"], ["Done", "done"]] as const) {
      const b = el("button", "small", name);
      b.type = "button";
      const press = () => b.setAttribute("aria-pressed", String((progress[stageOf(p)] ?? null) === to));
      press();
      b.addEventListener("click", () => {
        for (const o of list.querySelectorAll("button")) o.setAttribute("aria-pressed", String(o === b));
        void tell({ do: "progress", place: stageOf(p), to });
      });
      list.append(b);
    }
    return list;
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
      if (p && acts(p)) card.append(stages(p));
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
  /** The pen has the pointer. */
  let writes = false;
  const spot = (ev: MouseEvent): [number, number] => [ev.clientX - area().left, ev.clientY - area().top];
  const under = (ev: MouseEvent) => {
    const r = area();
    return { x: (map?.state.x0 ?? 0) + (ev.clientX - r.left) / zoom + ox, y: (map?.state.y0 ?? 0) + (ev.clientY - r.top) / zoom + oy };
  };
  const inside = (q: { x: number; y: number }) => {
    if (!map) return false;
    const { x0, y0, km } = map.state;
    return q.x >= x0 && q.y >= y0 && q.x < x0 + km && q.y < y0 + km;
  };
  port.addEventListener("contextmenu", (ev) => {
    ev.preventDefault();
    const q = under(ev);
    if (inside(q) && game) looking.menu(q, spot(ev), pen?.rows(...spot(ev)) ?? []).catch(fail);
  });
  /** The press only closed a menu. */
  let shut = false;
  port.addEventListener("pointerdown", (ev) => {
    shut = looking.close();
    // (the right button opens the menu)
    if (ev.button === 2) return;
    port.setPointerCapture(ev.pointerId);
    // (the middle button always moves the map)
    if (ev.button === 0 && !shut && pen?.down(...spot(ev))) {
      writes = true;
      return;
    }
    drag = { x: ev.clientX, y: ev.clientY, moved: false };
  });
  /** The place marked at a point, if any. */
  const placeAt = (q: { x: number; y: number }): Place | null => {
    let best: Place | null = null;
    let bd = (MARK * 2) / zoom;
    for (const p of places) {
      if (!on.has(p.kind)) continue;
      const d = Math.min(Math.hypot(p.x + seats.of(p) / zoom - q.x, p.y - q.y), ...(p.line ?? []).flat().map((c) => Math.hypot(c[0] - q.x, c[1] - q.y)));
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
    const white = here?.white;
    if (white) {
      const at = (v: number) => Math.min(white.n - 1, Math.floor((v / map!.state.km) * white.n));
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
    if (writes) return pen?.move(...spot(ev));
    if (!drag) {
      paths?.move(q.x, q.y, 1 / zoom);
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
    if (writes) {
      writes = false;
      return pen?.up();
    }
    if (!moved && shut) return;
    if (!moved && pen?.click(...spot(ev))) return;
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
  // (and the places used or done, "kind x y")
  port.addEventListener("stage", (e) => {
    const [place, to] = (e as CustomEvent<[string, Progress]>).detail;
    void tell({ do: "progress", place, to });
  });
  port.addEventListener("route", (e) => {
    const [x, y] = (e as CustomEvent<[number, number]>).detail;
    walk?.add(x, y);
  });
  // (and, --shot-test-cross, reads the ground known, one letter a cell: its clarity / 8)
  port.addEventListener("known", () => {
    port.dataset.known = `${here?.key ?? ""} ${known ? [...known.best].map((v) => String.fromCharCode(65 + (v >> 3))).join("") : ""}`;
  });
  port.addEventListener("pointercancel", () => {
    drag = null;
    if (writes) pen?.up();
    writes = false;
  });
  port.addEventListener("pointerleave", () => {
    paths?.clear();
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
    drawMarks();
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
      const sign = signIcon(signOf({ kind: k.kind, x: 0, y: 0 }));
      if (sign) {
        sw.classList.add("sign");
        sw.append(sign);
      } else sw.style.background = css(k.colour);
      lab.append(check, sw, el("span", "layer-name", k.name), el("span", "count", String(n)));
      layers.append(lab);
    }
  };

  /** Lights the map for the state's hour, from the table of its day. */
  const light = () => {
    const sky = here?.sky;
    if (!sky || !now || !table || !map) return;
    const r = rowAt(table, now.hour);
    gui.show(now, table);
    lit = r[0] < -4 ? NIGHT_LIT : 1;
    layer.style.setProperty("--line-edge", lit === 1 ? EDGE.day : EDGE.night);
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
    p.textContent = broken ? `This world has changed: ${map.expected} was expected.` : start ? "The same world as at every launch." : "The same world, in another state.";
  };
  /** What the explorer knows, on the map. */
  const showKnown = () => {
    if (known) here?.sky?.sight(KNOW_N, known.now, known.cover, known.detail, known.symbols, only);
  };
  /** The snow, the ice and the plant colours of the day: one day at a time, the last one asked is
   * the one shown. */
  let dressing: Promise<void> | null = null;
  const dress = (): Promise<void> => {
    dressing ??= (async () => {
      while (here?.sky && now && !disposed && here.day !== now.day) {
        await dressIn(here, now.day);
        if (disposed) return;
        light();
        relist();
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
  const hear = (u: Update, maps: Partial<Knowledge & WorldMaps>) => {
    const old = now;
    if (u.land) arrive(...u.land);
    if (u.wants !== undefined) {
      wanted = u.wants;
      void prepare().catch(fail);
    }
    if (u.held !== undefined) halt.hidden = !u.held;
    if (u.atlas) world?.hear(u.atlas, maps);
    if (maps.best) {
      known = maps as Knowledge;
      showKnown();
      world?.learnt();
      relist();
    }
    if (u.gear) boat = u.gear.rig && u.gear.boat;
    if (u.progress) progress = u.progress;
    if (u.day) table = u.day;
    if (u.state) {
      const s = { ...u.state, ...asked };
      const same = old && s.x === old.x && s.y === old.y && s.day === old.day && s.hour === old.hour && s.weather === old.weather;
      if (!same || u.day) place(s);
    } else if (u.day && now) place(now);
    if (u.cairns) cairns = u.cairns;
    if (u.trails) {
      if (u.trails.all) trails.clear();
      for (const [k, l] of Object.entries(u.trails.set)) trails.set(k, l);
    }
    if (notes?.hear(u) || u.cairns || u.trails) world?.redraw();
    // (for the window tests)
    if (u.marks) port.dataset.written = JSON.stringify(notes?.marks() ?? []);
    if (u.cairns) port.dataset.cairns = JSON.stringify(cairns);
    walk?.hear(u);
    looking.hear(u);
    talk.hear(u);
    world?.moved();
    if (walks && old && now && u.state) follows(old, now);
    else drawMarks();
  };
  /** Asks for the pictures of the map, first those round the middle of the view: starts their
   * drawing if they are not kept. */
  const pictures = () => api()?.testPictures(ox + area().width / zoom / 2, oy + area().height / zoom / 2, here?.key);
  /** Follows the drawing: the whole map first, the sheets as they come. */
  const follow = async () => {
    window.clearTimeout(timer);
    const q = here;
    const p = map && !disposed ? await pictures() : undefined;
    if (!p || !q || disposed || q !== here) return;
    q.there = new Set(p.names);
    q.first = p.first;
    const any = q.sheets.has("whole") || q.there.has("whole");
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

  let tries = 0;
  const groundAt = (x0: number, y0: number, of: Place[]): Ground => ({ key: `${x0}_${y0}`, x0, y0, places: of, sky: null, there: new Set(), first: [0, 0], sheets: new Map(), day: 0, white: null, lay: null, cells: null, plants: null, names: [] });
  /** A new map of a square on the graphics card, in place of the one it lost; that of the square
   * ahead lies hidden behind the other. */
  const raise = (q: Ground) => {
    const old = q.sky;
    q.sky = skyMap({
      lost() {
        if (q !== here) return;
        wait.hidden = false;
        wait.classList.add("corner");
        wait.textContent = "The graphics card was reset: the map is being drawn again…";
      },
      back() {
        if (q === here) void restore();
        else if (q === ahead) {
          drop();
          void prepare().catch(fail);
        }
      },
    });
    old?.dispose();
    old?.canvas.remove();
    if (q !== here) q.sky.canvas.style.visibility = "hidden";
    port.prepend(q.sky.canvas);
    q.sheets.clear();
    q.day = 0;
    q.lay?.(q.sky);
    if (q === here) showKnown();
  };
  const restore = async () => {
    if (disposed || !here) return;
    try {
      raise(here);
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
    await follow().catch(fail);
  };
  /** Reads what no day changes of a square, and gives it to the graphics card. */
  const fill = async (q: Ground) => {
    const g = api();
    if (!g || !map) return;
    const { km } = map.state;
    const [ground, plants, numbers, names] = await Promise.all([g.testGround(q.key), g.testPlants(q.key), g.testNumbers(q.key), g.testNames(q.key)]);
    if (disposed) return;
    q.cells = ground;
    q.plants = plants;
    q.names = names;
    q.lay = (to) => {
      to.plants(plants);
      to.numbers(numbers);
      to.ground(ground.n, km, [q.x0, q.y0], new Float32Array(ground.heights.slice().buffer), ground.veg, ground.water);
      to.hot(q.places.flatMap((p) => p.marks ?? []).filter(([kind]) => HOT_DARK.includes(kind)).map(([, x, y]) => [x, y]));
    };
    if (q.sky) q.lay(q.sky);
  };
  /** The square on screen in the lists and under the pointer: its places, its Legend. */
  const settle = () => {
    if (!map || !here) return;
    const { km, x0, y0 } = map.state;
    places = here.places;
    paths?.layer.remove();
    const { water, n } = here.cells ?? { water: null, n: 0 };
    const dry = String(map.legend.find((r) => r.id === "seasonal")?.value ?? "").split(";").map(Number);
    paths = lineHover(places, x0, y0, km, {
      shows: (p) => on.has(p.kind) && afloat(p),
      knows: (x, y) => inView(x, y),
      // (a canyon says it itself; the bed of the others is read under their line)
      dries: (p) => {
        if (p.m.water !== undefined) return p.m.water < 2;
        let [seasonal, all] = [0, 0];
        for (const [x, y] of (p.line ?? []).flat()) {
          const w = water?.[Math.floor(((y - y0) / km) * n) * n + Math.floor(((x - x0) / km) * n)];
          if (!w) continue;
          all++;
          if (dry.includes(w)) seasonal++;
        }
        return seasonal * 2 > all;
      },
    });
    layer.append(paths.layer);
    fillLayers();
    twin = twins(places);
    const caves = places.filter((p) => p.kind === "cave");
    const taken = places.filter((p) => p.kind === "waterfall into a hole");
    const all = [
      ...(here.cells?.holes ?? []).map(([x, y, , sinks]) => ({ x: x + x0, y: y + y0, sinks: sinks !== 0 })),
      ...places.filter((p) => p.kind === "doline far from limestone").map((p) => ({ x: p.x, y: p.y, sinks: false })),
    ];
    const near = (list: Place[], q: { x: number; y: number }) => list.find((p) => Math.hypot(p.x - q.x, p.y - q.y) < IN_HOLE);
    // (a waterfall into a hole is drawn by the map, with its hole)
    holes = all.filter((q) => !near(taken, q)).map((q) => ({ ...q, cave: near(caves, q) ?? null }));
    const row = about.querySelector("[data-square]");
    if (row) row.textContent = `${km} km at ${x0}, ${y0}`;
    const { cells, plants } = here;
    if (!cells || !plants || !debugData) return;
    debugData.cliffs = cells.cliffs;
    const names = (t: string) => (map as TestMap).debug[t as keyof DebugData].map((r) => ({ id: String((r as Record<string, unknown>).id), name: String((r as Record<string, unknown>).name) }));
    keyed?.box.remove();
    keyed = legend(cells, km, plants, map.legend, { grounds: names("ground_types"), covers: names("vegetation_types") }, {
      sky: () => here?.sky ?? null,
      view: () => ({ x: ox, y: oy, width: area().width / zoom, height: area().height / zoom }),
      knows: (k) => !only || !known || known.best[k] >= 2 * LEVEL,
      signs: () => signsShown,
      trails: () => {
        const [w, h] = [area().width / zoom, area().height / zoom];
        return [...trails.values()].flat(2).some(([x, y]) => x > x0 + ox && y > y0 + oy && x < x0 + ox + w && y < y0 + oy + h);
      },
      place: (kind, x, y, wide, high) => places.some((p) => p.kind === kind && p.x - x0 > x && p.y - y0 > y && p.x - x0 < x + wide && p.y - y0 < y + high && inView(p.x, p.y)),
    });
    gui.key.list.append(keyed.box);
    relist();
  };

  // ---- the ground follows the explorer ----
  const drop = () => {
    ahead?.sky?.dispose();
    ahead?.sky?.canvas.remove();
    ahead = null;
  };
  /** Makes the square ready that the walk needs next, behind the one on screen, then goes on on
   * it: the game holds the walk if it comes to the edge before. */
  const prepare = async () => {
    const g = api();
    if (!g || !wanted || !map) return;
    const [x0, y0] = wanted;
    const wants = () => !disposed && wanted?.[0] === x0 && wanted[1] === y0;
    if (ahead?.x0 !== x0 || ahead.y0 !== y0) {
      drop();
      const { square, index } = await g.testNext(x0, y0);
      if (!wants() || ahead) return;
      const q = groundAt(x0, y0, index.places);
      q.key = square;
      ahead = q;
      raise(q);
      const drawn = async () => {
        // its pictures whole, then the sheets of the view
        while (!disposed && ahead === q && !GROUND.every((n) => q.sheets.get(n))) {
          const at = now ?? (map as TestMap).state;
          const p = await g.testPictures(at.x - x0, at.y - y0, square);
          if (p.ended) throw new Error(p.ended);
          [q.there, q.first] = [new Set(p.names), p.first];
          showSheets(q);
          await new Promise((go) => window.setTimeout(go, 150));
        }
      };
      await Promise.all([fill(q), g.testBring(square), drawn(), dressIn(q, (now ?? map.state).day)]);
      q.ready = true;
    }
    if (wants() && ahead?.ready && ahead.x0 === x0 && ahead.y0 === y0) {
      // (unless they were put elsewhere meanwhile)
      await game?.do({ do: "enter", square: ahead.key }).catch((e: unknown) => wants() && fail(e));
    }
  };
  /** The game goes on on another square: the one made ready takes the place of the one on screen;
   * any other (a saved game, the start) is drawn now. */
  const arrive = (x0: number, y0: number) => {
    if (!map || !here) return;
    const old = here;
    const ready = ahead?.x0 === x0 && ahead.y0 === y0 ? ahead : null;
    if (ready) ahead = null;
    else drop();
    here = ready ?? groundAt(x0, y0, []);
    wanted = null;
    ox += old.x0 - x0;
    oy += old.y0 - y0;
    map = { ...map, state: { ...map.state, x0, y0 } };
    port.dataset.square = here.key;
    if (chosen) show(null);
    const gone = () => {
      old.sky?.dispose();
      old.sky?.canvas.remove();
      old.sky = null;
    };
    if (ready) {
      settle();
      const sky = ready.sky;
      apply();
      // (its first picture is drawn at the next frame: it shows then)
      requestAnimationFrame(() =>
        requestAnimationFrame(() => {
          if (sky) sky.canvas.style.visibility = "";
          gone();
        }),
      );
      void dress();
      void follow().catch(fail);
      return;
    }
    const q = here;
    gone();
    port.dataset.drawn = "";
    raise(q);
    centre();
    const open = async () => {
      const g = api();
      if (!g) return;
      const { square, index } = await g.testNext(x0, y0);
      if (disposed || q !== here) return;
      [q.key, q.places] = [square, index.places];
      await fill(q);
      if (q !== here) return;
      settle();
      apply();
      await dress();
      await follow();
    };
    void open().catch(fail);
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
    here = groundAt(m.state.x0, m.state.y0, m.index.places);
    port.dataset.square = here.key;
    places = here.places;
    debugData = { ...m.debug, legend: m.legend, cliffs: null };
    const s = m.state;
    now = { ...s };
    raise(here);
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
          // (it is drawn from sheets of its own)
          showSheets();
          drawMarks();
          walk?.choose();
        },
        forget: () => void tell({ do: "forget" }),
      },
    );
    liveWell.append(live.box);
    // (the skills some line of Look, Observe or Analyse asks for: "Water 10+")
    const skills = new Set(m.debug.texts.flatMap((t) => (t.skill ? [t.skill.replace(/ <?\d+\+?$/, "")] : [])));
    skills.add("Observation").delete("Hiking");
    walk = walker(m.walk, m.paths.map((p) => p.name), [...skills].sort(), {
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
    // (beside Play the day, where there is room)
    live.box.querySelector(".live-acts > button")?.after(walk.pause);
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
    layer.style.width = layer.style.height = `${s.km * FULL}px`;
    const w = walk;
    const layerOf = notesLayer(m.names, m.notes, () => {
      drawMarks();
      world?.redraw();
    });
    const written = penOf({ do: (intent) => game?.do(intent) ?? Promise.reject(new Error("The game is not ready yet")), rules: m.notes, layer: layerOf, shown: gui.penOut });
    [notes, pen] = [layerOf, written];
    written.on(surface);
    gui.pen(written.box);
    box.insertBefore(written.over, talk.box);
    world = worldMap({
      notes: layerOf,
      pen: written,
      finds: looking.finds,
      progress: () => progress,
      cairns: () => cairns,
      trails: trailLook,
      menu: looking.offer,
      pressed: looking.close,
      placed: talk.place,
      km: s.world_km,
      square: at ? null : s,
      state: () => now,
      paths: () => w.paths(),
      ask: () => void tell({ do: "world" }),
      scale: gui.scale,
      shown(open) {
        if (world) written.on(open ? world.surface : surface);
        gui.mapOpen(open);
        if (!open) apply();
        else drawMarks();
      },
    });
    port.after(world.box);
    const code = el("code", "code-small", s.code);
    const part = (c: string) => s.code.split("_").find((f) => f.startsWith(c))?.slice(1) ?? "";
    const facts = factsTable([
      ["generator", `${part("G")}, seed ${part("W")}`],
      ["frame", "…"],
      ["square", `${s.km} km at ${s.x0}, ${s.y0}`],
      ["hash", m.hash],
    ]);
    facts.querySelector("tr:last-child td")?.setAttribute("data-hash", "");
    facts.querySelector("tr:nth-child(3) td")?.setAttribute("data-square", "");
    about.replaceChildren(facts, el("p", "count", at ? `Part of ${at.label}.` : undefined), code);
    stopFrames = frameTimes(facts.querySelector("tr:nth-child(2) td") as HTMLElement);
    showHash(m.hash);
    settle();
    centre();
    // (the first time, the pictures are drawn while the tables of the year are worked out)
    await Promise.all([fill(here), pictures()]);
    if (disposed) return;
    settle();
    live.show(now, null);
    const [p] = await Promise.all([
      play({
        rate: () => w.rate(),
        hear,
        step(s, gone, metres) {
          const old = now;
          place({ ...s, ...asked });
          w.step(gone, metres);
          world?.moved();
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
      if (k === "Escape" && looking.isOpen()) return looking.back(), ev.preventDefault(), true;
      if (k === "Escape" && pen?.back()) return ev.preventDefault(), true;
      if (world?.onKey(ev)) return ev.preventDefault(), true;
      if (k === "Escape" && (chosen || point)) show(null);
      else if (k === "Escape" && talk.back()) return ev.preventDefault(), true;
      else if (k === "Escape" && looking.back()) return ev.preventDefault(), true;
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
      talk.dispose();
      pen?.dispose();
      live?.dispose();
      game?.dispose();
      stopFrames();
      probe.hide();
      world?.dispose();
      here?.sky?.dispose();
      drop();
      window.removeEventListener("resize", onResize);
      window.removeEventListener("settings", onSettings);
    },
  };
}
