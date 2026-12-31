// What the explorer thinks, the statuses that change, what is discovered and the waters crossed,
// over their cross (design, PT1 to PT9 and Game UI; user, 31 Dec), and the Log that keeps them (U6, PT7). When something is said is the core's
// (core/src/game/speaking.rs); a status always comes first and a thought waits for it.
import type { Happened, Heard, LogEntry, Update } from "./api";
import { aside, type Rect, unseen } from "./edge";
import { LEVELS } from "./gameui";
import { copyIds } from "./ids";
import { clock, dateOf, metres } from "./live";
import { tape } from "./look";
import { el } from "./places";
import { settings, type Settings } from "./settings";
import { crossingBand } from "./walk";

export interface VoicesHost {
  /** The explorer's place, px of the box, also out of it; null before there is one. */
  cross(): [number, number] | null;
  /** What covers the map. */
  boxes(): Rect[];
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

/** A status rises and fades in so many ms, what has just happened too; a thought in 4 to 6
 * seconds, by its length. */
const STATUS_MS = 2600;
const NEWS_MS = 3000;
const thoughtMs = (text: string) => Math.min(6000, 4000 + 40 * text.length);
/** A thought that cannot be shown is dropped after so long, ms. */
const PATIENCE = 10000;

const STOPPED: Record<string, string> = { cliff: "by a cliff", water: "by deep water", gorge: "by a gorge", river: "by a strong river", ice: "by thin ice", edge: "at the edge of the world" };
/** An event of the walk in words. */
function event(e: LogEntry): string {
  if (e.what === "built" || e.what === "repaired") return `${e.what === "built" ? "Built a" : "Repaired the"} ${e.of ?? ""} cairn`;
  if (e.what === "crossing") return `Crossed a ${e.of ?? ""}, ${e.m < 10 ? e.m.toFixed(1) : Math.round(e.m)} m wide`;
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
  const news = el("div", "news-pop");
  for (const e of [thought, pop, news]) {
    e.hidden = true;
    e.setAttribute("role", "status");
  }
  /** Points at the explorer, when they do not show. */
  const arrow = el("div", "out-arrow");
  arrow.hidden = true;
  arrow.innerHTML = '<svg viewBox="-12 -12 24 24" aria-hidden="true"><path d="M-7 -8L9 0L-7 8L-3 0Z"/></svg>';
  box.append(thought, pop, news, arrow);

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
    timers.set(e, window.setTimeout(() => {
      e.hidden = true;
      place();
    }, ms));
  };
  /** What happened and waits: the discoveries together, the last crossing. */
  let found = 0;
  let wade: Extract<Happened, { what: "crossing" }> | null = null;
  let newsUntil = 0;
  let newsTimer = 0;
  const tell = () => {
    window.clearTimeout(newsTimer);
    if (!found && !wade) return;
    const left = newsUntil - performance.now();
    if (left > 0) {
      newsTimer = window.setTimeout(tell, left);
      return;
    }
    if (found) {
      news.style.color = "";
      news.dataset.what = "found";
      news.replaceChildren(`Discovery! ×${found}`);
      found = 0;
    } else if (wade) {
      const [name, colour] = crossingBand(wade);
      // (lighter than on the way, to be read on its dark edge)
      news.style.color = `color-mix(in srgb, ${colour} 60%, #fff)`;
      news.dataset.what = "crossing";
      news.replaceChildren(wade.of === "river" ? "River crossing " : "Stream crossing ", el("small", undefined, `${name}, ${Math.max(1, Math.round(wade.minutes))} min`));
      wade = null;
    }
    newsUntil = performance.now() + NEWS_MS;
    popUntil = Math.max(popUntil, newsUntil);
    show(news, NEWS_MS);
    if (found || wade) newsTimer = window.setTimeout(tell, NEWS_MS);
  };
  /** Shows the thought that waits, once nothing is in its way. */
  const next = () => {
    window.clearTimeout(timer);
    if (!line) return;
    const now = performance.now();
    if (now - line.since > PATIENCE) line = null;
    else if (now < popUntil || host.menu()) timer = window.setTimeout(next, 200);
    else {
      thought.textContent = line.h.text;
      thought.dataset.id = line.h.id;
      show(thought, thoughtMs(line.h.text));
      line = null;
    }
  };

  /** Puts what is said beside the explorer, or at the border on the way to them. */
  const place = () => {
    const [w, h] = [box.clientWidth, box.clientHeight];
    const bar = host.bar();
    const said = [news, pop, thought].filter((e) => !e.hidden);
    arrow.hidden = true;
    if (!said.length && !bar) return;
    const cross = host.cross();
    // (before there is one: low in the middle)
    const [x, y] = cross ?? [w / 2, h * 0.72];
    const fit = (v: number, most: number) => Math.min(Math.max(4, v), Math.max(4, most - 4));
    const put = (e: HTMLElement, left: number, top: number) => {
      if (e === bar) {
        e.style.transform = `translate(${left}px, ${top}px)`;
        return;
      }
      e.style.left = `${left}px`;
      e.style.top = `${top}px`;
    };
    const boxes = host.boxes();
    if (cross && unseen(cross, [w, h], boxes)) {
      const all = bar ? [...said, bar] : said;
      const wide = Math.max(...all.map((e) => e.offsetWidth));
      const high = all.reduce((t, e) => t + e.offsetHeight + 4, -4);
      const p = aside(cross, [wide, high], [w, h], boxes);
      let top = p.at[1];
      for (const e of all) {
        put(e, p.at[0] + (wide - e.offsetWidth) / 2, top);
        top += e.offsetHeight + 4;
      }
      arrow.hidden = false;
      arrow.style.color = settings().cross;
      arrow.style.transform = `translate(${p.arrow[0]}px, ${p.arrow[1]}px) rotate(${p.turn}rad)`;
      return;
    }
    const near = (e: HTMLElement, left: number, top: number) => put(e, fit(left, w - e.offsetWidth), fit(top, h - e.offsetHeight));
    if (bar) near(bar, x - bar.offsetWidth / 2, y + 18);
    if (!pop.hidden) near(pop, x + 20, y - pop.offsetHeight / 2);
    // (over the cross; a thought goes under the bar while something is being done)
    if (!news.hidden) near(news, x - news.offsetWidth / 2, y - 18 - news.offsetHeight);
    if (!thought.hidden) near(thought, x - thought.offsetWidth / 2, bar ? y + 24 + bar.offsetHeight : y - 18 - thought.offsetHeight);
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
      if (h.what === "thought") add(h, "log-thought", [h.text], h.id);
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
    if (now.popups === "off") pop.hidden = news.hidden = true;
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
      if (u.happened && settings().popups === "on") {
        for (const h of u.happened) {
          if (h.what === "found") found += h.n;
          else wade = h;
        }
        tell();
      }
      if (u.heard) {
        heard = u.heard.kept;
        for (const h of u.heard.new) {
          if (h.what === "thought") line = { h, since: performance.now() };
          else if (settings().popups === "on") {
            pop.className = `status-pop lv-${h.level}`;
            pop.replaceChildren(h.text, el("small", undefined, LEVELS[h.level ?? "info"].marks));
            popUntil = Math.max(popUntil, performance.now() + STATUS_MS);
            show(pop, STATUS_MS);
          }
        }
        next();
      }
      if (u.log || u.heard) fill();
    },
    place,
    dispose() {
      window.removeEventListener("settings", onSettings);
      window.clearTimeout(timer);
      window.clearTimeout(newsTimer);
      for (const t of timers.values()) window.clearTimeout(t);
    },
  };
}
