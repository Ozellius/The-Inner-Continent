// Look, Observe and Analyse on the map (design, OA1 to OA5, IX3; user, 29 Dec, TRANSMISSION 583
// and 587): the menu of a right click, with only the actions that already work; the text said over
// the spot; the time an Observe or an Analyse takes, under the explorer's cross; the marks of the
// hidden places found. What is said, and whether it can be, is the core's (core/src/game/looking.rs).
import type { Aim, Doing, Find, Intent, Statement, Update } from "./api";
import { clock, metres } from "./live";
import { el } from "./places";

export interface LooksHost {
  do(intent: Intent): Promise<unknown>;
  /** The explorer's place, km. */
  feet(): [number, number] | null;
  /** The map moves to a point. */
  centre(x: number, y: number): void;
  /** Shows what was said, the newest first, in the Observations box. */
  said(rows: HTMLElement[], texts: { id: string; text: string }[]): void;
  /** Draws what lies over the map again. */
  redraw(): void;
  /** The IDs of the lines are shown (sandbox). */
  ids: boolean;
  /** Whether an Observe of all in sight is under way. */
  observing(on: boolean): void;
}
type At = (x: number, y: number) => [number, number];

export interface Looks {
  /** The menu, the text and the progress, laid over the map. */
  readonly box: HTMLElement;
  /** The bar of the action under way, if any; whether the menu is open. */
  bar(): HTMLElement | null;
  isOpen(): boolean;
  /** Opens the menu of a point (km) at a place of the box, px. */
  menu(p: { x: number; y: number }, at: [number, number]): Promise<void>;
  /** The Observe button: all in sight, or leaves the one under way. */
  observe(): void;
  /** The Actions button: the menu of the ground at the explorer's feet, over the button. */
  actions(at: [number, number]): void;
  /** Esc: closes the menu, leaves the action, or takes the text away; false when none was there. */
  back(): boolean;
  /** Takes the menu and the text away (a click elsewhere). */
  close(): void;
  hear(u: Update): void;
  /** `at`: where a point of the world is on the map, px. */
  draw(g: CanvasRenderingContext2D, at: At, lit: number): void;
}

const NAMES: Record<Statement["act"], string> = { look: "Look", observe: "Observe", analyse: "Analyse", seen: "Seen" };
const DOING: Record<Doing["act"], string> = { observe: "Observing", analyse: "Analysing" };
const CLARITY = ["", "far", "rough", "well"];
/** The text over the map goes after so many ms, and a little more for each letter. */
const STAYS = 4000;
const PER_LETTER = 60;

/** The pale edge of the symbols laid over the map, by day and at night: dim enough not to shine
 * (user, 30 Dec). */
export const EDGE = { day: "#dedbcf", night: "#8f8e88" };

/** The sign of a hidden place that was found, as topographic maps draw it, on a pale edge. */
export function findSign(g: CanvasRenderingContext2D, kind: string, x: number, y: number, edge = EDGE.day): void {
  const sign = new Path2D();
  let colour = "#2b2622";
  let full = false;
  if (kind === "cave") {
    // a dark arch
    sign.moveTo(x - 6, y + 5);
    sign.lineTo(x - 6, y - 1);
    sign.arc(x, y - 1, 6, Math.PI, 0);
    sign.lineTo(x + 6, y + 5);
    sign.lineTo(x + 2.5, y + 5);
    sign.lineTo(x + 2.5, y);
    sign.arc(x, y, 2.5, 0, Math.PI, true);
    sign.lineTo(x - 2.5, y + 5);
    sign.closePath();
    full = true;
  } else if (kind === "spring" || kind === "geothermal") {
    colour = "#2468a8";
    sign.arc(x, y + (kind === "spring" ? 0 : 3), 3.4, 0, 2 * Math.PI);
    // (steam)
    if (kind === "geothermal")
      for (const d of [-4, 0, 4]) {
        sign.moveTo(x + d, y - 3);
        sign.bezierCurveTo(x + d + 2.5, y - 5, x + d - 2.5, y - 7, x + d, y - 9);
      }
  } else if (kind === "way" || kind === "crag") {
    // up the rock: two chevrons
    for (const d of [-3, 3]) {
      sign.moveTo(x - 5, y + d + 3);
      sign.lineTo(x, y + d - 2);
      sign.lineTo(x + 5, y + d + 3);
    }
  } else sign.rect(x - 4, y - 4, 8, 8);
  g.lineJoin = g.lineCap = "round";
  g.strokeStyle = edge;
  g.lineWidth = full ? 3 : 5;
  g.stroke(sign);
  if (full) {
    g.fillStyle = colour;
    g.fill(sign);
  } else {
    g.strokeStyle = colour;
    g.lineWidth = 1.9;
    g.stroke(sign);
  }
}

export function looks(host: LooksHost): Looks {
  const box = el("div", "looks");
  const menuBox = el("div", "box look-menu");
  menuBox.setAttribute("role", "menu");
  menuBox.hidden = true;
  const tip = el("div", "box look-tip");
  tip.setAttribute("role", "status");
  tip.hidden = true;
  const bar = el("div", "box look-doing");
  bar.hidden = true;
  const barName = el("span");
  const barFill = el("i");
  const barWell = el("div", "well");
  barWell.append(barFill);
  bar.append(barName, barWell, el("small", undefined, "Esc to leave"));
  box.append(menuBox, tip, bar);

  let doing: Doing | null = null;
  let finds: Find[] = [];
  /** The point the text is about. */
  let about: [number, number] | null = null;
  let timer = 0;
  /** Counts the menus asked for: only the last one opens. */
  let asked = 0;

  const hideTip = () => {
    window.clearTimeout(timer);
    tip.hidden = true;
    about = null;
  };
  const say = (p: [number, number], text: string, clarity: number) => {
    hideTip();
    about = p;
    tip.className = `box look-tip look-${CLARITY[clarity]}`;
    tip.textContent = text;
    tip.hidden = false;
    // (its place is worked out with the drawing)
    host.redraw();
    timer = window.setTimeout(hideTip, STAYS + PER_LETTER * text.length);
  };
  const failed = (p: [number, number]) => (e: unknown) => say(p, e instanceof Error ? e.message : String(e), 2);
  const closeMenu = () => {
    asked++;
    menuBox.hidden = true;
  };

  const look = async (p: [number, number]) => {
    const s = (await host.do({ do: "look", x: p[0], y: p[1] })) as Statement | null;
    say(p, s ? s.text : "Too far to make out", s ? s.clarity : 1);
  };
  const start = (act: "observe" | "analyse", p?: [number, number]) => {
    hideTip();
    return host.do(p ? { do: act, x: p[0], y: p[1] } : { do: act });
  };

  const menu = async (q: { x: number; y: number }, at: [number, number], here = false) => {
    hideTip();
    closeMenu();
    const mine = asked;
    const p: [number, number] = [q.x, q.y];
    const a = (await host.do({ do: "aim", x: q.x, y: q.y })) as Aim;
    if (mine !== asked) return;
    const row = (name: string, no: string, run: () => Promise<unknown>) => {
      const b = el("button", "look-row");
      b.type = "button";
      b.setAttribute("role", "menuitem");
      b.dataset.do = name;
      b.append(el("span", undefined, name), el("small", undefined, no));
      if (no) b.setAttribute("aria-disabled", "true");
      b.addEventListener("click", () => {
        if (no) return;
        closeMenu();
        run().catch(failed(p));
      });
      return b;
    };
    const far = a.analyse === "far" ? `${metres(a.m)} away, reaches ${a.reach} m` : a.analyse === "nothing" ? "nothing to measure" : "";
    menuBox.replaceChildren(
      el("div", "look-where", here ? "Here" : metres(a.m)),
      row("Look", a.best ? "" : "never seen", () => look(p)),
      row("Observe", a.observe ? "" : "out of sight", () => start("observe", here ? undefined : p)),
      row("Analyse", far, () => start("analyse", p)),
    );
    menuBox.hidden = false;
    // inside the map
    const [w, h] = [menuBox.offsetWidth, menuBox.offsetHeight];
    const [x, y] = [Math.min(at[0], box.clientWidth - w - 4), at[1] + h > box.clientHeight - 4 ? at[1] - h : at[1]];
    menuBox.style.transform = `translate(${Math.max(4, x)}px, ${Math.max(4, y)}px)`;
    menuBox.querySelector<HTMLElement>("button")?.focus({ preventScroll: true });
  };
  menuBox.addEventListener("keydown", (ev) => {
    const rows = [...menuBox.querySelectorAll("button")];
    const step = ev.key === "ArrowDown" ? 1 : ev.key === "ArrowUp" ? -1 : 0;
    // (Enter presses the row, and must not start the walk)
    if (ev.key === "Enter" || ev.key === " ") return ev.stopPropagation();
    if (!step) return;
    ev.preventDefault();
    ev.stopPropagation();
    const i = rows.indexOf(document.activeElement as HTMLButtonElement);
    rows[(i + step + rows.length) % rows.length].focus();
  });
  menuBox.addEventListener("contextmenu", (ev) => ev.preventDefault());

  /** A thing said, for the Observations box. */
  const written = (s: Statement): HTMLElement => {
    const row = el("button", `seen-row look-${CLARITY[s.clarity]}`);
    row.type = "button";
    row.dataset.id = s.id;
    const where = s.at && s.m >= 1 ? `, ${metres(s.m)} ${s.side}` : "";
    row.append(el("time", undefined, clock(s.hour)), el("span", undefined, s.text), el("small", undefined, `${NAMES[s.act]}${where}${host.ids ? ` · ${s.id}` : ""}`));
    const at = s.at;
    if (at) {
      row.title = "Shows it on the map";
      row.addEventListener("click", () => host.centre(...at));
    } else row.disabled = true;
    return row;
  };

  return {
    box,
    bar: () => (doing ? bar : null),
    isOpen: () => !menuBox.hidden,
    menu,
    observe() {
      closeMenu();
      const feet = host.feet();
      const run = doing ? host.do({ do: "back" }) : start("observe");
      run.catch(failed(feet ?? [0, 0]));
    },
    actions(at) {
      const feet = host.feet();
      if (!menuBox.hidden) closeMenu();
      else if (feet) menu({ x: feet[0], y: feet[1] }, at, true).catch(failed(feet));
    },
    back() {
      if (!menuBox.hidden) closeMenu();
      else if (doing) host.do({ do: "back" }).catch(() => {});
      else if (!tip.hidden) hideTip();
      else return false;
      return true;
    },
    close() {
      closeMenu();
      hideTip();
    },
    hear(u) {
      if (u.doing !== undefined) {
        doing = u.doing;
        bar.hidden = !doing;
        host.observing(doing?.act === "observe" && !doing.at);
        if (doing) {
          barName.textContent = DOING[doing.act];
          barFill.style.width = `${((100 * doing.done) / doing.hours).toFixed(1)}%`;
        }
      }
      if (u.finds) finds = u.finds;
      if (u.seen) {
        // the newest first; what one look round said stays in its order, the nearest first
        const rows: Statement[][] = [];
        for (const s of u.seen) {
          const last = rows.at(-1)?.[0];
          if (last && last.act === s.act && last.day === s.day && last.hour === s.hour && s.act !== "look") rows.at(-1)?.push(s);
          else rows.push([s]);
        }
        const all = rows.reverse().flat();
        host.said(all.map(written), all);
      }
    },
    draw(g, at, lit) {
      g.save();
      if (lit !== 1) g.filter = `brightness(${1 / lit})`;
      for (const f of finds) findSign(g, f.kind, ...at(f.x, f.y), lit === 1 ? EDGE.day : EDGE.night);
      g.restore();
      const put = (e: HTMLElement, p: [number, number], below: number) => {
        const [x, y] = at(...p);
        const [w, h] = [e.offsetWidth, e.offsetHeight];
        const inside = (v: number, most: number) => Math.min(Math.max(4, v), Math.max(4, most - 4));
        e.style.transform = `translate(${inside(x - w / 2, box.clientWidth - w)}px, ${inside(y + below, box.clientHeight - h)}px)`;
      };
      const feet = host.feet();
      if (doing && feet) put(bar, feet, 18);
      if (about) put(tip, about, 14);
    },
  };
}
