// What the explorer thinks and the statuses that change, over their cross (design, PT1 to PT9 and
// Game UI), and the Log that keeps them (U6, PT7). When something is said is the core's
// (core/src/game/speaking.rs); a status always comes first and a thought waits for it.
import type { Heard, LogEntry, Update } from "./api";
import { LEVELS } from "./gameui";
import { copyIds, plain, rich } from "./keywords";
import { clock, dateOf, metres } from "./live";
import { tape } from "./look";
import { el } from "./places";
import { settings, type Settings } from "./settings";

export interface VoicesHost {
  /** The explorer's place on the map, px of the box; null where it does not show. */
  cross(): [number, number] | null;
  /** The bar of an Observe or an Analyse, when one is under way. */
  bar(): HTMLElement | null;
  /** A menu is open: nobody thinks. */
  menu(): boolean;
  /** Draws what lies over the map again. */
  redraw(): void;
  /** How often thoughts are let through. */
  often(v: Settings["thoughts"]): void;
  /** Whether the Log is open. */
  shown(open: boolean): void;
  /** The IDs of the texts are shown and can be copied (sandbox). */
  ids: boolean;
}

export interface Voices {
  /** Laid over the map. */
  readonly box: HTMLElement;
  readonly log: HTMLElement;
  toggle(): void;
  /** Esc: closes the Log; false when it was not open. */
  back(): boolean;
  hear(u: Update): void;
  /** Puts what is said beside the explorer. */
  place(): void;
  dispose(): void;
}

/** A status rises and fades in so many ms; a thought in 4 to 6 seconds, by its length. */
const STATUS_MS = 2600;
const thoughtMs = (text: string) => Math.min(6000, 4000 + 40 * plain(text).length);
/** A thought that cannot be shown is dropped after so long, ms. */
const PATIENCE = 10000;

const STOPPED: Record<string, string> = { cliff: "by a cliff", water: "by deep water", gorge: "by a gorge", river: "by a strong river", ice: "by thin ice", edge: "at the edge of the world" };
/** An event of the walk in words. */
function event(e: LogEntry): string {
  const m = metres(e.m);
  if (e.what === "stopped") return `Stopped ${STOPPED[e.why ?? ""] ?? ""} after ${m}`.replace("  ", " ");
  if (e.what === "beside") return `Walked ${m}, and ended beside the point`;
  if (e.what === "noticed") return `Walked ${m}, and noticed the line was lost`;
  return `Arrived after ${m}`;
}

export function voices(host: VoicesHost): Voices {
  const box = el("div", "voices");
  const thought = el("div", "thought");
  const pop = el("div", "status-pop");
  for (const e of [thought, pop]) {
    e.hidden = true;
    e.setAttribute("role", "status");
  }
  box.append(thought, pop);

  let popUntil = 0;
  let line: { h: Heard; since: number } | null = null;
  let timer = 0;
  const timers = new Map<HTMLElement, number>();
  const show = (e: HTMLElement, ms: number) => {
    window.clearTimeout(timers.get(e));
    e.hidden = true;
    // (the animation begins again)
    void e.offsetWidth;
    e.style.setProperty("--ms", `${ms}ms`);
    e.hidden = false;
    host.redraw();
    timers.set(e, window.setTimeout(() => (e.hidden = true), ms));
  };
  /** Shows the thought that waits, once nothing is in its way. */
  const next = () => {
    window.clearTimeout(timer);
    if (!line) return;
    const now = performance.now();
    if (now - line.since > PATIENCE) line = null;
    else if (now < popUntil || host.menu()) timer = window.setTimeout(next, 200);
    else {
      thought.replaceChildren(rich(line.h.text));
      thought.dataset.id = line.h.id;
      show(thought, thoughtMs(line.h.text));
      line = null;
    }
  };

  // ---- the Log ----
  const log = el("section", "box gui-log");
  log.hidden = true;
  log.setAttribute("aria-label", "Log");
  const head = el("div", "gui-title");
  head.append(tape("Log"));
  const well = el("div", "well");
  log.append(head, well);
  let heard: Heard[] = [];
  let events: LogEntry[] = [];
  if (host.ids) {
    const copy = el("button", "small", "Copy IDs");
    copy.type = "button";
    copy.title = "Copies the IDs of the thoughts with their texts";
    copyIds(copy, () => heard.filter((h) => h.what === "thought").reverse());
    head.append(copy);
  }
  const fill = () => {
    if (log.hidden) return;
    const rows: { day: number; n: number; row: HTMLElement }[] = [];
    const add = (o: { day: number; hour: number; n: number }, cls: string, what: (string | Node)[], id?: string) => {
      const row = el("div", `log-row ${cls}`);
      const said = el("span");
      said.append(...what);
      row.append(el("time", undefined, clock(o.hour)), said);
      if (id && host.ids) row.append(el("small", undefined, id));
      rows.push({ day: o.day, n: o.n, row });
    };
    for (const e of events) add(e, "log-event", [event(e)]);
    for (const h of heard) {
      if (h.what === "thought") add(h, "log-thought", [rich(h.text)], h.id);
      else add(h, `log-status lv-${h.level}`, [h.text, el("i", undefined, ` ${LEVELS[h.level ?? "info"].marks}`)]);
    }
    // the newest first, under its day
    rows.sort((a, b) => b.n - a.n);
    let day = NaN;
    well.replaceChildren();
    for (const r of rows) {
      if (r.day !== day) well.append(el("h4", undefined, dateOf(r.day)));
      day = r.day;
      well.append(r.row);
    }
    if (!rows.length) well.append(el("span", "count", "nothing yet"));
  };
  const open = (yes: boolean) => {
    log.hidden = !yes;
    host.shown(yes);
    fill();
    well.scrollTop = 0;
  };

  let often: Settings["thoughts"] | null = null;
  const onSettings = () => {
    const now = settings();
    if (now.thoughts === "off") {
      line = null;
      thought.hidden = true;
    }
    if (now.popups === "off") pop.hidden = true;
    if (often !== now.thoughts) host.often((often = now.thoughts));
  };
  window.addEventListener("settings", onSettings);

  return {
    box,
    log,
    toggle: () => open(!!log.hidden),
    back() {
      if (log.hidden) return false;
      open(false);
      return true;
    },
    hear(u) {
      // (the first news: the core is there, and learns how often it may speak)
      if (often === null) onSettings();
      if (u.log) events = u.log;
      if (u.heard) {
        heard = u.heard.kept;
        for (const h of u.heard.new) {
          if (h.what === "thought") line = { h, since: performance.now() };
          else if (settings().popups === "on") {
            pop.className = `status-pop lv-${h.level}`;
            pop.replaceChildren(h.text, el("small", undefined, LEVELS[h.level ?? "info"].marks));
            popUntil = performance.now() + STATUS_MS;
            show(pop, STATUS_MS);
          }
        }
        next();
      }
      if (u.log || u.heard) fill();
    },
    place() {
      const [w, h] = [box.clientWidth, box.clientHeight];
      // (where the explorer does not show: low in the middle)
      const at = host.cross();
      const inside = at && at[0] > 0 && at[1] > 0 && at[0] < w && at[1] < h;
      const [x, y] = inside ? at : [w / 2, h * 0.72];
      const put = (e: HTMLElement, left: number, top: number) => {
        if (e.hidden) return;
        const fit = (v: number, most: number) => Math.min(Math.max(4, v), Math.max(4, most - 4));
        e.style.left = `${fit(left, w - e.offsetWidth)}px`;
        e.style.top = `${fit(top, h - e.offsetHeight)}px`;
      };
      put(pop, x + 20, y - pop.offsetHeight / 2);
      // (over the cross; under the bar while something is being done)
      const bar = host.bar();
      put(thought, x - thought.offsetWidth / 2, bar ? y + 24 + bar.offsetHeight : y - 18 - thought.offsetHeight);
    },
    dispose() {
      window.removeEventListener("settings", onSettings);
      window.clearTimeout(timer);
      for (const t of timers.values()) window.clearTimeout(t);
    },
  };
}
