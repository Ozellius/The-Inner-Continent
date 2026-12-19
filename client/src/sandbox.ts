// The sandbox (M2, early part; GM6): the test worlds with the places of their land index.
// A world picker, the 100 m overview with one layer per kind of place, zoom (wheel) and pan
// (drag), a card for the place clicked with its measures, reason and links, the world's
// records, and the 20 m map of the square around a place, drawn on request by the review tools.
// Still to come in M2: the fixed sandbox world and its hash, the live panel, the debug layer
// and the scenarios.
import { Application, Container, Graphics, Sprite, Texture } from "pixi.js";
import { api, type Place, type World } from "./api";

interface KindStyle {
  kind: string;
  name: string;
  colour: number;
  shape: "triangle" | "diamond" | "square" | "dot" | "ring" | "cross" | "line";
  /** Drawn from the start. */
  on: boolean;
  /** Also draws the place's line, thin (a cave's underground river). */
  track?: boolean;
}

const KINDS: KindStyle[] = [
  { kind: "summit", name: "Summits", colour: 0x5a3416, shape: "triangle", on: true },
  { kind: "col", name: "Cols", colour: 0xc8642a, shape: "diamond", on: false },
  { kind: "ridge", name: "Ridges", colour: 0x7b3fa6, shape: "line", on: true },
  { kind: "crag", name: "Crags", colour: 0xc0182a, shape: "square", on: true },
  { kind: "way", name: "Climbing ways", colour: 0xe0506a, shape: "dot", on: false },
  { kind: "fall", name: "Falls", colour: 0x1f5fbf, shape: "dot", on: true },
  { kind: "rapid", name: "Rapids", colour: 0x139a9a, shape: "line", on: false },
  { kind: "portage", name: "Portages", colour: 0x0b5050, shape: "line", on: false },
  { kind: "lake", name: "Lakes", colour: 0x2f7fc8, shape: "ring", on: false },
  { kind: "island", name: "Lake islands", colour: 0x3a8a3a, shape: "dot", on: false },
  { kind: "low point", name: "Lowest point", colour: 0x111111, shape: "cross", on: true },
  { kind: "cave", name: "Caves", colour: 0x3b2a4a, shape: "dot", on: false, track: true },
  { kind: "spring", name: "Karst springs", colour: 0x00a0d0, shape: "diamond", on: false },
  { kind: "cave network", name: "Cave networks", colour: 0x3b2a4a, shape: "ring", on: false },
  { kind: "lava tube", name: "Lava tubes", colour: 0xb03a00, shape: "line", on: false },
  { kind: "shelter", name: "Rock shelters", colour: 0xa86a2a, shape: "square", on: false },
  { kind: "gorge", name: "Gorges", colour: 0x6b4a2b, shape: "line", on: false },
  { kind: "canyon", name: "Canyons", colour: 0xd0262e, shape: "line", on: false },
  { kind: "glacier", name: "Glaciers", colour: 0x4fb3d9, shape: "ring", on: false },
  { kind: "geothermal", name: "Geothermal spots", colour: 0xe08a00, shape: "diamond", on: false, track: true },
  { kind: "lore", name: "Lost teams (sites, routes)", colour: 0xd0108a, shape: "dot", on: false, track: true },
  { kind: "remains", name: "Single remains", colour: 0x303030, shape: "square", on: false },
  { kind: "landing", name: "Landing spot", colour: 0xd8a000, shape: "cross", on: false },
  { kind: "empty region", name: "Empty regions", colour: 0x606060, shape: "ring", on: false },
];

const MARK = 5; // marker radius, screen pixels

const el = <K extends keyof HTMLElementTagNameMap>(tag: K, cls?: string, text?: string) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
};

const fmt = (v: number) => (Math.abs(v) >= 100 ? v.toFixed(0) : String(Math.round(v * 100) / 100));

export async function showSandbox(root: HTMLElement, app: Application, back: () => void): Promise<() => void> {
  const page = el("div", "sandbox");
  const side = el("aside", "side");
  const mapBox = el("div", "map");
  page.append(side, mapBox);
  root.append(page);

  const head = el("div", "side-head");
  const title = el("h2", undefined, "Sandbox");
  const backBtn = el("button", "small");
  backBtn.type = "button";
  backBtn.append(el("span", "key", "Esc"), " Menu");
  backBtn.addEventListener("click", back);
  head.append(title, backBtn);
  const pick = el("select", "pick");
  pick.id = "sandbox-world";
  pick.setAttribute("aria-label", "World");
  const layers = el("div", "layers");
  const records = el("div", "records");
  const card = el("div", "card");
  card.hidden = true;
  side.append(head, pick, layers, records, card);

  mapBox.append(app.canvas);
  app.resizeTo = mapBox;
  const scale = el("div", "scale");
  const where = el("div", "where");
  const status = el("div", "status");
  const detail = el("div", "detail");
  detail.hidden = true;
  mapBox.append(scale, where, status, detail);

  const view = new Container();
  const ground = new Sprite();
  view.addChild(ground);
  // the map-edge tiles, 1 km wide, cannot be entered: veiled
  const edge = new Graphics();
  view.addChild(edge);
  const marks = new Map<string, Graphics>();
  for (const k of KINDS) {
    const g = new Graphics();
    g.visible = k.on;
    marks.set(k.kind, g);
    view.addChild(g);
  }
  const ring = new Graphics();
  view.addChild(ring);
  app.stage.addChild(view);

  let world: World | null = null;
  let chosen: Place | null = null;
  // view: screen = (km - origin) * zoom
  let zoom = 1;
  let ox = 0;
  let oy = 0;

  const apply = () => {
    view.scale.set(zoom);
    view.position.set(-ox * zoom, -oy * zoom);
    drawMarks();
    drawScale();
  };

  const drawScale = () => {
    const target = 120 / zoom; // km for about 120 px
    const step = [0.1, 0.2, 0.25, 0.5, 1, 2, 5, 10, 20, 50].reduce((a, b) => (Math.abs(b - target) < Math.abs(a - target) ? b : a));
    scale.replaceChildren(el("span", "bar"), el("span", undefined, step < 1 ? `${step * 1000} m` : `${step} km`));
    (scale.firstChild as HTMLElement).style.width = `${step * zoom}px`;
  };

  const drawMarks = () => {
    if (!world) return;
    const r = MARK / zoom;
    const lw = 2 / zoom;
    for (const k of KINDS) {
      const g = marks.get(k.kind) as Graphics;
      g.clear();
      if (!g.visible) continue;
      for (const p of world.index.places) {
        if (p.kind !== k.kind) continue;
        if (k.shape === "line" && p.line) {
          for (const seg of p.line) {
            if (seg.length < 2) continue;
            g.moveTo(seg[0][0], seg[0][1]);
            for (const q of seg.slice(1)) g.lineTo(q[0], q[1]);
          }
          g.stroke({ width: (k.kind === "ridge" ? 3 : k.kind === "canyon" || k.kind === "gorge" ? 4 : 2.5) / zoom, color: k.colour });
          continue;
        }
        if (k.track && p.line) {
          for (const seg of p.line) {
            if (seg.length < 2) continue;
            g.moveTo(seg[0][0], seg[0][1]);
            for (const q of seg.slice(1)) g.lineTo(q[0], q[1]);
          }
          g.stroke({ width: (k.kind === "lore" ? 2 : 1) / zoom, color: k.kind === "lore" ? k.colour : 0x00a0d0, alpha: 0.8 });
        }
        const { x, y } = p;
        switch (k.shape) {
          case "triangle":
            g.poly([x, y - r, x - r, y + r * 0.8, x + r, y + r * 0.8]).fill(k.colour);
            break;
          case "diamond":
            g.poly([x, y - r, x + r, y, x, y + r, x - r, y]).fill(k.colour);
            break;
          case "square":
            g.rect(x - r * 0.8, y - r * 0.8, r * 1.6, r * 1.6).fill(k.colour);
            break;
          case "ring":
            // (an empty region is drawn at its own size)
            g.circle(x, y, p.m.radius_km ?? r).stroke({ width: lw, color: k.colour });
            break;
          case "cross":
            g.moveTo(x - r, y - r).lineTo(x + r, y + r).moveTo(x - r, y + r).lineTo(x + r, y - r);
            g.stroke({ width: lw * 1.5, color: k.colour });
            break;
          default:
            g.circle(x, y, r * 0.75).fill(k.colour);
        }
      }
    }
    ring.clear();
    if (chosen) {
      ring.circle(chosen.x, chosen.y, r * 2.2).stroke({ width: lw * 1.5, color: 0xff7a00 });
    }
  };

  const fit = () => {
    if (!world) return;
    const w = mapBox.clientWidth;
    const h = mapBox.clientHeight;
    zoom = Math.min(w, h) / world.km;
    ox = -(w / zoom - world.km) / 2;
    oy = -(h / zoom - world.km) / 2;
    apply();
  };

  const centreOn = (p: Place) => {
    const w = mapBox.clientWidth;
    const h = mapBox.clientHeight;
    zoom = Math.max(zoom, Math.min(w, h) / 8);
    ox = p.x - w / 2 / zoom;
    oy = p.y - h / 2 / zoom;
    apply();
  };

  // the card of a place
  const show = (p: Place | null, centre = false) => {
    chosen = p;
    card.hidden = !p;
    if (p && world) {
      const style = KINDS.find((k) => k.kind === p.kind);
      const t = el("h3");
      const sw = el("span", "swatch");
      sw.style.background = `#${(style?.colour ?? 0).toString(16).padStart(6, "0")}`;
      t.append(sw, `${p.kind} ${p.id}`);
      const rows = el("table");
      const row = (a: string, b: string) => {
        const tr = el("tr");
        tr.append(el("th", undefined, a), el("td", undefined, b));
        rows.append(tr);
      };
      row("at", `${p.x.toFixed(2)}, ${p.y.toFixed(2)} km`);
      row("height", `${fmt(p.z)} m`);
      row("biome", p.biome);
      for (const [k, v] of Object.entries(p.m)) row(k.replace(/_/g, " "), fmt(v));
      row("seed", String(p.seed));
      const why = el("p", "why", p.why);
      if (p.hint) why.append(el("br"), el("em", undefined, `Page: ${p.hint}`));
      const links = el("div", "links");
      for (const id of p.links ?? []) {
        const q = world.index.places[id];
        if (!q) continue;
        const b = el("button", "link", `${q.kind} ${q.id}`);
        b.type = "button";
        b.addEventListener("click", () => show(q, true));
        links.append(b);
      }
      const draw = el("button", "small");
      draw.type = "button";
      draw.append(el("span", "key", "D"), " Draw the 20 m map here");
      draw.addEventListener("click", () => void drawDetail(p));
      card.replaceChildren(t, why, rows, links, draw);
      if (centre) centreOn(p);
    }
    drawMarks();
  };

  // the 20 m map around a place
  const drawDetail = async (p: Place) => {
    const g = api();
    if (!g || !world) return;
    const xs = [p.x];
    const ys = [p.y];
    for (const seg of p.line ?? []) for (const q of seg) (xs.push(q[0]), ys.push(q[1]));
    const ext = Math.max(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys));
    const km = Math.min(6, Math.max(2, Math.ceil(ext + 0.6)));
    const cx = (Math.max(...xs) + Math.min(...xs)) / 2;
    const cy = (Math.max(...ys) + Math.min(...ys)) / 2;
    status.textContent = "Drawing the 20 m map (up to a minute)…";
    try {
      const d = await g.detail(world.code, cx - km / 2, cy - km / 2, km);
      const img = el("img");
      img.src = d.image;
      img.alt = `20 m map, ${d.km} km across`;
      const box = el("div", "detail-box");
      const cap = el("div", "detail-cap");
      const close = el("button", "small");
      close.type = "button";
      close.append(el("span", "key", "Esc"), " Close");
      close.addEventListener("click", () => (detail.hidden = true));
      cap.append(el("span", undefined, `${world.label}, ${d.x0}–${d.x0 + d.km} km east, ${d.y0}–${d.y0 + d.km} km south: ${d.km} km across`), close);
      // where the place sits on the picture
      const pin = el("div", "pin");
      pin.style.left = `${((p.x - d.x0) / d.km) * 100}%`;
      pin.style.top = `${((p.y - d.y0) / d.km) * 100}%`;
      // a scale bar of about a quarter of the picture
      const step = [0.1, 0.2, 0.25, 0.5, 1, 2].reduce((a, b) => (Math.abs(b - d.km / 4) < Math.abs(a - d.km / 4) ? b : a));
      const sc = el("div", "scale pic-scale");
      const bar = el("span", "bar");
      const size = () => (bar.style.width = `${(img.clientWidth * step) / d.km}px`);
      img.addEventListener("load", size);
      window.addEventListener("resize", size);
      sc.append(bar, el("span", undefined, step < 1 ? `${step * 1000} m` : `${step} km`));
      const pic = el("div", "detail-pic");
      pic.append(img, pin, sc);
      box.append(cap, pic);
      detail.replaceChildren(box);
      detail.hidden = false;
      status.textContent = "";
    } catch (e) {
      status.textContent = `Could not draw it: ${String(e)}`;
    }
  };

  const loadWorld = async (code: string) => {
    const g = api();
    if (!g) return;
    status.textContent = "Loading the world…";
    world = await g.world(code);
    status.textContent = "";
    const img = new Image();
    img.src = world.overview;
    await img.decode();
    ground.texture = Texture.from(img);
    ground.width = world.km;
    ground.height = world.km;
    const km = world.km;
    edge
      .clear()
      .rect(0, 0, km, 1)
      .rect(0, km - 1, km, 1)
      .rect(0, 1, 1, km - 2)
      .rect(km - 1, 1, 1, km - 2)
      .fill({ color: 0x8a8578, alpha: 0.45 });
    show(null);
    // layers with their counts
    layers.replaceChildren(el("h4", undefined, "Layers"));
    for (const k of KINDS) {
      const n = world.index.places.filter((p) => p.kind === k.kind).length;
      const lab = el("label", "layer");
      const box = el("input");
      box.type = "checkbox";
      box.checked = (marks.get(k.kind) as Graphics).visible;
      box.addEventListener("change", () => {
        (marks.get(k.kind) as Graphics).visible = box.checked;
        drawMarks();
      });
      const sw = el("span", "swatch");
      sw.style.background = `#${k.colour.toString(16).padStart(6, "0")}`;
      lab.append(box, sw, el("span", "layer-name", k.name), el("span", "count", String(n)));
      layers.append(lab);
    }
    // the world's records
    records.replaceChildren(el("h4", undefined, "Records"));
    for (const rc of world.index.records) {
      const b = el("button", "record");
      b.type = "button";
      b.append(el("span", undefined, rc.what), el("span", "count", `${fmt(rc.value)} ${rc.unit}`));
      b.addEventListener("click", () => show(world?.index.places[rc.id] ?? null, true));
      records.append(b);
    }
    fit();
  };

  // zoom on the wheel around the pointer, pan by dragging, pick by clicking
  const canvas = app.canvas;
  const km = (ev: { offsetX: number; offsetY: number }) => [ev.offsetX / zoom + ox, ev.offsetY / zoom + oy];
  const onWheel = (ev: WheelEvent) => {
    ev.preventDefault();
    const [x, y] = km(ev);
    const f = Math.exp(-ev.deltaY * 0.0015);
    zoom = Math.min(Math.max(zoom * f, 2), 2000);
    ox = x - ev.offsetX / zoom;
    oy = y - ev.offsetY / zoom;
    apply();
  };
  let drag: { x: number; y: number; moved: boolean } | null = null;
  const onDown = (ev: PointerEvent) => {
    drag = { x: ev.clientX, y: ev.clientY, moved: false };
    canvas.setPointerCapture(ev.pointerId);
  };
  const onMove = (ev: PointerEvent) => {
    const [x, y] = km(ev);
    where.textContent = world ? `${x.toFixed(2)}, ${y.toFixed(2)} km` : "";
    if (!drag) return;
    const dx = ev.clientX - drag.x;
    const dy = ev.clientY - drag.y;
    if (Math.abs(dx) + Math.abs(dy) > 3) drag.moved = true;
    if (drag.moved) {
      ox -= dx / zoom;
      oy -= dy / zoom;
      drag.x = ev.clientX;
      drag.y = ev.clientY;
      apply();
    }
  };
  const onUp = (ev: PointerEvent) => {
    const wasDrag = drag?.moved;
    drag = null;
    if (wasDrag || !world) return;
    const [x, y] = km(ev);
    let best: Place | null = null;
    let bd = (MARK * 2) / zoom;
    for (const p of world.index.places) {
      if (!(marks.get(p.kind)?.visible ?? false)) continue;
      let d = Math.hypot(p.x - x, p.y - y);
      for (const seg of p.line ?? []) for (const q of seg) d = Math.min(d, Math.hypot(q[0] - x, q[1] - y));
      if (d < bd) {
        bd = d;
        best = p;
      }
    }
    show(best);
  };
  canvas.addEventListener("wheel", onWheel, { passive: false });
  canvas.addEventListener("pointerdown", onDown);
  canvas.addEventListener("pointermove", onMove);
  canvas.addEventListener("pointerup", onUp);

  const onKey = (ev: KeyboardEvent) => {
    if (ev.target instanceof HTMLSelectElement) return;
    if (ev.key === "Escape") {
      if (!detail.hidden) detail.hidden = true;
      else if (chosen) show(null);
      else back();
    } else if (ev.key.toUpperCase() === "D" && chosen) {
      void drawDetail(chosen);
    }
  };
  window.addEventListener("keydown", onKey);
  const onResize = () => apply();
  window.addEventListener("resize", onResize);

  // the worlds
  const g = api();
  const list = g ? await g.worlds() : [];
  if (!g) status.textContent = "The sandbox needs the game window (npm start).";
  else if (!list.length) status.textContent = "No test world prepared yet: run py tools/sandbox/build.py (DEV_GUIDE).";
  for (const w of list) {
    const o = el("option", undefined, `${w.label} (${w.km} km)`);
    o.value = w.code;
    pick.append(o);
  }
  pick.addEventListener("change", () => void loadWorld(pick.value));
  if (list.length) await loadWorld(list[0].code);

  return () => {
    window.removeEventListener("keydown", onKey);
    window.removeEventListener("resize", onResize);
    canvas.removeEventListener("wheel", onWheel);
    canvas.removeEventListener("pointerdown", onDown);
    canvas.removeEventListener("pointermove", onMove);
    canvas.removeEventListener("pointerup", onUp);
    app.stage.removeChild(view);
    view.destroy({ children: true });
    page.remove();
  };
}
