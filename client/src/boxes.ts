// Where the boxes of the game's interface lie over the map, and moving them by hand (user, 23
// Dec, TRANSMISSION 497): a drag, or the arrow keys. A box snaps to the edges of the map and to
// the other boxes, stays on the screen, and is held by its nearest side, so that it keeps its
// place on another window or at another size. A box never moved keeps the place the style sheet
// gives it; Legend then follows Surroundings, and Route the actions.
import { tape } from "./look";
import { el } from "./places";
import { type BoxId, type BoxPlace, type BoxPlaces, keepPlaces, settings } from "./settings";

/** A box snaps to a line nearer than this, px. */
const SNAP = 8;
/** The gap between two boxes that touch, px. */
const GAP = 4;
/** One press of an arrow key, px. */
const ARROW = 5;
const NAMES: Record<BoxId, string> = {
  env: "Surroundings",
  legend: "Legend",
  status: "Statuses",
  cond: "Condition",
  seen: "Observations",
  act: "Actions",
  route: "Route",
  btns: "Buttons",
};
/** The box each of these goes with, as long as it has no place of its own. */
const FOLLOWS: Partial<Record<BoxId, BoxId>> = { legend: "env", route: "act" };

interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}
const clamp = (v: number, max: number) => Math.max(0, Math.min(v, max));
const meet = (a: Rect, b: Rect) => a.x < b.x + b.w - 1 && b.x < a.x + a.w - 1 && a.y < b.y + b.h - 1 && b.y < a.y + a.h - 1;

export interface Boxes {
  add(id: BoxId, box: HTMLElement): void;
  /** A small button of the sandbox, kept on the top edge where no box is. */
  aside(button: HTMLElement): void;
  layout(): void;
  /** The largest part of the map no box covers, in pixels from the map's corner. */
  free(): { left: number; top: number; width: number; height: number };
  /** Lets the player move the boxes, until they say it is done. */
  move(done: () => void): void;
  dispose(): void;
}

export function boxes(gui: HTMLElement): Boxes {
  const all = new Map<BoxId, HTMLElement>();
  let extra: HTMLElement | null = null;
  /** The places while they are being changed. */
  let draft: BoxPlaces | null = null;
  let stop: (() => void) | null = null;
  const note = el("p", "moving-note");
  note.setAttribute("role", "status");

  const placeOf = (id: BoxId): BoxPlace | undefined => (draft ?? settings().places)[id];
  // (the whole interface may be drawn smaller than the page: everything here is in its own pixels)
  const scale = () => Number(getComputedStyle(gui).zoom) || 1;
  const size = () => {
    const [r, k] = [gui.getBoundingClientRect(), scale()];
    return { W: r.width / k, H: r.height / k };
  };
  const rect = (e: HTMLElement): Rect => {
    const [r, g, k] = [e.getBoundingClientRect(), gui.getBoundingClientRect(), scale()];
    return { x: (r.left - g.left) / k, y: (r.top - g.top) / k, w: r.width / k, h: r.height / k };
  };
  const shown = () => [...all].filter(([, e]) => e.offsetWidth > 0);

  const hold = (e: HTMLElement, p: BoxPlace | undefined) => {
    const s = e.style;
    s.left = s.right = s.top = s.bottom = s.transform = "";
    if (!p) return;
    s.left = p.x === "left" ? `${p.dx}px` : p.x === "middle" ? `calc(50% + ${p.dx}px)` : "auto";
    s.right = p.x === "right" ? `${p.dx}px` : "auto";
    s.transform = p.x === "middle" ? "translateX(-50%)" : "none";
    s.top = p.y === "top" ? `${p.dy}px` : "auto";
    s.bottom = p.y === "bottom" ? `${p.dy}px` : "auto";
  };
  const put = (e: HTMLElement, x: number, y: number) => {
    const s = e.style;
    [s.left, s.right, s.top, s.bottom, s.transform] = [`${x}px`, "auto", `${y}px`, "auto", "none"];
  };

  const layout = () => {
    if (!gui.offsetParent) return;
    const { W, H } = size();
    for (const [id, e] of all) hold(e, placeOf(id));
    // (the style sheet puts Legend under Surroundings, whatever its height)
    const env = all.get("env");
    if (env) gui.style.setProperty("--under-env", `${rect(env).h + GAP}px`);
    for (const [id, lead] of Object.entries(FOLLOWS) as [BoxId, BoxId][]) {
      const [e, by] = [all.get(id), all.get(lead)];
      if (!e?.offsetWidth || !by || placeOf(id) || !placeOf(lead)) continue;
      const [r, b] = [rect(e), rect(by)];
      const under = b.y + b.h / 2 < H / 2;
      put(e, id === "route" ? b.x + (b.w - r.w) / 2 : b.x, under ? b.y + b.h + GAP : b.y - r.h - GAP);
    }
    for (const [id, e] of shown()) {
      const r = rect(e);
      const [x, y] = [clamp(r.x, W - r.w), clamp(r.y, H - r.h)];
      if ((placeOf(id) || FOLLOWS[id]) && (Math.abs(x - r.x) > 0.5 || Math.abs(y - r.y) > 0.5)) put(e, x, y);
    }
    if (extra?.offsetWidth) {
      const [b, taken] = [rect(extra), shown().map(([, e]) => rect(e))];
      const spots = [...taken.map((t) => t.x + t.w + GAP), 0].filter((x) => x + b.w <= W);
      extra.style.left = `${spots.find((x) => !taken.some((t) => meet({ ...b, x, y: 0 }, t))) ?? 0}px`;
    }
    if (!draft) return;
    const rects = shown().map(([id, e]) => ({ id, e, r: rect(e) }));
    const over = rects.filter((a) => rects.some((b) => b !== a && meet(a.r, b.r)));
    for (const a of rects) a.e.classList.toggle("over", over.includes(a));
    note.textContent = over.length ? `On top of each other: ${over.map((a) => NAMES[a.id]).join(", ")}.` : "Drag a box, or choose it with Tab and use the arrow keys.";
  };

  /** (see Boxes.free) */
  const free = () => {
    const { W, H } = size();
    const k = scale();
    // (Route comes and goes: the map does not move for it)
    const taken = shown().filter(([id]) => id !== "route").map(([, e]) => rect(e));
    const [xs, ys] = [[0, W], [0, H]];
    for (const t of taken) {
      xs.push(t.x, t.x + t.w);
      ys.push(t.y, t.y + t.h);
    }
    const sorted = (v: number[]) => [...new Set(v)].sort((a, b) => a - b);
    let best = { x: 0, y: 0, w: W, h: H };
    let most = 0;
    for (const [i, y] of sorted(ys).entries()) {
      for (const y2 of sorted(ys).slice(i + 1)) {
        // between these two heights, the widest gap
        const walls = taken.filter((t) => t.y < y2 - 1 && t.y + t.h > y + 1);
        for (const x of [0, ...walls.map((t) => t.x + t.w)]) {
          const x2 = Math.min(W, ...walls.filter((t) => t.x + t.w > x + 1).map((t) => t.x));
          const [w, h] = [x2 - x, y2 - y];
          const worth = Math.min(w, h) + Math.max(w, h) / 1000;
          if (w > 0 && worth > most) [most, best] = [worth, { x, y, w, h }];
        }
      }
    }
    return { left: best.x * k, top: best.y * k, width: best.w * k, height: best.h * k };
  };

  let asked = 0;
  const later = () => {
    cancelAnimationFrame(asked);
    asked = requestAnimationFrame(layout);
  };
  const watch = new ResizeObserver(later);
  watch.observe(gui);
  window.addEventListener("settings", later);

  /** The place of a box whose corner is at (x, y), held by its nearest side. */
  const nearest = (e: HTMLElement, x: number, y: number): BoxPlace => {
    const [{ W, H }, r] = [size(), rect(e)];
    const c = x + r.w / 2;
    const [side, dx]: [BoxPlace["x"], number] = Math.abs(c - W / 2) < W / 6 ? ["middle", c - W / 2] : c < W / 2 ? ["left", x] : ["right", W - x - r.w];
    const top = y + r.h / 2 < H / 2;
    return { x: side, dx: Math.round(dx), y: top ? "top" : "bottom", dy: Math.round(top ? y : H - y - r.h) };
  };
  /** The corner (x, y) of a box, on the lines near it. */
  const snapped = (id: BoxId, e: HTMLElement, x: number, y: number): [number, number] => {
    const [{ W, H }, r] = [size(), rect(e)];
    const [xs, ys] = [[0, W - r.w, (W - r.w) / 2], [0, H - r.h]];
    for (const [other, o] of shown()) {
      // (not to itself, nor to what follows it)
      if (other === id || (FOLLOWS[other] === id && !placeOf(other))) continue;
      const b = rect(o);
      xs.push(b.x, b.x + b.w - r.w, b.x + b.w + GAP, b.x - r.w - GAP);
      ys.push(b.y, b.y + b.h - r.h, b.y + b.h + GAP, b.y - r.h - GAP);
    }
    const near = (v: number, lines: number[]) => {
      const n = lines.reduce((a, b) => (Math.abs(b - v) < Math.abs(a - v) ? b : a));
      return Math.abs(n - v) < SNAP ? n : v;
    };
    return [clamp(near(x, xs), W - r.w), clamp(near(y, ys), H - r.h)];
  };

  const move = (done: () => void) => {
    if (stop) return;
    draft = { ...settings().places };
    gui.classList.add("moving");
    // everything else waits
    const waiting: HTMLElement[] = [];
    const hush = (e: Element) => {
      if (!(e instanceof HTMLElement) || e.inert) return;
      e.inert = true;
      waiting.push(e);
    };
    for (let e: HTMLElement = gui; e.parentElement && e !== document.body; e = e.parentElement) {
      for (const o of e.parentElement.children) if (o !== e) hush(o);
    }
    if (extra) hush(extra);
    for (const [id, e] of all) {
      for (const part of e.children) hush(part);
      e.tabIndex = 0;
      e.setAttribute("aria-label", NAMES[id]);
    }
    const bar = el("section", "box gui-moving");
    const foot = el("div", "set-foot");
    const button = (label: string, key: string, run: () => void) => {
      const b = el("button", "key-btn");
      b.type = "button";
      b.append(el("span", undefined, label));
      if (key) b.append(el("span", "key", key));
      b.addEventListener("click", run);
      foot.append(b);
      return b;
    };
    const ways = [
      button("Reset places", "", () => {
        draft = {};
        keepPlaces({});
        settle();
      }),
      button("Done", "Esc", () => end()),
    ];
    const well = el("div", "well");
    well.append(note);
    bar.append(tape("Move the boxes"), well, foot);
    gui.append(bar);
    // it stands where it hides no box
    const settle = () => {
      layout();
      const [f, k] = [free(), scale()];
      bar.style.left = `${(f.left + f.width / 2) / k}px`;
      bar.style.top = `${(f.top + f.height / 2) / k}px`;
    };
    settle();

    let drag: { id: BoxId; e: HTMLElement; from: Rect; px: number; py: number } | null = null;
    const set = (id: BoxId, e: HTMLElement, x: number, y: number) => {
      draft = { ...draft, [id]: nearest(e, x, y) };
      layout();
    };
    const boxAt = (t: EventTarget | null) => [...all].find(([, e]) => t instanceof Node && e.contains(t));
    const down = (ev: PointerEvent) => {
      const hit = boxAt(ev.target);
      if (!hit || ev.button !== 0) return;
      ev.preventDefault();
      const [id, e] = hit;
      drag = { id, e, from: rect(e), px: ev.clientX, py: ev.clientY };
      e.setPointerCapture(ev.pointerId);
      e.classList.add("drag");
      e.focus();
    };
    const slide = (ev: PointerEvent) => {
      if (!drag) return;
      const { id, e, from, px, py } = drag;
      const k = scale();
      set(id, e, ...snapped(id, e, from.x + (ev.clientX - px) / k, from.y + (ev.clientY - py) / k));
    };
    const up = () => {
      if (!drag) return;
      drag.e.classList.remove("drag");
      drag = null;
      keepPlaces(draft ?? {});
      settle();
    };
    // the keys of the screen behind wait too
    const onKey = (ev: KeyboardEvent) => {
      ev.stopImmediatePropagation();
      const hit = boxAt(document.activeElement);
      const by = { ArrowLeft: [-ARROW, 0], ArrowRight: [ARROW, 0], ArrowUp: [0, -ARROW], ArrowDown: [0, ARROW] }[ev.key];
      if (ev.key === "Escape") end();
      else if (ev.key === "Tab") {
        const round = [...shown().map(([, e]) => e), ...ways];
        const at = round.indexOf(document.activeElement as HTMLElement);
        round[(at + (ev.shiftKey ? -1 : 1) + round.length) % round.length]?.focus();
      } else if (by && hit) {
        const [[id, e], { W, H }] = [hit, size()];
        const r = rect(e);
        set(id, e, clamp(r.x + by[0], W - r.w), clamp(r.y + by[1], H - r.h));
        keepPlaces(draft ?? {});
        settle();
      } else return;
      ev.preventDefault();
    };
    gui.addEventListener("pointerdown", down);
    gui.addEventListener("pointermove", slide);
    gui.addEventListener("pointerup", up);
    gui.addEventListener("pointercancel", up);
    window.addEventListener("keydown", onKey, true);
    stop = () => {
      stop = null;
      up();
      draft = null;
      gui.removeEventListener("pointerdown", down);
      gui.removeEventListener("pointermove", slide);
      gui.removeEventListener("pointerup", up);
      gui.removeEventListener("pointercancel", up);
      window.removeEventListener("keydown", onKey, true);
      gui.classList.remove("moving");
      bar.remove();
      for (const e of waiting) e.inert = false;
      for (const e of all.values()) {
        e.removeAttribute("tabindex");
        e.removeAttribute("aria-label");
        e.classList.remove("over", "drag");
      }
      layout();
    };
    const end = () => {
      stop?.();
      done();
    };
    all.values().next().value?.focus();
  };

  return {
    add(id, box) {
      all.set(id, box);
      watch.observe(box);
    },
    aside(button) {
      extra = button;
      watch.observe(button);
    },
    layout,
    free,
    move,
    dispose() {
      stop?.();
      watch.disconnect();
      cancelAnimationFrame(asked);
      window.removeEventListener("settings", later);
    },
  };
}
