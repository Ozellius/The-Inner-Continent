// The game's own interface over a map (look and placement of 23 Dec, TRANSMISSION 496 to 499):
// Surroundings with Legend under it, the statuses, Condition, Observations, the actions and the
// ten buttons. First shown in the sandbox's Test map tab, with the values the core already gives;
// a button with nothing behind it yet is greyed and says which milestone brings it, a gauge
// without a value stays empty.
import type { TestDay, TestState } from "./api";
import { boxes } from "./boxes";
import { compass, pointOf } from "./compass";
import { keyChip } from "./keys";
import { clock, dateOf, metres, rowAt, seasonOf } from "./live";
import { tape } from "./look";
import { el } from "./places";
import { copyIds } from "./keywords";

/** The line icons of the buttons and statuses (24 by 24). */
const ICONS: Record<string, string> = {
  Move: "M4 20L20 4M11 4h9v9",
  Observe: "M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12zM12 9v6M9 12h6",
  Actions: "M4 6h16M4 12h16M4 18h10",
  Note: "M4 20l4-1 11-11-3-3L5 16zM14 6l3 3",
  Map: "M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2zM9 4v14M15 6v14",
  Stats: "M12 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21c0-4 4-6 8-6s8 2 8 6",
  Rig: "M2 6h14l5 5v5H2zM6 20a2 2 0 1 0 0-4M16 20a2 2 0 1 0 0-4",
  Wear: "M8 3l4 3 4-3 5 4-2 5h-2v9H7v-9H5L3 7z",
  Hands: "M14 3l7 7-3 3-7-7zM11 6L3 21",
  Bags: "M6 8h12l-1 12H7zM9 8V5h6v3",
  Book: "M4 5h7v15H4zM13 5h7v15h-7z",
  Log: "M5 5h14M5 10h14M5 15h9M5 20h6",
  Settings: "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M5 19l2-2M17 7l2-2",
  Centre: "M12 2v6M12 16v6M2 12h6M16 12h6",
  Zoom: "M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM16 16l5 5M8 11h6M11 8v6",
  Legend: "M4 5h4v4H4zM11 7h9M4 15h4v4H4zM11 17h9",
  Sheltered: "M3 20L12 4l9 16zM12 4v16",
  Exposed: "M3 8h11a3 3 0 1 0-3-3M3 13h15a3 3 0 1 1-3 3M3 18h7",
  fold: "M5 9l7 7 7-7",
};
const icon = (name: string): SVGSVGElement => {
  const s = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  s.setAttribute("viewBox", "0 0 24 24");
  s.setAttribute("aria-hidden", "true");
  s.innerHTML = `<path d="${ICONS[name]}"/>`;
  return s;
};

/** The scale shared by statuses and needs (design, 23 Dec): a class for the colour, and marks so
 * that the colour is never the only sign. */
export const LEVELS = {
  strong: { marks: "▲▲", means: "helps a lot" },
  help: { marks: "▲", means: "helps" },
  info: { marks: "■", means: "neutral" },
  watch: { marks: "▼", means: "to watch" },
  hinder: { marks: "▼▼", means: "hinders" },
  harm: { marks: "▼▼▼", means: "harms" },
  crit: { marks: "▼▼▼▼", means: "critical" },
} as const;
interface Status {
  name: string;
  level: keyof typeof LEVELS;
}

/** The needs (GS1); their values come with the body. */
const NEEDS = ["Energy", "Water", "Warmth", "Exertion", "Exhaustion", "Mind"];

interface Button {
  /** Its action (keys.ts). */
  id: string;
  label: string;
  /** What it does, shown on hover. */
  title?: string;
  run?: () => void;
  /** The milestone that brings it. */
  later?: string;
}

export interface GameUi {
  readonly box: HTMLElement;
  /** The moment and the place, with the day table where the explorer stands. */
  show(s: TestState, d: TestDay, weather: string): void;
  /** The scale bar, `px` wide on the screen. */
  scale(px: number, text: string): void;
  /** Whether the explorer walks: Move shows it and stops them. */
  walking(on: boolean): void;
  /** Whether the big paper map is open. */
  mapOpen(on: boolean): void;
  /** Presses the button of an action of the game (keys.ts). */
  press(id: string): void;
  /** The Legend: its list; whether it is open. */
  readonly key: { list: HTMLElement; isOpen(): boolean };
  /** What Look, Observe and Analyse said, the newest first; whether an Observe is under way. */
  said(rows: HTMLElement[], texts: { id: string; text: string }[]): void;
  observing(on: boolean): void;
  /** Puts the Log over the ten buttons; whether it is open. */
  log(box: HTMLElement): void;
  logOpen(on: boolean): void;
  /** Puts the Route box among the others. */
  route(box: HTMLElement): void;
  /** Where the boxes lie, and moving them. */
  readonly boxes: ReturnType<typeof boxes>;
}

export function gameUi(act: { move(): void; observe(): void; actions(button: HTMLElement): void; map(): void; settings(): void; centre(): void; zoom(closer: boolean): void; legend(): void; log(): void }, ids = false): GameUi {
  const box = el("div", "gui");
  const button = (b: Button): HTMLButtonElement => {
    const e = el("button", "key-btn gui-btn");
    e.type = "button";
    e.dataset.button = b.label;
    e.dataset.act = b.id;
    e.append(icon(b.label), el("span", undefined, b.label), keyChip(b.id));
    if (b.later) {
      e.setAttribute("aria-disabled", "true");
      e.title = `Comes with ${b.later}`;
    } else {
      if (b.title) e.title = b.title;
      e.addEventListener("click", () => b.run?.());
    }
    return e;
  };
  const panel = (cls: string, title?: string): HTMLElement => {
    const p = el("section", `box gui-${cls}`);
    if (title) {
      const head = el("div", "gui-title");
      head.append(tape(title));
      p.append(head);
    }
    box.append(p);
    return p;
  };

  // Surroundings, with Legend under it
  const env = panel("env", "Surroundings");
  const envWell = el("div", "well");
  const rose = compass();
  const now = el("div", "gui-now");
  const hour = el("div", "gui-hour");
  const date = el("div");
  const season = el("div");
  const air = el("div");
  air.title = "The mean of the day; the temperature of the hour comes with the weather (M5)";
  now.append(hour, date, season, air);
  const rows = el("dl", "gui-rows");
  const line = (name: string): HTMLElement => {
    const v = el("dd");
    rows.append(el("dt", undefined, name), v);
    return v;
  };
  const [weather, wind, sun, sight, sounds] = ["Weather", "Wind", "Sun", "Sight", "Sounds"].map(line);
  wind.title = "The world's prevailing wind; its force and its changes come with the weather (M5)";
  sight.title = "How far the detail of the map is made out";
  sounds.textContent = "–";
  sounds.title = "Comes with M5";
  const scale = el("div", "gui-scale");
  const bar = el("i");
  const barText = el("span");
  scale.append(bar, barText);
  envWell.append(rose.dial, now, rows, scale);
  env.append(envWell);
  const legend = panel("legend");
  // (it opens under its button; what it lists comes with the map)
  const key = button({ id: "legend", label: "Legend", title: "What the map in view shows", run: () => open(!opened) });
  const list = el("div", "gui-key");
  list.hidden = true;
  let opened = false;
  const open = (on: boolean) => {
    opened = on;
    list.hidden = !on;
    key.setAttribute("aria-expanded", String(on));
    if (on) act.legend();
  };
  open(false);
  legend.append(key, list);

  // the statuses by type; a type with none is not shown
  const statuses = panel("status");
  const showStatuses = (groups: [string, Status[]][]) => {
    const shown = groups.filter(([, list]) => list.length);
    statuses.hidden = !shown.length;
    statuses.replaceChildren(
      ...shown.map(([name, list]) => {
        const g = el("div", "gui-group");
        const well = el("div", "well");
        for (const s of list) {
          const l = LEVELS[s.level];
          const b = el("span", `gui-badge lv-${s.level}`);
          b.title = `${s.name}: ${l.means}`;
          b.append(icon(s.name), el("span", undefined, s.name), el("small", undefined, l.marks));
          well.append(b);
        }
        g.append(el("span", "gui-type", name), well);
        return g;
      }),
    );
  };
  showStatuses([]);

  const cond = panel("cond", "Condition");
  const needs = el("div", "well");
  needs.title = "The body comes with M4";
  for (const n of NEEDS) {
    const q = el("div", "gui-need");
    q.append(el("span", undefined, n), el("div", "gui-rule"), el("span", "gui-value", "–"));
    needs.append(q);
  }
  cond.append(needs);

  // what Look, Observe and Analyse said, the newest first
  const seen = panel("seen", "Observations");
  const fold = el("button", "gui-fold");
  fold.type = "button";
  fold.append(icon("fold"));
  const setFold = (on: boolean) => {
    seen.classList.toggle("folded", on);
    fold.setAttribute("aria-expanded", String(!on));
    fold.setAttribute("aria-label", on ? "Unfold the observations" : "Fold the observations");
  };
  fold.addEventListener("click", () => setFold(!seen.classList.contains("folded")));
  setFold(false);
  const title = seen.querySelector(".gui-title");
  let shown: { id: string; text: string }[] = [];
  if (ids) {
    const copy = el("button", "small", "Copy IDs");
    copy.type = "button";
    copy.title = "Copies the IDs of these lines with their texts";
    copyIds(copy, () => shown);
    title?.append(copy);
  }
  title?.append(fold);
  const lines = el("div", "well");
  lines.append(el("span", "count", "none yet"));
  seen.append(lines);

  const keys = (cls: string, list: Button[]) => {
    const p = panel(cls);
    p.append(...list.map(button));
    return p;
  };
  const acts = keys(
    "act",
    [{ id: "move", label: "Move", title: "Walks the way drawn by clicking on the map, or stops; Esc takes the last point back", run: act.move },
      { id: "observe", label: "Observe", title: "Looks round for what is hidden in sight, standing still", run: act.observe },
      { id: "actions", label: "Actions", title: "What can be done here; a right click on the map: there", run: () => act.actions(box.querySelector<HTMLElement>("[data-button='Actions']") ?? box) },
      { id: "note", label: "Note", later: "M3" },
      { id: "map", label: "Map", title: "The big paper map: the ground discovered so far", run: act.map }],
  );
  const btnsBox = keys("btns", [
    ...["Stats", "Rig", "Wear", "Hands", "Bags"].map((label) => ({ id: label.toLowerCase(), label, later: "M4" })),
    { id: "book", label: "Book", later: "M7" },
    { id: "log", label: "Log", title: "The last events and thoughts", run: act.log },
    { id: "settings", label: "Settings", run: act.settings },
    { id: "centre", label: "Centre", title: "The explorer in the middle of the map", run: act.centre },
    { id: "closer", label: "Zoom", title: "Closer; with a right click, farther", run: () => act.zoom(true) },
  ]);
  box.querySelector("[data-button='Zoom']")?.addEventListener("contextmenu", (ev) => {
    ev.preventDefault();
    act.zoom(false);
  });

  const places = boxes(box);
  for (const [id, b] of [["env", env], ["legend", legend], ["status", statuses], ["cond", cond], ["seen", seen], ["act", acts], ["btns", btnsBox]] as const) places.add(id, b);

  return {
    box,
    boxes: places,
    log(b) {
      btnsBox.append(b);
    },
    logOpen(on) {
      box.querySelector("[data-button='Log']")?.setAttribute("aria-pressed", String(on));
    },
    route(b) {
      box.append(b);
      places.add("route", b);
    },
    press(id) {
      if (id === "farther") act.zoom(false);
      else box.querySelector<HTMLButtonElement>(`[data-act='${id}']`)?.click();
    },
    key: { list, isOpen: () => opened },
    show(s, d, name) {
      const r = rowAt(d, s.hour);
      rose.show(d, s.hour);
      hour.textContent = clock(s.hour);
      date.textContent = dateOf(s.day);
      season.textContent = seasonOf(s.day);
      air.replaceChildren(`${Math.round(d.air_c)} °C `, el("span", "count", "mean"));
      weather.textContent = name;
      wind.textContent = `${pointOf(d.wind_from)}, ${d.sheltered ? "sheltered" : "exposed"}`;
      const up = r[0] > 0;
      sun.textContent = up ? `${pointOf(r[1])}, ${Math.round(r[0])}° up` : "down";
      sun.title = up && !d.shadows ? "Behind the clouds: no shadows" : "";
      sight.textContent = `${r[7].split(/[,:]/)[0]}, ${metres(r[5])}`;
      const at: Status = d.sheltered ? { name: "Sheltered", level: "help" } : { name: "Exposed", level: "harm" };
      showStatuses([["Environment", [at]]]);
    },
    scale(px, text) {
      bar.style.width = `calc(${px}px / var(--fit, 1))`;
      barText.textContent = text;
    },
    said(rows, texts) {
      shown = texts;
      lines.replaceChildren(...(rows.length ? rows : [el("span", "count", "none yet")]));
      lines.scrollTop = 0;
    },
    observing(on) {
      box.querySelector("[data-button='Observe']")?.setAttribute("aria-pressed", String(on));
    },
    mapOpen(on) {
      box.querySelector("[data-button='Map']")?.setAttribute("aria-pressed", String(on));
    },
    walking(on) {
      box.querySelector("[data-button='Move']")?.setAttribute("aria-pressed", String(on));
    },
  };
}
