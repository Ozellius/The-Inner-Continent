// The sandbox (M2, early part; GM6): the test worlds with the places of their land index.
// A world picker, the 100 m overview with one layer per kind of place, zoom (wheel) and pan
// (drag), a card for the place or point clicked with its measures, reason, links and the places
// near it, the world's records, the whole map back at one key (Shift+F), and the 20 m map of the 4 km
// square around a place or point, drawn on request by the review tools; a click on that map
// probes the 20 m cell there (debug).
// Three tabs: Map library (the above, plus copy code, delete a made world, disk space, how a
// made world was made), Test map (testmap.ts: the fixed square, or the 10 km around a point of
// the world shown, opened live from the library) and Map generation (generate.ts).
import { Application, Container, Graphics, Sprite, Texture } from "pixi.js";
import { api, type Place, type World, type WorldInfo } from "./api";
import { showGenerate } from "./generate";
import { gridRef } from "./grid";
import { gameKey, keyChip, toolChip, toolKey } from "./keys";
import { tape } from "./look";
import { openPaper, type PaperView } from "./paper";
import { el, fmt, KINDS, MARK, rulesBox } from "./places";
import { drawPlace, drawSign, EDGE, hasSign, Seats, signIcon, signOf, twins } from "./signs";
import { endMarks, hasEnds, isPath, type LineHover, lineHover } from "./lines";
import { openSettings } from "./settings";
import { type LiveAt, showTestMap } from "./testmap";

/** Tints of the rain season layer, in the order of `Seasons.names`. */
const SEASON_COLOURS = [0x86b36b, 0xe3a72f, 0xb5563c, 0x5b9bd5];

/** Side of the 20 m map drawn around a place or point, km (user, 20 Dec). */
const DETAIL_KM = 4;
/** How far around a point its card lists the places, km. */
const NEAR_KM = 0.5;

export async function showSandbox(root: HTMLElement, app: Application, back: () => void): Promise<() => void> {
  const shell = el("div", "sb-shell");
  const bar = el("nav", "sb-tabs");
  const libTab = el("button", "tab");
  libTab.type = "button";
  libTab.append(toolChip("L"), " Map library");
  const testTab = el("button", "tab");
  testTab.type = "button";
  testTab.append(toolChip("T"), " Test map");
  const genTab = el("button", "tab");
  genTab.type = "button";
  genTab.append(toolChip("G"), " Map generation");
  const busy = el("button", "busy");
  busy.type = "button";
  busy.hidden = true;
  const menuBtn = el("button", "small");
  menuBtn.type = "button";
  menuBtn.append(el("span", "key", "Esc"), " Menu");
  menuBtn.addEventListener("click", back);
  const setBtn = el("button", "small");
  setBtn.type = "button";
  setBtn.append(keyChip("settings"), " Settings");
  setBtn.addEventListener("click", () => settingsWindow());
  bar.append(libTab, testTab, genTab, busy, el("span", "sb-gap"), setBtn, menuBtn);
  const bodyBox = el("div", "sb-body");
  const page = el("div", "sandbox");
  const side = el("aside", "side");
  const mapBox = el("div", "map");
  page.append(side, mapBox);
  const genBox = el("div", "gen-box");
  genBox.hidden = true;
  const testBox = el("div", "test-box");
  testBox.hidden = true;
  bodyBox.append(page, testBox, genBox);
  shell.append(bar, bodyBox);
  root.append(shell);

  const pick = el("select", "pick");
  pick.id = "sandbox-world";
  pick.setAttribute("aria-label", "World");
  // the world's code, how it was made, deleting a made world, the disk space left
  const about = el("div", "about");
  const layers = el("div", "layers");
  const records = el("div", "records");
  const card = el("div", "card");
  // each part in its own box: a title on tape, a dark screen
  const boxed = (title: string, ...parts: HTMLElement[]) => {
    const b = el("section", "box");
    const well = el("div", "well");
    well.append(...parts);
    b.append(tape(title), well);
    side.append(b);
    return b;
  };
  boxed("Sandbox", pick, about);
  const cardBox = boxed("Place", card);
  cardBox.hidden = true;
  boxed("Layers", layers);
  boxed("Records", records);

  mapBox.append(app.canvas);
  app.resizeTo = mapBox;
  const scale = el("div", "well scale");
  const where = el("div", "well where");
  const whole = el("button", "small whole");
  whole.type = "button";
  whole.append(toolChip("F"), " Whole map");
  // the big paper map of the whole world (Shift+P)
  const paperBtn = el("button", "small paper-btn");
  paperBtn.type = "button";
  paperBtn.append(toolChip("P"), " Paper map");
  let paperView: PaperView | null = null;
  const showPaper = () => {
    if (!world || paperView) return;
    paperView = openPaper(bodyBox, world.code, world.label, world.km, world.index.places, () => (paperView = null));
  };
  paperBtn.addEventListener("click", showPaper);
  // the 10 km around the point chosen (else the middle of the view), live in the Test map tab (Shift+V)
  const liveBtn = el("button", "small live-btn");
  liveBtn.type = "button";
  liveBtn.title = "Sun, snow, sight and walking on the 10 km around the point chosen, or the middle of the view";
  liveBtn.append(toolChip("V"), " Live view");
  const showLive = () => {
    if (!world) return;
    const at = point ?? chosen ?? { x: ox + mapBox.clientWidth / 2 / zoom, y: oy + mapBox.clientHeight / 2 / zoom };
    const c = (v: number) => Math.min(Math.max(v, 0), world?.km ?? 0);
    openTest({ code: world.code, label: world.label, x: c(at.x), y: c(at.y) });
  };
  liveBtn.addEventListener("click", showLive);
  const status = el("div", "well status");
  const detail = el("div", "detail");
  detail.hidden = true;
  mapBox.append(scale, where, status, whole, paperBtn, liveBtn, detail);

  const view = new Container();
  const ground = new Sprite();
  view.addChild(ground);
  // the rain seasons, tinted over the map (off at first)
  const seasons = new Sprite();
  seasons.alpha = 0.5;
  seasons.visible = false;
  view.addChild(seasons);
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
  // the signs of the places, the same as on the live map (user, 31 Dec), and the path under the
  // pointer
  const signs = el("canvas", "sign-sheet");
  app.canvas.after(signs);
  let paths: LineHover | null = null;
  const shown = (kind: string) => marks.get(kind)?.visible ?? false;
  /** Draws the signs of the places of a part of the world: `at` gives their px, `size` their size. */
  let seated = new Seats();
  const drawSigns = (sheet: HTMLCanvasElement, w: number, h: number, at: (x: number, y: number) => [number, number], size: number, drawn: boolean) => {
    const dpr = window.devicePixelRatio;
    [sheet.width, sheet.height] = [Math.round(w * dpr), Math.round(h * dpr)];
    const g = sheet.getContext("2d");
    if (!g || !world) return;
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    const off = (x: number, y: number) => x < -40 || y < -40 || x > w + 40 || y > h + 40;
    const seats = new Seats(15 * size);
    if (!drawn) seated = seats;
    const twin = twins(world.index.places);
    for (const k of KINDS) {
      if (!shown(k.kind)) continue;
      for (const p of world.index.places) {
        if (p.kind !== k.kind) continue;
        const name = signOf(p);
        if (!hasSign(name) || twin.has(p) || (drawn && p.kind === "spring" && p.m.on_map)) continue;
        if (hasEnds(p.kind)) {
          for (const e of endMarks(p, at)) if (!off(e.x, e.y)) drawSign(g, p.kind, e.x, e.y, { edge: EDGE.day, size, turn: p.kind === "portage" ? 0 : e.turn });
          continue;
        }
        const [x, y] = at(p.x, p.y);
        if (!off(x, y)) drawPlace(g, p, x + seats.take(p), y, { edge: EDGE.day, size }, size === 1);
      }
    }
  };

  let world: World | null = null;
  let chosen: Place | null = null;
  // a point picked on the map where no place is
  let point: { x: number; y: number } | null = null;
  // view: screen = (km - origin) * zoom
  let zoom = 1;
  let ox = 0;
  let oy = 0;

  const apply = () => {
    view.scale.set(zoom);
    view.position.set(-ox * zoom, -oy * zoom);
    drawMarks();
    drawScale();
    paths?.layer.setAttribute("viewBox", `${ox} ${oy} ${mapBox.clientWidth / zoom} ${mapBox.clientHeight / zoom}`);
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
    drawSigns(signs, mapBox.clientWidth, mapBox.clientHeight, (x, y) => [(x - ox) * zoom, (y - oy) * zoom], zoom < 40 ? 0.6 : 1, false);
    for (const k of KINDS) {
      const g = marks.get(k.kind) as Graphics;
      g.clear();
      if (!g.visible) continue;
      for (const p of world.index.places) {
        if (p.kind !== k.kind) continue;
        // (their paths show under the pointer; a gorge has no other mark, so its line stays here)
        if (hasSign(signOf(p))) continue;
        if (isPath(k.kind) && k.shape === "line" && k.kind !== "gorge") continue;
        if (k.shape === "line" && p.line) {
          for (const seg of p.line) {
            if (seg.length < 2) continue;
            g.moveTo(seg[0][0], seg[0][1]);
            for (const q of seg.slice(1)) g.lineTo(q[0], q[1]);
          }
          g.stroke({ width: (k.kind === "animal trail" ? 1.2 : 2) / zoom, color: k.colour });
          continue;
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
    if (point) {
      const { x, y } = point;
      ring.moveTo(x - r * 2, y).lineTo(x + r * 2, y).moveTo(x, y - r * 2).lineTo(x, y + r * 2);
      ring.stroke({ width: lw * 1.5, color: 0xff7a00 });
      const h = DETAIL_KM / 2;
      ring.rect(x - h, y - h, DETAIL_KM, DETAIL_KM).stroke({ width: lw, color: 0xff7a00, alpha: 0.7 });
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

  // the places within `r` km of a point, nearest first, as buttons that open their cards
  const nearList = (x: number, y: number, r: number) => {
    const box = el("div", "links");
    if (!world) return box;
    const near: [number, Place][] = [];
    for (const q of world.index.places) {
      let d = Math.hypot(q.x - x, q.y - y);
      for (const seg of q.line ?? []) for (const c of seg) d = Math.min(d, Math.hypot(c[0] - x, c[1] - y));
      if (d <= r) near.push([d, q]);
    }
    near.sort((a, b) => a[0] - b[0]);
    for (const [d, q] of near.slice(0, 30)) {
      const b = el("button", "link", `${q.kind} ${q.id} · ${Math.round(d * 1000)} m`);
      b.type = "button";
      b.title = q.why;
      b.addEventListener("click", () => {
        detail.hidden = true;
        show(q, true);
      });
      box.append(b);
    }
    if (!near.length) box.append(el("span", "count", "none"));
    return box;
  };

  const drawButton = (x: number, y: number) => {
    const draw = el("button", "small");
    draw.type = "button";
    draw.append(toolChip("D"), ` Draw the 20 m map here (${DETAIL_KM} km)`);
    draw.addEventListener("click", () => void drawDetail(x, y));
    return draw;
  };

  // the card of a point where no place is
  const showPoint = (x: number, y: number) => {
    chosen = null;
    point = { x, y };
    cardBox.hidden = false;
    const t = el("h3", undefined, `Point ${x.toFixed(2)}, ${y.toFixed(2)} km`);
    card.replaceChildren(t, el("h4", undefined, `Places within ${NEAR_KM * 1000} m`), nearList(x, y, NEAR_KM), drawButton(x, y));
    drawMarks();
  };

  // the card of a place
  const show = (p: Place | null, centre = false, clicked: { x: number; y: number } | null = null) => {
    chosen = p;
    // the point clicked on the map (the 20 m map is drawn around it), or none when the card
    // is opened from a list
    point = clicked;
    cardBox.hidden = !p;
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
      row("seed", p.seed);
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
      const at = point ?? { x: p.x, y: p.y };
      card.replaceChildren(t, why, rows, rulesBox(p.kind, world.rules), links, el("h4", undefined, `Places within ${NEAR_KM * 1000} m`), nearList(p.x, p.y, NEAR_KM), drawButton(at.x, at.y));
      cardBox.scrollIntoView({ block: "nearest" });
      if (centre) centreOn(p);
    }
    drawMarks();
  };

  // the 20 m map of the 4 km square around a point; a click on it probes the cell there
  const drawDetail = async (px: number, py: number) => {
    const g = api();
    if (!g || !world) return;
    const km = DETAIL_KM;
    status.textContent = "Drawing the 20 m map (up to a minute)…";
    try {
      const d = await g.detail(world.code, px - km / 2, py - km / 2, km);
      const img = el("img");
      img.src = d.image;
      img.alt = `20 m map, ${d.km} km across`;
      const box = el("div", "box detail-box");
      const cap = el("div", "detail-cap");
      const close = el("button", "small");
      close.type = "button";
      close.append(el("span", "key", "Esc"), " Close");
      close.addEventListener("click", () => (detail.hidden = true));
      const back = el("button", "small");
      back.type = "button";
      back.append(toolChip("F"), " Whole map");
      back.addEventListener("click", () => {
        detail.hidden = true;
        fit();
      });
      const btns = el("span", "detail-btns");
      btns.append(back, close);
      cap.append(el("span", undefined, `${world.label}, ${d.x0}–${d.x0 + d.km} km east, ${d.y0}–${d.y0 + d.km} km south: ${d.km} km across. Click the map to probe a cell.`), btns);
      // where the point sits on the picture
      const pin = el("div", "pin");
      pin.style.left = `${((px - d.x0) / d.km) * 100}%`;
      pin.style.top = `${((py - d.y0) / d.km) * 100}%`;
      const probePin = el("div", "pin probe-pin");
      probePin.hidden = true;
      // a scale bar of about a quarter of the picture
      const step = [0.1, 0.2, 0.25, 0.5, 1, 2].reduce((a, b) => (Math.abs(b - d.km / 4) < Math.abs(a - d.km / 4) ? b : a));
      const sc = el("div", "well scale pic-scale");
      const bar = el("span", "bar");
      const size = () => (bar.style.width = `${(img.clientWidth * step) / d.km}px`);
      img.addEventListener("load", size);
      window.addEventListener("resize", size);
      sc.append(bar, el("span", undefined, step < 1 ? `${step * 1000} m` : `${step} km`));
      const pic = el("div", "detail-pic");
      // the grid square of the point in the corner, as on the game map (PN0, user 20 Dec)
      // the signs of the layers shown, and a place's path only while the pointer is on it
      const sheet = el("canvas", "sign-sheet");
      const put = () => {
        const k = img.clientWidth / d.km;
        drawSigns(sheet, img.clientWidth, img.clientHeight, (x, y) => [(x - d.x0) * k, (y - d.y0) * k], 1, true);
      };
      img.addEventListener("load", put);
      window.addEventListener("resize", put);
      const ridge = lineHover(world.index.places, d.x0, d.y0, d.km, { shows: (p) => shown(p.kind), knows: () => true, dries: (p) => p.m.water !== undefined && p.m.water < 2 });
      img.addEventListener("pointermove", (ev) => {
        const r = img.getBoundingClientRect();
        ridge.move(d.x0 + ((ev.clientX - r.left) / r.width) * d.km, d.y0 + ((ev.clientY - r.top) / r.height) * d.km, d.km / r.width);
      });
      img.addEventListener("pointerleave", ridge.clear);
      pic.append(img, sheet, ridge.layer, pin, probePin, sc, el("div", "grid-ref", gridRef(px, py, world.km)));
      const probe = el("div", "well probe");
      probe.append(el("p", "count", "Click the map: what the 20 m map holds there, and the places near it."));
      img.addEventListener("click", async (ev) => {
        const r = img.getBoundingClientRect();
        const x = d.x0 + ((ev.clientX - r.left) / r.width) * d.km;
        const y = d.y0 + ((ev.clientY - r.top) / r.height) * d.km;
        probePin.hidden = false;
        probePin.style.left = `${((x - d.x0) / d.km) * 100}%`;
        probePin.style.top = `${((y - d.y0) / d.km) * 100}%`;
        probe.replaceChildren(el("h4", undefined, `${x.toFixed(3)}, ${y.toFixed(3)} km`), el("h4", undefined, "Places within 300 m"), nearList(x, y, 0.3), el("p", "count", "Reading the cell…"));
        try {
          const text = await g.probe(world?.code ?? "", x, y);
          probe.lastChild?.remove();
          probe.append(el("pre", undefined, text));
        } catch (e) {
          probe.lastChild?.replaceWith(el("p", "count", `Could not probe: ${String(e)}`));
        }
      });
      const body = el("div", "detail-body");
      body.append(pic, probe);
      box.append(cap, body);
      detail.replaceChildren(box);
      detail.hidden = false;
      status.textContent = "";
    } catch (e) {
      status.textContent = `Could not draw it: ${String(e)}`;
    }
  };

  // the season layer: one tinted pixel a cell of the sheet
  const drawSeasons = (w: World) => {
    const s = w.seasons;
    seasons.texture = Texture.EMPTY;
    if (!s) return;
    const c = el("canvas");
    c.width = c.height = s.n;
    const g = c.getContext("2d");
    if (!g) return;
    const im = g.createImageData(s.n, s.n);
    s.kind.forEach((v, k) => {
      if (v >= 0) {
        const col = SEASON_COLOURS[v] ?? 0;
        im.data.set([col >> 16, (col >> 8) & 255, col & 255, 255], k * 4);
      }
    });
    g.putImageData(im, 0, 0);
    seasons.texture = Texture.from(c);
    seasons.texture.source.scaleMode = "nearest";
    seasons.width = w.km;
    seasons.height = w.km;
  };

  // the rain season of a point and why it has it ("" on the sea and before G8)
  const seasonAt = (x: number, y: number) => {
    const s = world?.seasons;
    if (!s) return "";
    const [i, j] = [Math.floor(x / s.cell_km), Math.floor(y / s.cell_km)];
    if (i < 0 || j < 0 || i >= s.n || j >= s.n) return "";
    return s.reasons[s.why[j * s.n + i]] ?? "";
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
    drawSeasons(world);
    edge
      .clear()
      .rect(0, 0, km, 1)
      .rect(0, km - 1, km, 1)
      .rect(0, 1, 1, km - 2)
      .rect(km - 1, 1, 1, km - 2)
      .fill({ color: 0x8a8578, alpha: 0.45 });
    point = null;
    paths?.layer.remove();
    paths = lineHover(world.index.places, 0, 0, km, { shows: (p) => shown(p.kind), knows: () => true, dries: (p) => p.m.water !== undefined && p.m.water < 2 });
    paths.layer.setAttribute("preserveAspectRatio", "none");
    signs.after(paths.layer);
    show(null);
    void fillAbout();
    // layers with their counts
    layers.replaceChildren();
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
      const sign = signIcon(signOf({ kind: k.kind, x: 0, y: 0 }));
      if (sign) {
        sw.classList.add("sign");
        sw.append(sign);
      } else sw.style.background = `#${k.colour.toString(16).padStart(6, "0")}`;
      lab.append(box, sw, el("span", "layer-name", k.name), el("span", "count", String(n)));
      layers.append(lab);
    }
    const sn = world.seasons;
    if (sn) {
      const lab = el("label", "layer");
      const box = el("input");
      box.type = "checkbox";
      box.checked = seasons.visible;
      const key = el("div", "season-key");
      key.hidden = !seasons.visible;
      const land = sn.kind.filter((v) => v >= 0).length || 1;
      sn.names.forEach((name, i) => {
        const share = Math.round((100 * sn.kind.filter((v) => v === i).length) / land);
        const row = el("div", "season-row");
        const sw = el("span", "swatch");
        sw.style.background = `#${(SEASON_COLOURS[i] ?? 0).toString(16).padStart(6, "0")}`;
        row.append(sw, el("span", undefined, name), el("span", "count", `${share} %`));
        key.append(row);
      });
      box.addEventListener("change", () => {
        seasons.visible = box.checked;
        key.hidden = !box.checked;
      });
      lab.append(box, el("span", "layer-name", "Rain seasons"));
      layers.append(lab, key);
    }
    // the world's records
    records.replaceChildren();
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
    where.replaceChildren(world ? `${x.toFixed(2)}, ${y.toFixed(2)} km` : "");
    const why = seasonAt(x, y);
    if (why) where.append(el("div", "season-why", why));
    if (!drag) {
      paths?.move(x, y, 1 / zoom);
      return;
    }
    paths?.clear();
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
      let d = Math.hypot(p.x + seated.of(p) / zoom - x, p.y - y);
      for (const seg of p.line ?? []) for (const q of seg) d = Math.min(d, Math.hypot(q[0] - x, q[1] - y));
      if (d < bd) {
        bd = d;
        best = p;
      }
    }
    if (best) show(best, false, { x, y });
    else showPoint(x, y);
  };
  // a double click draws the 20 m map of the 4 km square around the point at once
  const onDouble = (ev: MouseEvent) => {
    if (!world) return;
    const [x, y] = km(ev);
    void drawDetail(x, y);
  };
  canvas.addEventListener("wheel", onWheel, { passive: false });
  canvas.addEventListener("pointerdown", onDown);
  canvas.addEventListener("pointermove", onMove);
  canvas.addEventListener("pointerup", onUp);
  canvas.addEventListener("dblclick", onDouble);

  const onKey = (ev: KeyboardEvent) => {
    if (ev.ctrlKey || ev.altKey || ev.metaKey) return;
    // the paper map, when open, takes the keys first
    if (paperView) {
      paperView.onKey(ev);
      return;
    }
    const tool = toolKey(ev);
    if (tab === "test") {
      const f = ev.target;
      if (f instanceof HTMLInputElement && (f.type === "text" || (f.type === "range" && ev.key.startsWith("Arrow")))) return;
      if (tool === "L") setTab("lib");
      else if (tool === "G") setTab("gen");
      else if (!test.onKey(ev) && ev.key === "Escape") setTab("lib");
      return;
    }
    if (tab === "gen") {
      const typing = ev.target instanceof HTMLInputElement || ev.target instanceof HTMLTextAreaElement || ev.target instanceof HTMLSelectElement;
      if (!typing && tool === "L") {
        setTab("lib");
        return;
      }
      if (!typing && tool === "T") {
        setTab("test");
        return;
      }
      if (!typing && gameKey(ev) === "settings") {
        settingsWindow();
        return;
      }
      if (gen.onKey(ev)) return;
      // Escape with nothing open in the tab: back to the library
      if (ev.key === "Escape") setTab("lib");
      return;
    }
    if (ev.target instanceof HTMLSelectElement || ev.target instanceof HTMLInputElement) return;
    if (tool === "G") {
      setTab("gen");
      return;
    }
    if (tool === "T") {
      setTab("test");
      return;
    }
    if (tool === "L") return;
    if (gameKey(ev) === "settings") {
      settingsWindow();
      return;
    }
    if (ev.key === "Escape" && confirmDelete.on) {
      confirmDelete.on = false;
      void fillAbout();
      return;
    }
    if (ev.key === "Escape") {
      if (!detail.hidden) detail.hidden = true;
      else if (chosen || point) {
        point = null;
        show(null);
      } else back();
    } else if (tool === "D") {
      if (point) void drawDetail(point.x, point.y);
      else if (chosen) void drawDetail(chosen.x, chosen.y);
    } else if (tool === "F") {
      detail.hidden = true;
      fit();
    } else if (tool === "P") showPaper();
    else if (tool === "V") showLive();
  };
  window.addEventListener("keydown", onKey);
  whole.addEventListener("click", () => {
    detail.hidden = true;
    fit();
  });
  const onResize = () => apply();
  window.addEventListener("resize", onResize);

  // the worlds: the test worlds, then those made here
  const g = api();
  let list: WorldInfo[] = [];
  const fillList = async (select?: string) => {
    list = g ? await g.worlds() : [];
    pick.replaceChildren();
    const groups = [
      ["Test worlds", list.filter((w) => !w.made)],
      ["Made here", list.filter((w) => w.made)],
    ] as const;
    for (const [name, ws] of groups) {
      if (!ws.length) continue;
      const og = el("optgroup");
      og.label = name;
      for (const w of ws) {
        const o = el("option", undefined, `${w.label} (${w.km} km)`);
        o.value = w.code;
        og.append(o);
      }
      pick.append(og);
    }
    if (select && list.some((w) => w.code === select)) pick.value = select;
  };
  await fillList();
  if (!g) status.textContent = "The sandbox needs the game window (npm start).";
  else if (!list.length) status.textContent = "No world yet: make one in Map generation (Shift+G), or run py tools/sandbox/build.py for the test worlds.";
  pick.addEventListener("change", () => void loadWorld(pick.value));
  if (list.length) await loadWorld(pick.value || list[0].code);

  // copy the code, how a made world was made, delete it, the disk space left
  const confirmDelete = { on: false };
  async function fillAbout(): Promise<void> {
    if (!world) return;
    const w = world;
    const codeEl = el("code", "code-small", w.code);
    const copy = el("button", "small", "Copy code");
    copy.type = "button";
    copy.addEventListener("click", () => {
    paperView?.close();
      void navigator.clipboard.writeText(w.code).then(
        () => (copy.textContent = "Copied"),
        () => (copy.textContent = "Could not copy"),
      );
      setTimeout(() => (copy.textContent = "Copy code"), 1500);
    });
    const row = el("div", "about-row");
    row.append(codeEl, copy);
    about.replaceChildren(row);
    if (w.make) {
      const d = el("details", "made");
      d.append(el("summary", undefined, `Made here in ${Math.round(w.make.seconds / 60)} min: what each step made`));
      for (const st of w.make.steps) {
        const t = el("table", "facts");
        t.append(el("caption", undefined, st.step));
        for (const [a, b] of st.facts) {
          const tr = el("tr");
          tr.append(el("th", undefined, a), el("td", undefined, b));
          t.append(tr);
        }
        d.append(t);
      }
      about.append(d);
    }
    const info = list.find((x) => x.code === w.code);
    if (info?.made && g) {
      const size = await g.genSize(w.code).catch(() => 0);
      const del = el("button", "small", `Delete this world (${(size / 1e6).toFixed(0)} MB)`);
      del.type = "button";
      const box = el("div", "about-row");
      const ask = () => {
        box.replaceChildren(el("span", "confirm", `Delete “${w.label}”, its bake and its index? `));
        const yes = el("button", "small", "Yes, delete it");
        yes.type = "button";
        const no = el("button", "small", "No");
        no.type = "button";
        confirmDelete.on = true;
        no.addEventListener("click", () => {
          confirmDelete.on = false;
          box.replaceChildren(del);
        });
        yes.addEventListener("click", async () => {
          confirmDelete.on = false;
          try {
            const freed = await g.genDelete(w.code);
            status.textContent = `Deleted: ${(freed / 1e6).toFixed(0)} MB freed.`;
            await fillList();
            world = null;
            if (list.length) await loadWorld(pick.value || list[0].code);
          } catch (e) {
            status.textContent = `Could not delete it: ${String(e)}`;
          }
        });
        box.append(yes, " ", no);
      };
      del.addEventListener("click", ask);
      box.append(del);
      about.append(box);
    }
    if (g) {
      const free = await g.genDisk().catch(() => 0);
      about.append(el("p", "count", `Disk space left: ${(free / 1e9).toFixed(1)} GB`));
    }
  }

  // the tabs
  let tab: "lib" | "test" | "gen" = "lib";
  let test = showTestMap(testBox, () => settingsWindow());
  /** The settings; over the test map the boxes of the interface can be moved. */
  function settingsWindow(): void {
    openSettings(root, tab === "test" ? (done) => test.moveBoxes(done) : undefined);
  }
  /** Shows a square of a world in the Test map tab, or the fixed test map again. */
  const openTest = (at: LiveAt | null) => {
    test.dispose();
    testBox.replaceChildren();
    test = showTestMap(testBox, () => settingsWindow(), at, () => openTest(null));
    setTab("test");
  };
  const gen = showGenerate(
    genBox,
    {
      openWorld: (code) => {
        void (async () => {
          await fillList(code);
          setTab("lib");
          await loadWorld(code);
        })();
      },
      refresh: () => void fillList(world?.code),
    },
    (text) => {
      busy.hidden = !text;
      busy.textContent = text;
    },
  );
  busy.addEventListener("click", () => setTab("gen"));
  const setTab = (t: typeof tab) => {
    tab = t;
    if (t !== "lib") paperView?.close();
    libTab.setAttribute("aria-selected", String(t === "lib"));
    testTab.setAttribute("aria-selected", String(t === "test"));
    genTab.setAttribute("aria-selected", String(t === "gen"));
    page.style.visibility = t === "lib" ? "visible" : "hidden";
    genBox.hidden = t !== "gen";
    testBox.hidden = t !== "test";
    if (t === "gen") gen.shown();
    else if (t === "test") test.shown();
    else apply();
  };
  libTab.addEventListener("click", () => setTab("lib"));
  testTab.addEventListener("click", () => setTab("test"));
  genTab.addEventListener("click", () => setTab("gen"));
  setTab(list.length ? "lib" : "gen");

  return () => {
    window.removeEventListener("keydown", onKey);
    paperView?.close();
    window.removeEventListener("resize", onResize);
    canvas.removeEventListener("wheel", onWheel);
    canvas.removeEventListener("pointerdown", onDown);
    canvas.removeEventListener("pointermove", onMove);
    canvas.removeEventListener("pointerup", onUp);
    canvas.removeEventListener("dblclick", onDouble);
    app.stage.removeChild(view);
    view.destroy({ children: true });
    gen.dispose();
    test.dispose();
    shell.remove();
  };
}
