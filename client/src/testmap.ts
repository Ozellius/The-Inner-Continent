// The sandbox's Test map tab (GM6a, GM6d): one fixed square of a world, the same at every
// launch, with its places, the start of the explorer and the hash of the world state. The core
// draws the map (whole at 4 m a pixel, then 2 km sheets at 1 m a pixel, once for a day of the
// year); the marks, the grid and the explorer's cross are drawn here, over it. Drag to pan, the
// wheel or + and - to zoom, F for the whole map, C to centre on the explorer, R for the grid.
import { api, type Place, type TestMap } from "./api";
import { drawGrid, gridRef } from "./grid";
import { tape } from "./look";
import { el, fmt, KINDS, MARK, rulesBox } from "./places";
import { ridgeHover } from "./ridges";

/** Side of a sheet, km (core/src/testmap.rs). */
const SHEET_KM = 2;
/** Pixels a km of the whole picture and of the sheets. */
const WHOLE = 250;
const FULL = 1000;
/** The sheets are shown once a km is this wide on screen, px. */
const SHEETS_FROM = 380;
/** Sheets kept in memory. */
const KEEP = 14;
const NEAR_KM = 0.5;
const MONTHS = [["January", 31], ["February", 28], ["March", 31], ["April", 30], ["May", 31], ["June", 30], ["July", 31], ["August", 31], ["September", 30], ["October", 31], ["November", 30], ["December", 31]] as const;

/** "15 July" from the day of the year. */
function dateOf(day: number): string {
  let d = Math.round(day);
  for (const [name, n] of MONTHS) {
    if (d <= n) return `${d} ${name}`;
    d -= n;
  }
  return "31 December";
}

const clock = (h: number) => `${String(Math.floor(h)).padStart(2, "0")}:${String(Math.floor((h % 1) * 60)).padStart(2, "0")}`;
const css = (c: number) => `#${c.toString(16).padStart(6, "0")}`;

export interface TestView {
  shown(): void;
  /** true when the key was used */
  onKey(ev: KeyboardEvent): boolean;
  dispose(): void;
}

export function showTestMap(host: HTMLElement): TestView {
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
  boxed("Test map", about);
  const cardBox = boxed("Place", card);
  cardBox.hidden = true;
  boxed("Layers", layers);

  const port = el("div", "paper-port test-port");
  const layer = el("div", "paper-layer");
  const marks = el("canvas", "paper-grid");
  const grid = el("canvas", "paper-grid");
  grid.hidden = true;
  port.append(layer, marks, grid);
  const scale = el("div", "well paper-scale");
  const bar = el("div", "paper-bar");
  const barText = el("span");
  scale.append(bar, barText);
  const where = el("div", "well paper-where");
  const wait = el("div", "well paper-wait");
  const btn = (key: string, text: string, run: () => void) => {
    const b = el("button", "small");
    b.type = "button";
    b.append(el("span", "key", key), ` ${text}`);
    b.addEventListener("click", run);
    return b;
  };
  const gridBtn = btn("R", "Grid", () => setGrid(grid.hidden !== false));
  const btns = el("div", "test-btns");
  btns.append(btn("C", "Explorer", () => centre()), gridBtn, btn("F", "Whole map", () => fit()));
  const box = el("div", "test-map");
  box.append(port, scale, where, wait, btns);
  host.append(side, box);

  let map: TestMap | null = null;
  let places: Place[] = [];
  let ridge: ReturnType<typeof ridgeHover> | null = null;
  const on = new Set(KINDS.filter((k) => k.on).map((k) => k.kind));
  let chosen: Place | null = null;
  let point: { x: number; y: number } | null = null;
  // view: screen px = (km from the square's corner - origin) * zoom
  let zoom = 1;
  let ox = 0;
  let oy = 0;
  let there = new Set<string>();
  const sheets = new Map<string, HTMLImageElement | null>();
  let disposed = false;
  let timer = 0;

  const area = () => {
    const r = port.getBoundingClientRect();
    return { left: r.left + port.clientLeft, top: r.top + port.clientTop, width: port.clientWidth, height: port.clientHeight };
  };

  /** Shows the sheets in view, asks for those missing, lets the oldest go. */
  const showSheets = () => {
    const g = api();
    if (!map || !g) return;
    const near = zoom >= SHEETS_FROM;
    for (const im of sheets.values()) if (im) im.style.visibility = near ? "visible" : "hidden";
    if (!near) return;
    const { width, height } = area();
    const last = Math.round(map.state.km / SHEET_KM) - 1;
    const at = (v: number) => Math.min(last, Math.max(0, Math.floor(v / SHEET_KM)));
    for (let j = at(oy); j <= at(oy + height / zoom); j++) {
      for (let i = at(ox); i <= at(ox + width / zoom); i++) {
        const name = `${i}_${j}`;
        const im = sheets.get(name);
        if (im !== undefined) {
          // seen again: the last to go
          sheets.delete(name);
          sheets.set(name, im);
          continue;
        }
        if (!there.has(name)) continue;
        sheets.set(name, null);
        void g
          .testPicture(map.state.day, name)
          .then(async (src) => {
            const n = el("img");
            n.src = src;
            n.alt = "";
            n.draggable = false;
            await n.decode();
            if (disposed) return;
            n.style.left = `${i * SHEET_KM * FULL}px`;
            n.style.top = `${j * SHEET_KM * FULL}px`;
            n.style.width = n.style.height = `${SHEET_KM * FULL}px`;
            layer.append(n);
            if (ridge) layer.append(ridge.layer);
            sheets.set(name, n);
            for (const [k, old] of sheets) {
              if (sheets.size <= KEEP) break;
              if (!old || k === name) continue;
              old.remove();
              sheets.delete(k);
            }
          })
          .catch(() => sheets.delete(name));
      }
    }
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
    for (const k of KINDS) {
      if (!on.has(k.kind)) continue;
      const col = css(k.colour);
      for (const p of places) {
        if (p.kind !== k.kind) continue;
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
    // the explorer's cross
    const [ex, ey] = at(map.state.x, map.state.y);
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
    layer.classList.toggle("sharp", zoom >= 1.5 * FULL);
    let L = 0.05;
    for (const c of [0.05, 0.1, 0.2, 0.5, 1, 2, 5]) if (c * zoom <= 160) L = c;
    bar.style.width = `${L * zoom}px`;
    barText.textContent = L >= 1 ? `${L} km` : `${Math.round(L * 1000)} m`;
    if (!grid.hidden) drawGrid(grid, map.state.world_km, map.state.x0 + ox, map.state.y0 + oy, zoom);
    drawMarks();
    showSheets();
  };
  const fit = () => {
    if (!map) return;
    const { width, height } = area();
    const { km } = map.state;
    zoom = (0.97 * Math.min(width, height)) / km;
    ox = -(width / zoom - km) / 2;
    oy = -(height / zoom - km) / 2;
    apply();
  };
  /** Puts a point in the middle, close enough to see the full detail. */
  const centreOn = (x: number, y: number) => {
    if (!map) return;
    const { width, height } = area();
    zoom = Math.max(zoom, 600);
    ox = x - map.state.x0 - width / 2 / zoom;
    oy = y - map.state.y0 - height / 2 / zoom;
    apply();
  };
  const centre = () => map && centreOn(map.state.x, map.state.y);
  const setGrid = (yes: boolean) => {
    grid.hidden = !yes;
    box.classList.toggle("gridded", yes);
    gridBtn.setAttribute("aria-pressed", String(yes));
    apply();
  };
  const zoomAt = (f: number, sx: number, sy: number) => {
    if (!map) return;
    const { width, height } = area();
    const nz = Math.min(4 * FULL, Math.max((0.5 * Math.min(width, height)) / map.state.km, zoom * f));
    ox += sx / zoom - sx / nz;
    oy += sy / zoom - sy / nz;
    zoom = nz;
    ridge?.clear();
    apply();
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
  const table = (rows: [string, string][]) => {
    const t = el("table");
    for (const [a, b] of rows) {
      const tr = el("tr");
      tr.append(el("th", undefined, a), el("td", undefined, b));
      t.append(tr);
    }
    return t;
  };
  const cellRows = async (x: number, y: number, into: HTMLElement) => {
    into.textContent = "Reading the cell…";
    try {
      const c = await api()?.testCell(x, y);
      into.replaceChildren(table(Object.entries(c ?? {}).map(([k, v]) => [k.replace(/_/g, " "), Array.isArray(v) ? v.join(", ") : String(v)])));
    } catch (e) {
      into.textContent = `Could not read it: ${String(e)}`;
    }
  };

  /** The card of a place, or of the point clicked where there is none. */
  const show = (p: Place | null, at: { x: number; y: number } | null = null) => {
    chosen = p;
    point = p ? null : at;
    cardBox.hidden = !p && !at;
    const cell = el("div", "count");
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
        ["seed", String(p.seed)],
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
      card.replaceChildren(t, el("p", "why", p.why), table(rows), rulesBox(p.kind, map?.rules), links);
    } else if (at) card.replaceChildren(el("h3", undefined, `Point ${at.x.toFixed(2)}, ${at.y.toFixed(2)} km`));
    const c = at ?? p;
    if (c) {
      card.append(el("h4", undefined, "Ground there"), cell, el("h4", undefined, `Places within ${NEAR_KM * 1000} m`), nearList(c.x, c.y));
      void cellRows(c.x, c.y, cell);
      side.scrollTop = Math.max(0, cardBox.offsetTop - side.offsetTop);
    }
    drawMarks();
  };

  port.addEventListener("wheel", (ev) => {
    ev.preventDefault();
    const r = area();
    zoomAt(ev.deltaY < 0 ? 1.25 : 0.8, ev.clientX - r.left, ev.clientY - r.top);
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
  port.addEventListener("pointermove", (ev) => {
    const q = under(ev);
    where.textContent = map && inside(q) ? `${q.x.toFixed(2)} km east, ${q.y.toFixed(2)} km south · ${gridRef(q.x, q.y, map.state.world_km, true)}` : "";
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
    let best: Place | null = null;
    let bd = (MARK * 2) / zoom;
    for (const p of places) {
      if (!on.has(p.kind)) continue;
      const d = Math.min(Math.hypot(p.x - q.x, p.y - q.y), ...(p.line ?? []).flat().map((c) => Math.hypot(c[0] - q.x, c[1] - q.y)));
      if (d < bd) [bd, best] = [d, p];
    }
    show(best, q);
  });
  port.addEventListener("pointercancel", () => (drag = null));
  port.addEventListener("pointerleave", () => ridge?.clear());
  const onResize = () => {
    if (!host.hidden) apply();
  };
  window.addEventListener("resize", onResize);

  const fillLayers = () => {
    layers.replaceChildren();
    for (const k of KINDS) {
      const n = places.filter((p) => p.kind === k.kind).length;
      if (!n) continue;
      const lab = el("label", "layer");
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

  /** Follows the drawing: the whole map first, the sheets as they come. */
  const follow = async () => {
    const g = api();
    if (!g || !map || disposed) return;
    const total = (map.state.km / SHEET_KM) ** 2;
    const p = await g.testPictures(map.state.day);
    const first = !there.has("whole") && p.names.includes("whole");
    there = new Set(p.names);
    if (first) {
      const im = el("img", "whole-img");
      im.src = await g.testPicture(map.state.day, "whole");
      im.alt = `The test map, ${map.state.km} km across`;
      im.draggable = false;
      await im.decode();
      im.style.width = im.style.height = `${(im.naturalWidth / WHOLE) * FULL}px`;
      layer.prepend(im);
    }
    const n = p.names.filter((f) => f !== "whole").length;
    wait.classList.toggle("corner", there.has("whole"));
    wait.hidden = p.ended === "";
    if (p.ended) wait.textContent = `The map could not be drawn: ${p.ended}`;
    else wait.textContent = there.has("whole") ? `Drawing the full detail: ${n} of ${total} sheets` : "Drawing the map for the first time (about 20 s)…";
    showSheets();
    if (p.ended === undefined && !disposed) timer = window.setTimeout(() => void follow().catch(fail), 700);
  };
  const fail = (e: unknown) => {
    wait.hidden = false;
    wait.textContent = `The test map could not be opened: ${e instanceof Error ? e.message : String(e)}`;
  };

  let opening = false;
  const open = async () => {
    const g = api();
    if (!g) {
      wait.textContent = "The test map needs the game window (npm start).";
      return;
    }
    wait.textContent = "Opening the test map…";
    const m = await g.testOpen();
    if (disposed) return;
    map = m;
    places = m.index.places;
    const s = m.state;
    ridge = ridgeHover(places, s.x0, s.y0, s.km);
    layer.style.width = layer.style.height = `${s.km * FULL}px`;
    layer.append(ridge.layer);
    const same = m.hash === m.expected;
    const code = el("code", "code-small", s.code);
    about.replaceChildren(
      table([
        ["side", `${s.km} km`],
        ["corner", `${s.x0}, ${s.y0} km`],
        ["explorer", gridRef(s.x, s.y, s.world_km, true)],
        ["date", dateOf(s.day)],
        ["hour", clock(s.hour)],
        ["weather", s.weather],
        ["hash", m.hash],
      ]),
      el("p", same ? "count" : "confirm", same ? "The same world as at every launch." : `This world has changed: ${m.expected} was expected.`),
      code,
    );
    fillLayers();
    fit();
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
      const k = ev.key.toUpperCase();
      const { width, height } = area();
      if (k === "ESCAPE" && (chosen || point)) show(null);
      else if (k === "F") fit();
      else if (k === "C") centre();
      else if (k === "R") setGrid(grid.hidden !== false);
      else if (k === "+" || k === "=") zoomAt(1.25, width / 2, height / 2);
      else if (k === "-") zoomAt(0.8, width / 2, height / 2);
      else if (k.startsWith("ARROW")) {
        const d = 120 / zoom;
        ox += k === "ARROWLEFT" ? -d : k === "ARROWRIGHT" ? d : 0;
        oy += k === "ARROWUP" ? -d : k === "ARROWDOWN" ? d : 0;
        apply();
      } else return false;
      ev.preventDefault();
      return true;
    },
    dispose() {
      disposed = true;
      window.clearTimeout(timer);
      window.removeEventListener("resize", onResize);
    },
  };
}
