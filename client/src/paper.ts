// The big paper map viewer (sandbox library, P): the whole world at 20 m a pixel with the
// paper symbols, drawn by the core the first time and kept with the world. Drag to pan, the
// wheel or + and - to zoom, F to fit the whole map, G for the grid, Escape to close.
import { api, type Paper, type Place } from "./api";
import { drawGrid, gridRef } from "./grid";
import { gameKey, toolChip, toolKey } from "./keys";
import { ridgeHover } from "./ridges";

const el = <K extends keyof HTMLElementTagNameMap>(tag: K, cls?: string, text?: string) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
};

/** Metres a pixel of the paper map. */
const MPP = 20;
/** Whether the grid is shown: off at first, then as last left until the game closes. */
let gridOn = false;

/** The ink of the numbers on brown, grey and blue contours: those of the index lines
 * (core/src/mapdraw/draw.rs), darker to be read. */
export const INKS = ["#6f4524", "#464542", "#2f6c97"];

export interface PaperView {
  /** true when the key was used */
  onKey(ev: KeyboardEvent): boolean;
  close(): void;
}

/** Opens the paper map of `code` over `host`; `onClose` runs when it closes. */
export function openPaper(host: HTMLElement, code: string, label: string, km: number, places: Place[], onClose: () => void): PaperView {
  const box = el("div", "paper");
  const top = el("div", "paper-top");
  const title = el("span", "key-ink paper-title", `Paper map: ${label}`);
  const fitBtn = el("button", "small");
  fitBtn.type = "button";
  fitBtn.append(toolChip("F"), " Whole map");
  const gridBtn = el("button", "small");
  gridBtn.type = "button";
  gridBtn.append(toolChip("G"), " Grid");
  const closeBtn = el("button", "small");
  closeBtn.type = "button";
  closeBtn.append(el("span", "key", "Esc"), " Close");
  top.append(title, el("span", "sb-gap"), gridBtn, fitBtn, closeBtn);
  const port = el("div", "paper-port");
  const layer = el("div", "paper-layer");
  const grid = el("canvas", "paper-grid");
  const numbers = el("canvas", "paper-grid paper-numbers");
  port.append(layer, numbers, grid);
  const scale = el("div", "well paper-scale");
  const bar = el("div", "paper-bar");
  const barText = el("span");
  scale.append(bar, barText);
  const where = el("div", "well paper-where");
  const wait = el("div", "well paper-wait");
  box.append(top, port, scale, where, wait);
  host.append(box);

  // a ridge's path, only while the pointer is on it
  const ridge = ridgeHover(places, 0, 0, km);
  let paper: Paper | null = null;
  // view: screen = (map px - origin) * zoom
  let zoom = 1;
  let ox = 0;
  let oy = 0;
  let closed = false;
  const urls: string[] = [];
  /** Writes the altitudes on the contours (user, 25 Dec), always the same size on screen; the
   * ground's colour round the figures hides the line behind them. */
  const write = () => {
    const [w, h, dpr] = [numbers.clientWidth, numbers.clientHeight, window.devicePixelRatio];
    if (numbers.width !== Math.round(w * dpr) || numbers.height !== Math.round(h * dpr)) {
      numbers.width = Math.round(w * dpr);
      numbers.height = Math.round(h * dpr);
    }
    const c = numbers.getContext("2d");
    if (!c) return;
    c.setTransform(1, 0, 0, 1, 0, 0);
    c.clearRect(0, 0, numbers.width, numbers.height);
    if (!paper) return;
    c.font = '600 11px "IBM Plex Mono", monospace';
    c.textAlign = "center";
    c.textBaseline = "middle";
    c.lineWidth = 4;
    c.lineJoin = "round";
    for (const [x, y, turn, alt, from, ink, ground] of paper.numbers) {
      if (from > zoom * 1.01) break;
      const [sx, sy] = [(x - ox) * zoom, (y - oy) * zoom];
      if (sx < -20 || sy < -20 || sx > w + 20 || sy > h + 20) continue;
      const a = (turn * Math.PI) / 180;
      const [cos, sin] = [Math.cos(a) * dpr, Math.sin(a) * dpr];
      c.setTransform(cos, sin, -sin, cos, sx * dpr, sy * dpr);
      c.strokeStyle = ground;
      c.strokeText(String(alt), 0, 0.5);
      c.fillStyle = INKS[ink] ?? INKS[0];
      c.fillText(String(alt), 0, 0.5);
    }
  };
  const apply = () => {
    layer.style.transform = `scale(${zoom}) translate(${-ox}px, ${-oy}px)`;
    layer.classList.toggle("sharp", zoom >= 1.5);
    write();
    if (gridOn && paper) drawGrid(grid, km, (ox * MPP) / 1000, (oy * MPP) / 1000, (zoom * 1000) / MPP);
    // a round length near 120 px on screen
    const kmPx = MPP / 1000 / zoom;
    let L = 0.1;
    for (const c of [0.1, 0.2, 0.5, 1, 2, 5, 10, 20, 50, 100]) if (c / kmPx <= 160) L = c;
    bar.style.width = `${L / kmPx}px`;
    barText.textContent = L >= 1 ? `${L} km` : `${L * 1000} m`;
  };
  /** The map's part of the screen, inside its border. */
  const area = () => {
    const r = port.getBoundingClientRect();
    return { left: r.left + port.clientLeft, top: r.top + port.clientTop, width: port.clientWidth, height: port.clientHeight };
  };
  const fit = () => {
    if (!paper) return;
    const r = area();
    zoom = (0.93 * Math.min(r.width, r.height)) / paper.px;
    ox = -(r.width / zoom - paper.px) / 2;
    oy = -(r.height / zoom - paper.px) / 2;
    apply();
  };
  const setGrid = (on: boolean) => {
    gridOn = on;
    grid.hidden = !on;
    box.classList.toggle("gridded", on);
    gridBtn.setAttribute("aria-pressed", String(on));
    apply();
  };
  const zoomAt = (f: number, sx: number, sy: number) => {
    if (!paper) return;
    const r = area();
    const min = (0.5 * Math.min(r.width, r.height)) / paper.px;
    const nz = Math.min(8, Math.max(min, zoom * f));
    const [mx, my] = [sx / zoom + ox, sy / zoom + oy];
    zoom = nz;
    ridge.clear();
    ox = mx - sx / zoom;
    oy = my - sy / zoom;
    apply();
  };

  port.addEventListener("wheel", (ev) => {
    ev.preventDefault();
    // (from the window's corner: offsetX would count from the map picture under the pointer)
    const r = area();
    zoomAt(ev.deltaY < 0 ? 1.25 : 0.8, ev.clientX - r.left, ev.clientY - r.top);
  });
  let drag: { x: number; y: number } | null = null;
  port.addEventListener("pointerdown", (ev) => {
    port.setPointerCapture(ev.pointerId);
    drag = { x: ev.clientX, y: ev.clientY };
  });
  port.addEventListener("pointermove", (ev) => {
    const r = area();
    const [mx, my] = [(ev.clientX - r.left) / zoom + ox, (ev.clientY - r.top) / zoom + oy];
    if (paper && mx >= 0 && my >= 0 && mx < paper.px && my < paper.px) where.textContent = `${((mx * MPP) / 1000).toFixed(2)} km east, ${((my * MPP) / 1000).toFixed(2)} km south${gridOn ? ` · ${gridRef((mx * MPP) / 1000, (my * MPP) / 1000, km, true)}` : ""}`;
    else where.textContent = "";
    if (!drag) {
      if (paper) ridge.move((mx * MPP) / 1000, (my * MPP) / 1000, MPP / 1000 / zoom);
      return;
    }
    ox -= (ev.clientX - drag.x) / zoom;
    oy -= (ev.clientY - drag.y) / zoom;
    drag = { x: ev.clientX, y: ev.clientY };
    apply();
  });
  port.addEventListener("pointerleave", ridge.clear);
  const endDrag = () => (drag = null);
  port.addEventListener("pointerup", endDrag);
  port.addEventListener("pointercancel", endDrag);

  const close = () => {
    if (closed) return;
    closed = true;
    window.removeEventListener("resize", onResize);
    box.remove();
    urls.forEach((u) => URL.revokeObjectURL(u));
    onClose();
  };
  const onResize = () => apply();
  window.addEventListener("resize", onResize);
  fitBtn.addEventListener("click", fit);
  gridBtn.addEventListener("click", () => setGrid(!gridOn));
  setGrid(gridOn);
  closeBtn.addEventListener("click", close);

  // the map: kept, or drawn now (the core's time, about 0.009 s a km²)
  const g = api();
  const load = async () => {
    if (!g) {
      wait.textContent = "The paper map needs the game window (npm start).";
      return;
    }
    const st = await g.paperState(code);
    if (!st.baked) {
      wait.textContent = "This world has no bake yet: the paper map is drawn from it.";
      return;
    }
    let timer = 0;
    if (!st.ready) {
      const expected = 10 + 0.009 * km * km;
      const t0 = Date.now();
      const prog = el("div", "bar");
      const fill = el("div", "bar-in");
      prog.append(fill);
      const text = el("p");
      wait.replaceChildren(text, prog, el("p", "count", "It is drawn once and kept with the world. Escape closes this; the drawing goes on."));
      const tick = () => {
        const s = (Date.now() - t0) / 1000;
        text.textContent = `Drawing the paper map: ${Math.round(s)} s of about ${Math.round(expected)} s`;
        fill.style.width = `${Math.min(97, (100 * s) / expected)}%`;
      };
      tick();
      timer = window.setInterval(tick, 500);
    } else wait.textContent = "Opening the paper map…";
    try {
      const p = await g.paper(code);
      if (closed) return;
      paper = p;
      layer.style.width = layer.style.height = `${p.px}px`;
      for (const s of p.sheets) {
        const img = el("img");
        const url = URL.createObjectURL(new Blob([s.image], { type: "image/webp" }));
        urls.push(url);
        img.src = url;
        img.alt = "";
        img.draggable = false;
        img.style.left = `${s.x}px`;
        img.style.top = `${s.y}px`;
        layer.append(img);
      }
      layer.append(ridge.layer);
      wait.hidden = true;
      fit();
    } catch (e) {
      wait.textContent = `The paper map could not be drawn: ${e instanceof Error ? e.message : String(e)}`;
    } finally {
      window.clearInterval(timer);
    }
  };
  void load();

  return {
    onKey(ev) {
      const [tool, act] = [toolKey(ev), gameKey(ev)];
      if (ev.key === "Escape") close();
      else if (tool === "F") fit();
      else if (tool === "G") setGrid(!gridOn);
      else if (act === "closer") {
        const r = area();
        zoomAt(1.25, r.width / 2, r.height / 2);
      } else if (act === "farther") {
        const r = area();
        zoomAt(0.8, r.width / 2, r.height / 2);
      } else if (ev.key.startsWith("Arrow")) {
        const d = 120 / zoom;
        if (ev.key === "ArrowLeft") ox -= d;
        if (ev.key === "ArrowRight") ox += d;
        if (ev.key === "ArrowUp") oy -= d;
        if (ev.key === "ArrowDown") oy += d;
        apply();
      } else return false;
      ev.preventDefault();
      return true;
    },
    close,
  };
}
