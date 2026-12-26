// Moving by clicking on the map (design, Movement; user, 24 Dec, TRANSMISSION 545): each click
// adds a point, the core finds the way between them (core/src/walk.rs), Move or Enter starts the
// walk, Esc takes the last point back or stops. While the explorer walks, the clock runs, the
// ground is looked at again every so many metres and the way is worked out again with what was
// learnt. Where the line is hard to hold the feet slide off it (core/src/drift.rs): the line
// drawn stays the one aimed for, the explorer ends elsewhere. Here: the line on the map, the Route box with its profile, the walk itself and the
// line that fades behind.
import { api, type Astray, type Ford, type PathLine, type Paths, type Slide, type TestState, type Way, type WayPoint, type Worn } from "./api";
import { clock, dateOf, metres } from "./live";
import { tape } from "./look";
import { el } from "./places";

export interface WalkHost {
  state(): TestState | null;
  /** What the explorer knows of each cell, or null when the whole map is shown. */
  known(): Uint8Array | null;
  /** The explorer a little farther on their way. */
  move(s: TestState): void;
  /** Looks round from where the explorer stands; done once the map shows it. */
  look(): Promise<void>;
  /** Another day, or another place, at once. */
  pass(s: TestState): void;
  redraw(): void;
  /** Called when a walk starts and when it ends. */
  walking(on: boolean): void;
}
type At = (x: number, y: number) => [number, number];

export interface Walker {
  /** The Route box, for the game's interface; the sandbox's own keys: the speed and the rig. */
  readonly box: HTMLElement;
  readonly tools: HTMLElement;
  add(x: number, y: number): void;
  /** Starts the walk, or stops it. */
  go(): void;
  /** Esc: stops, or takes the last point back; false when there was nothing to undo. */
  back(): boolean;
  /** The explorer was put elsewhere, or the date, the hour or the map shown changed. */
  changed(before: TestState | null): void;
  /** `lit`: how much the page brightens these marks (at night), taken off the colours here. */
  draw(g: CanvasRenderingContext2D, at: At, lit: number): void;
  /** The paths worn so far; others in their place; what the ground of a point remembers. */
  paths(): Paths;
  wear(paths: Paths): void;
  crossings(x: number, y: number): string;
  /** The skill and the gear of a scenario; nothing walked nor drawn before it. */
  equip(skill: number, rig: boolean, lamp: boolean): void;
  dispose(): void;
}

/** How hard a stretch is: its name and colour (quiet: user, 24 Dec; blue stays the colour of the route). */
const BANDS = [
  ["easy", "#7fa9cf"],
  ["moderate", "#dcc673"],
  ["hard", "#d39256"],
  ["very hard", "#c25f68"],
] as const;
const STOPS: Record<string, string> = { cliff: "A cliff is in the way", water: "Deep water is in the way", gorge: "A gorge without banks is in the way", river: "A river too strong to wade is in the way", ice: "Ice too thin to walk on is in the way" };
/** Times the game's own pace; the walk starts at the second (user, 26 Dec: the pace alone is slow
 * to test). */
const SPEEDS = [1, 3, 10, 60];
/** Paths as topographic maps draw them: width and dashes by level, px, the best one unbroken. */
const PATHS: [number, number[]][] = [
  [1, [1.5, 4]],
  [1.2, [5, 4]],
  [1.5, [11, 3.5]],
  [1.6, []],
];
const PATH_INK = "#3a2f29";
/** Days the walk is done again at a time (sandbox). */
const TIMES = 10;
const NO_WEAR = { short: (r: Record<string, number>) => `too short to wear a path (at least ${r.trip_least} m in one go)`, winding: () => "too winding to wear a path", ground: () => "no path forms there (rock, stones, snow, water, or walked already today)" };
/** Points drawn between two of the core's, so the line bends smoothly. */
const FINE = 4;
/** While the core answers, the explorer goes on this far at least, m: ground always in sight. At a
 * faster pace, as far as they go in `ANSWER` seconds over ground seen, so they never stand waiting. */
const AHEAD = 40;
const ANSWER = 1.2;
const TRAIL_KM = 0.006;

/** "1 h 05" or "12 min". */
const lasting = (h: number) => {
  const m = Math.max(1, Math.round(h * 60));
  return m < 60 ? `${m} min` : `${Math.floor(m / 60)} h ${String(m % 60).padStart(2, "0")}`;
};
const absolute = (s: TestState) => s.day * 24 + s.hour;

/** A point of the way as it is walked: the causes of its effort by name. */
type Step = Omit<WayPoint, "why"> & { why?: string[] };
type Route = Omit<Way, "points" | "causes"> & { points: Step[] };

/** The way with points in between, on a smooth curve through the core's own. */
function fine(w: Way): Route {
  const p = w.points;
  const out: Step[] = [{ ...p[0], why: undefined }];
  for (let i = 1; i < p.length; i++) {
    const [a, b, c, d] = [p[Math.max(0, i - 2)], p[i - 1], p[i], p[Math.min(p.length - 1, i + 1)]];
    for (let q = 1; q <= FINE; q++) {
      const t = q / FINE;
      const curve = (k: "x" | "y") => b[k] + 0.5 * t * (c[k] - a[k] + t * (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k] + t * (3 * (b[k] - c[k]) + d[k] - a[k])));
      const mid = (k: "z" | "m" | "hours" | "effort") => b[k] + (c[k] - b[k]) * t;
      out.push({ x: curve("x"), y: curve("y"), z: mid("z"), m: mid("m"), hours: mid("hours"), effort: mid("effort"), ford: q === FINE ? c.ford : null, known: c.known, why: c.why?.map((v) => w.causes[v]) });
    }
  }
  return { ...w, points: out, ends: w.ends.map((e) => e * FINE) };
}

export function walker(rules: Record<string, number>, names: string[], square: TestState, host: WalkHost): Walker {
  // ---- the parts of the page ----
  const box = el("section", "box gui-route");
  box.hidden = true;
  const head = el("div", "gui-title");
  head.append(tape("Route"));
  const well = el("div", "well");
  const facts = el("div", "route-facts");
  const chart = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  chart.setAttribute("viewBox", "0 0 400 56");
  chart.setAttribute("preserveAspectRatio", "none");
  chart.setAttribute("role", "img");
  const foot = el("div", "route-foot");
  const note = el("span", "route-note");
  note.setAttribute("role", "status");
  const key = el("span", "route-key");
  for (const [name, colour] of BANDS) {
    const i = el("i");
    i.style.background = colour;
    key.append(i, name);
  }
  const line = el("button", "small", "Straight");
  line.type = "button";
  line.title = "Straight to each point, without looking for an easier way";
  line.addEventListener("click", () => {
    straight = !straight;
    line.setAttribute("aria-pressed", String(straight));
    plan();
  });
  line.setAttribute("aria-pressed", "false");
  foot.append(key, line);
  // why the way is tiring, one line a difficulty
  const reasons = el("div", "route-why");
  well.append(facts, chart, reasons, note, foot);
  box.append(head, well);

  const tools = el("div", "live-tools");
  const keys = el("div", "live-weather live-walk");
  keys.setAttribute("role", "group");
  keys.setAttribute("aria-label", "Walking, sandbox only");
  keys.append(el("span", "live-name", "Walk"));
  const speeds = SPEEDS.map((v) => {
    const b = el("button", "small", `×${v}`);
    b.type = "button";
    b.dataset.speed = String(v);
    b.title = v === 1 ? "The game's own pace" : `${v} times the game's pace`;
    b.addEventListener("click", () => {
      speed = v;
      pressed();
    });
    keys.append(b);
    return [b, v] as const;
  });
  const rigBtn = el("button", "small", "Rig");
  rigBtn.type = "button";
  rigBtn.title = `With the rig ${rules.speed_rig} km/h on easy ground, without it ${rules.speed_free}`;
  rigBtn.addEventListener("click", () => {
    rig = !rig;
    pressed();
    plan();
  });
  const lampBtn = el("button", "small", "Lamp");
  lampBtn.type = "button";
  lampBtn.title = "Headlamp: at night the walk keeps more of its speed";
  lampBtn.addEventListener("click", () => {
    lamp = !lamp;
    pressed();
    plan();
  });
  const againBtn = el("button", "small", `Again ×${TIMES}`);
  againBtn.type = "button";
  againBtn.dataset.again = "";
  againBtn.title = `Walks the last walk again on each of the next ${TIMES} days, to watch a path form`;
  againBtn.addEventListener("click", () => void again10());
  keys.append(rigBtn, lampBtn, againBtn);
  // the skill, and why the walk slides off its line (sandbox only: the game never says it)
  const hike = el("label", "live-row");
  hike.title = "The Hiking skill: how well the explorer holds their line, and how soon they notice they lost it";
  const hikeAt = el("span", "live-value", "0");
  const hikeIn = el("input");
  hikeIn.type = "range";
  hikeIn.id = "hiking";
  [hikeIn.min, hikeIn.max, hikeIn.step, hikeIn.value] = ["0", "100", "5", "0"];
  hikeIn.addEventListener("input", () => {
    skill = Number(hikeIn.value);
    hikeAt.textContent = hikeIn.value;
    if (on) plan();
  });
  hike.append(el("span", "live-name", "Hiking"), hikeAt, hikeIn);
  const slides = el("p", "count live-drift");
  slides.hidden = true;
  tools.append(keys, hike, slides);

  // ---- the state ----
  let speed = SPEEDS[1];
  let rig = true;
  let lamp = true;
  let straight = false;
  let skill = 0;
  let points: [number, number][] = [];
  let way: Route | null = null;
  /** Where the leg being walked began. */
  let origin: [number, number] | null = null;
  let said = "";
  let disposed = false;
  let trail: ([number, number, number] | null)[] = [];
  // the paths worn, their lines on the day shown; the trip being walked, then the last one
  let worn: Paths = [];
  let lines: PathLine[] = [];
  let shownDay = 0;
  let course: [number, number][] = [];
  let trip: { at: [number, number]; to: [number, number][]; hour: number } | null = null;
  // the walk: metres along the way, where to look round next
  let on = false;
  let frame = 0;
  let last = 0;
  let gone = 0;
  let next = 0;
  /** While the core is asked: the place on the way where its answer begins. */
  let join: number | null = null;
  /** The points, the rig or the straight line changed during the walk. */
  let dirty = false;
  /** How the walk slides off its line: from `at` on the way, `off` km there. */
  let slip: { at: number; off: [number, number]; slide: Slide } | null = null;
  /** The walk so far: when and where it began, its metres, the straight lines behind it since the
   * explorer last knew where they were, the start of the one being walked, the trail before it. */
  let walk: { began: Astray["began"]; metres: number; done: number; leg: [number, number]; own: [number, number][] } | null = null;
  /** The line aimed for, once the feet are not on it any more; `from`: metres walked by then. */
  let aimed: { points: Step[]; from: number; to: [number, number] } | null = null;

  /** How far the feet are from where the explorer believes they are, km, on the way at `m`. */
  const offAt = (m: number): [number, number] => {
    if (!slip) return [0, 0];
    const t = Math.min(slip.slide.span, Math.max(0, m - slip.at));
    return [slip.off[0] + slip.slide.per[0] * t, slip.off[1] + slip.slide.per[1] * t];
  };
  const wide = ([x, y]: [number, number]) => 1000 * Math.hypot(x, y);
  const tellSlide = () => {
    const s = slip?.slide;
    slides.hidden = !s;
    if (!s) return;
    const share = (v: number) => `${v < 0.095 ? Number((100 * v).toFixed(1)) : Math.round(100 * v)} %`;
    const why = [s.causes.map(([n, v]) => `${n} ${share(v)}`), s.cuts.map(([n, v]) => `${n} ×${Number(v.toFixed(2))}`)].filter((l) => l.length).map((l) => l.join(", ")).join("; ");
    slides.textContent = s.sure ? "Drift: none, on the explorer's own line" : s.share > 0 ? `Drift: ${share(s.share)} of the distance (${why})` : `Drift: none here (${why})`;
  };

  const pressed = () => {
    for (const [b, v] of speeds) b.setAttribute("aria-pressed", String(v === speed));
    rigBtn.setAttribute("aria-pressed", String(rig));
    lampBtn.setAttribute("aria-pressed", String(lamp));
    againBtn.disabled = on || !trip;
  };
  pressed();

  const band = (a: Step, b: Step) => {
    const e = (b.effort - a.effort) / Math.max(0.01, b.m - a.m);
    return e >= rules.severe_from ? 3 : e >= rules.hard_from ? 2 : e >= rules.moderate_from ? 1 : 0;
  };

  /** The band of a crossing: even steps of its difficulty. */
  const wading = (f: Ford) => Math.min(3, Math.floor(4 * f.difficulty));

  // ---- the question to the core: one at a time, the last one counts ----
  let busy = false;
  let moment = 0;
  let again = false;
  const question = async (at: [number, number], from: [number, number], to: [number, number][], heading?: [number, number], later = 0, astray?: Astray): Promise<Route> => {
    const g = api();
    const s = host.state();
    if (!g || !s) throw new Error("the way needs the game window");
    return fine(await g.testWay({ at, from, to, rig, straight, heading, day: s.day, hour: (s.hour + later) % 24, weather: s.weather, lamp, paths: worn, astray }, host.known()));
  };
  const ask = async (): Promise<Route | null> => {
    const s = host.state();
    if (!s || !points.length) return null;
    const at: [number, number] = [s.x, s.y];
    origin ??= at;
    return question(at, origin, points);
  };
  // ---- the paths ----
  /** Questions about the paths go one after the other: each starts from the answer before. */
  let queue: Promise<unknown> = Promise.resolve();
  let waiting = 0;
  /** Counts the times other paths were put in place: an answer about the old ones is dropped. */
  let epoch = 0;
  const learn = (question: () => Promise<Worn> | null | undefined): Promise<Worn | null> => {
    waiting++;
    box.ariaBusy = "true";
    const turn = epoch;
    const run = async (): Promise<Worn | null> => {
      try {
        const w = turn === epoch && !disposed ? await question() : null;
        if (!w || disposed || turn !== epoch) return null;
        [worn, lines, shownDay] = [w.paths, w.lines, w.day];
        host.redraw();
        return w;
      } catch (e) {
        said = e instanceof Error ? e.message : String(e);
        return null;
      } finally {
        waiting--;
        if (!waiting && !busy) box.ariaBusy = "false";
        show();
      }
    };
    const answer = queue.then(run);
    queue = answer;
    return answer;
  };
  /** The same paths on another day (the day the hand rests on, while it moves). */
  const age = () => {
    if (!worn.length && !waiting) return;
    void learn(() => {
      const day = host.state()?.day;
      return worn.length && day !== undefined && day !== shownDay ? api()?.testTrip({ paths: worn, day, line: [] }) : null;
    });
  };
  /** Where the walk ended: here, unless the explorer was put elsewhere. */
  const feet = (s: TestState): [number, number] => {
    const e = course[course.length - 1];
    return e && Math.hypot(e[0] - s.x, e[1] - s.y) > 0.1 ? e : [s.x, s.y];
  };
  /** The trip just walked leaves its mark. */
  const leave = async () => {
    const s = host.state();
    const line = course;
    if (!s || line.length < 2) return;
    line.push(feet(s));
    course = [];
    await learn(() => api()?.testTrip({ paths: worn, day: s.day, line }));
  };
  const again10 = async () => {
    const s = host.state();
    if (!s || !trip || on || busy || waiting) return;
    said = `Walking it ${TIMES} more times…`;
    show();
    const t = trip;
    const w = await learn(() => api()?.testAgain({ at: t.at, from: t.at, to: t.to, rig, straight, day: s.day, hour: t.hour, weather: s.weather, lamp, paths: worn, times: TIMES }, host.known()));
    if (!w) return;
    // the best level along the line walked
    const best = Math.max(0, ...lines.map((l) => l.level));
    said = `Walked ${w.counted} more times, to ${dateOf(w.day)}: ${w.counted === 0 && w.why ? NO_WEAR[w.why](rules) : best ? `a ${names[best - 1]} shows` : "nothing shows yet"}`;
    host.pass({ ...s, day: w.day });
    show();
  };

  const plan = () => {
    if (on) {
      dirty = true;
      next = gone;
      return;
    }
    if (busy) {
      again = true;
      return;
    }
    busy = true;
    box.ariaBusy = "true";
    void (async () => {
      try {
        do {
          again = false;
          const w = await ask();
          if (disposed || on) break;
          way = w;
        } while (again);
      } catch (e) {
        said = e instanceof Error ? e.message : String(e);
      } finally {
        busy = false;
        if (!waiting) box.ariaBusy = "false";
        show();
        host.redraw();
      }
    })();
  };

  // ---- the Route box ----
  const show = () => {
    const s = host.state();
    box.hidden = !points.length && !said;
    note.textContent = said;
    note.hidden = !said;
    const w = way;
    if (!w || !s || w.points.length < 2) {
      facts.replaceChildren(points.length ? (w?.stop ? `${STOPS[w.stop]}: no way from here` : "Looking for a way…") : "");
      facts.hidden = !points.length;
      reasons.replaceChildren();
      chart.style.display = foot.style.display = "none";
      return;
    }
    facts.hidden = false;
    chart.style.display = foot.style.display = "";
    const p = w.points;
    const end = p[p.length - 1];
    const here = on ? spot(gone) : p[0];
    const [m, h, e] = [end.m - here.m, end.hours - here.hours, end.effort - here.effort];
    const there = s.hour + h;
    let [up, down] = [0, 0];
    for (let i = 1; i < p.length; i++) {
      if (p[i].m <= here.m) continue;
      const d = p[i].z - (p[i - 1].m < here.m ? here.z : p[i - 1].z);
      if (d > 0) up += d;
      else down -= d;
    }
    const days = Math.floor(there / 24);
    const fords = p.flatMap((q) => (q.ford && q.m > here.m ? [q.ford] : []));
    const cells: [string, string][] = [
      ["length", metres(m)],
      ["time", lasting(h)],
      ["there at", `${clock(there)}${days ? ` +${days} d` : ""}`],
      ["up", `${Math.round(up)} m`],
      ["down", `${Math.round(down)} m`],
      ["effort", `×${(e / Math.max(1, m)).toFixed(1)}`],
    ];
    if (fords.length) cells.push(["fords", `${fords.length} · ${Math.round(fords.reduce((t, f) => t + f.minutes, 0))} min`]);
    facts.replaceChildren(
      ...cells.map(([a, b]) => {
        const c = el("div");
        c.append(el("small", undefined, a), el("span", undefined, b));
        if (a === "effort") c.title = `How tiring each metre is: ×1 on easy flat ground, moderate from ×${rules.moderate_from}, hard from ×${rules.hard_from}, very hard from ×${rules.severe_from}`;
        if (a === "fords") c.title = fords.map((f) => `${f.width.toFixed(1)} m wide, ${Math.round(100 * f.depth)} cm deep, ${f.current.toFixed(1)} m/s: ${BANDS[wading(f)][0]}, ${Math.round(f.minutes)} min`).join("\n");
        return c;
      }),
    );
    // the metres left of each difficulty, and their two main causes
    const tiring = BANDS.map(() => ({ m: 0, by: new Map<string, number>() }));
    for (let i = 1; i < p.length; i++) {
      if (p[i].m <= here.m || !p[i].known) continue;
      const b = tiring[band(p[i - 1], p[i])];
      const far = p[i].m - Math.max(here.m, p[i - 1].m);
      b.m += far;
      for (const [q, c] of (p[i].why ?? []).entries()) b.by.set(c, (b.by.get(c) ?? 0) + far / (q + 1));
    }
    reasons.replaceChildren(
      ...[3, 2, 1].flatMap((k) => {
        const { m, by } = tiring[k];
        const why = [...by].sort((a, b) => b[1] - a[1]).slice(0, 2).map(([c]) => ({ ford: "a stream to wade", snow: "deep snow" })[c] ?? c);
        if (m < 5 || !why.length) return [];
        const row = el("div");
        const dot = el("i");
        dot.style.background = BANDS[k][1];
        row.append(dot, `${BANDS[k][0]}, ${metres(m)}: ${why.join(", ")}`);
        return [row];
      }),
    );
    const unknown = p.reduce((t, q, i) => t + (i && !q.known ? q.m - p[i - 1].m : 0), 0);
    const lost = on && aimed;
    if (!said && w.stop && !lost) note.textContent = `${STOPS[w.stop]}: the walk ends there`;
    else if (!said && unknown > 1) note.textContent = `${metres(unknown)} never seen: counted as average ground`;
    note.hidden = !note.textContent;
    // the profile, coloured by difficulty; ground never seen is left open
    const [lo, hi] = p.reduce(([a, b], q) => [Math.min(a, q.z), Math.max(b, q.z)], [Infinity, -Infinity]);
    const tall = Math.max(hi - lo, 60);
    const X = (v: Step) => ((400 * v.m) / end.m).toFixed(1);
    const Y = (v: Step) => (50 - (44 * (v.z - lo)) / tall).toFixed(1);
    let html = "";
    for (let i = 1; i < p.length; ) {
      const [b, k] = [band(p[i - 1], p[i]), p[i].known];
      let line = `${X(p[i - 1])} ${Y(p[i - 1])}`;
      const from = X(p[i - 1]);
      for (; i < p.length && band(p[i - 1], p[i]) === b && p[i].known === k; i++) line += ` L${X(p[i])} ${Y(p[i])}`;
      const to = X(p[i - 1]);
      if (k) html += `<path d="M${line} L${to} 56 L${from} 56Z" fill="${BANDS[b][1]}" opacity=".38"/>`;
      html += `<path d="M${line}" fill="none" stroke="${k ? BANDS[b][1] : "#a9b09c"}" stroke-width="2" ${k ? "" : 'stroke-dasharray="4 4"'} vector-effect="non-scaling-stroke"/>`;
    }
    if (on) html += `<path d="M${X(here)} 0V56" stroke="#f7f4ea" stroke-width="1.5" vector-effect="non-scaling-stroke"/>`;
    chart.innerHTML = html;
    chart.setAttribute("aria-label", `Profile from ${Math.round(p[0].z)} to ${Math.round(end.z)} m, highest ${Math.round(hi)} m`);
  };

  // ---- the walk ----
  /** The number of the first point at or past a distance (or a time) along the way. */
  const past = (k: "m" | "hours", v: number) => {
    const p = (way as Route).points;
    let [a, b] = [1, p.length - 1];
    while (a < b) {
      const c = (a + b) >> 1;
      if (p[c][k] < v) a = c + 1;
      else b = c;
    }
    return a;
  };
  const spot = (v: number, k: "m" | "hours" = "m"): Step => {
    const p = (way as Route).points;
    const i = past(k, v);
    const [a, b] = [p[i - 1], p[i]];
    const t = Math.min(1, Math.max(0, (v - a[k]) / Math.max(1e-9, b[k] - a[k])));
    const mid = (c: "x" | "y" | "z" | "m" | "hours" | "effort") => a[c] + (b[c] - a[c]) * t;
    return { x: mid("x"), y: mid("y"), z: mid("z"), m: mid("m"), hours: mid("hours"), effort: mid("effort"), ford: null, known: b.known, why: b.why };
  };
  const mark = (s: TestState) => {
    const e = trail[trail.length - 1];
    if (!e || Math.hypot(s.x - e[0], s.y - e[1]) >= TRAIL_KM) {
      trail.push([s.x, s.y, absolute(s)]);
      course.push([s.x, s.y]);
    }
    const old = absolute(s) - rules.trail_hours;
    const keep = trail.findIndex((q) => q && q[2] >= old);
    if (keep > 200) trail = trail.slice(keep);
  };
  /** Looks round, then goes on with the way as it is known now. The new way begins a few steps
   * ahead on the one being walked, so the explorer never turns on their heels. */
  const look = async () => {
    if (!way) return;
    const [old, legEnd] = [way, way.ends.length ? way.points[way.ends[0]].m : way.points[way.points.length - 1].m];
    const pace = (rules.game_speed * speed * ANSWER * 1000 * (rig ? rules.speed_rig : rules.speed_free)) / 3600;
    join = Math.min(gone + Math.max(AHEAD, Math.min(pace, way.sure - gone)), legEnd);
    // so near a point, it is the leg after it that is looked for
    const after = way.ends.length > 0 && join >= legEnd;
    const [there, before] = [spot(join), spot(Math.max(0, join - 5))];
    try {
      await host.look();
      const to = after ? points.slice(1) : [...points];
      if (on && walk && to.length && !(join >= legEnd && !after)) {
        dirty = false;
        const at: [number, number] = [there.x, there.y];
        const off = offAt(there.m);
        // (so near a point, the leg after it counts already)
        const [leg, done] = after ? [points[0], walk.done + 1000 * Math.hypot(points[0][0] - walk.leg[0], points[0][1] - walk.leg[1])] : [walk.leg, walk.done];
        const astray: Astray = { skill, began: walk.began, off, walked: walk.metres + there.m - gone, long: done + 1000 * Math.hypot(to[0][0] - leg[0], to[0][1] - leg[1]), trail: skill >= rules.drift_own_skill ? walk.own : [] };
        const w = await question(at, after ? at : (origin ?? at), to, [there.x - before.x, there.y - before.y], there.hours - spot(gone).hours, astray);
        if (!on || disposed || way !== old) return;
        const here = spot(gone);
        const kept = [here, ...old.points.filter((q) => q.m > here.m + 0.01 && q.m < there.m - 0.01), there];
        const less = (q: Step, o: Step, more?: Step): Step => ({ ...q, m: q.m - o.m + (more?.m ?? 0), hours: q.hours - o.hours + (more?.hours ?? 0), effort: q.effort - o.effort + (more?.effort ?? 0) });
        // (what was not seen when the way was drawn is at one's feet now: at its true height)
        const z = w.points[0].z;
        const first = kept.map((q) => less(q.known ? q : { ...q, z, known: true }, here));
        const tail = first[first.length - 1];
        way = { ...w, points: [...first, ...w.points.slice(1).map((q) => less(q, w.points[0], tail))], ends: [...(after ? [first.length - 1] : []), ...w.ends.map((e) => e + first.length - 1)], sure: tail.m + w.sure };
        gone = 0;
        if (w.slide) {
          slip = { at: tail.m, off, slide: w.slide };
          const lost = w.slide.share > 0 || wide(off) > 5;
          // the line drawn stays the one aimed for, until the feet are back on it
          if (!lost) aimed = null;
          else aimed ??= { points: old.points, from: here.m - walk.metres, to: points[points.length - 1] };
          if (w.slide.sure && !lost) [walk.done, walk.leg] = [0, at];
          tellSlide();
        }
      }
      // (the whole map shown: nothing new can be learnt, the way stays while the line is easy to hold)
      const far = host.known() ? Math.min(rules.look_again, Math.max(AHEAD, way.sure - gone)) : Math.max(rules.look_again, slip?.slide.calm ?? 0);
      next = dirty ? gone : gone + far;
    } catch (e) {
      said = e instanceof Error ? e.message : String(e);
      stop();
    } finally {
      join = null;
      show();
    }
  };
  const tick = (t: number) => {
    if (!on) return;
    frame = requestAnimationFrame(tick);
    const s = host.state();
    if (!s || !way || t - last < 24) return;
    const p = way.points;
    const end = p[p.length - 1];
    const real = Math.min(200, t - last) / 3_600_000;
    last = t;
    const here = spot(gone);
    let to = spot(here.hours + real * rules.game_speed * speed, "hours");
    if (join !== null && to.m > join) to = spot(join);
    if (to.m <= here.m && end.m > here.m) return;
    const hour = s.hour + to.hours - here.hours;
    const at: TestState = { ...s, x: to.x, y: to.y, hour: hour % 24, day: hour >= 24 ? (s.day % 365) + 1 : s.day };
    if (walk) walk.metres += to.m - here.m;
    gone = to.m;
    // a point reached: the next leg begins there
    while (join === null && way.ends.length && gone >= p[way.ends[0]].m - 0.01) {
      const end = p[way.ends.shift() as number];
      origin = [end.x, end.y];
      trip?.to.push(origin);
      const goal = points.shift() as [number, number];
      if (walk) [walk.done, walk.leg] = [walk.done + 1000 * Math.hypot(goal[0] - walk.leg[0], goal[1] - walk.leg[1]), goal];
    }
    host.move(at);
    mark(at);
    const off = wide(offAt(gone));
    if (join === null && gone >= end.m - 0.01) {
      const why = way.stop;
      if (why) said = STOPS[why] + (off >= rules.drift_told ? `, ${metres(off)} off the line` : "");
      else if (off >= rules.drift_told) said = `${metres(off)} off the point aimed for`;
      else aimed = null;
      points = [];
      way = null;
      stop();
      return;
    }
    const { notice = null } = slip?.slide ?? {};
    if (join === null && notice !== null && slip && gone >= slip.at + notice) {
      said = `${metres(off)} off the line, noticed on the way`;
      stop();
      return;
    }
    if (join === null && gone >= next) void look();
    show();
  };
  const start = () => {
    if (on || !way || way.points.length < 2) return;
    said = "";
    on = true;
    gone = 0;
    next = 0;
    join = null;
    dirty = false;
    const s = host.state() as TestState;
    walk = { began: [s.x, s.y, s.day, s.hour], metres: 0, done: 0, leg: [s.x, s.y], own: trail.flatMap((q): [number, number][] => (q ? [[q[0], q[1]]] : [])) };
    [slip, aimed] = [null, null];
    tellSlide();
    trail.push(null, [s.x, s.y, absolute(s)]);
    course = [[s.x, s.y]];
    trip = { at: [s.x, s.y], to: [], hour: s.hour };
    pressed();
    last = performance.now();
    frame = requestAnimationFrame(tick);
    host.walking(true);
    show();
  };
  const stop = () => {
    if (!on) return;
    on = false;
    cancelAnimationFrame(frame);
    host.walking(false);
    // what is left of the way starts from here
    slip = walk = null;
    origin = null;
    way = null;
    const s = host.state();
    const end = trip?.to[trip.to.length - 1];
    if (s && trip) {
      const at = feet(s);
      if (!end || Math.hypot(end[0] - at[0], end[1] - at[1]) > 0.005) trip.to.push(at);
    }
    pressed();
    void Promise.all([host.look(), leave()]).finally(() => {
      if (points.length) plan();
      else show();
      host.redraw();
    });
    show();
    host.redraw();
  };

  return {
    box,
    tools,
    add(x, y) {
      said = "";
      if (!on) aimed = null;
      points.push([x, y]);
      plan();
      show();
      host.redraw();
    },
    go() {
      if (on) stop();
      else if (points.length) start();
      else {
        said = "Click on the map to draw a way";
        show();
      }
    },
    equip(level, withRig, withLamp) {
      if (on) stop();
      [skill, rig, lamp] = [level, withRig, withLamp];
      hikeIn.value = hikeAt.textContent = String(level);
      [points, trail, way, aimed, said, trip] = [[], [], null, null, "", null];
      pressed();
      show();
    },
    back() {
      if (on) stop();
      else if (points.length) {
        points.pop();
        way = null;
        if (points.length) plan();
        else origin = null;
        show();
        host.redraw();
      } else if (said || aimed) {
        said = "";
        aimed = null;
        show();
        host.redraw();
      } else return false;
      return true;
    },
    changed(before) {
      const s = host.state();
      if (!s) return;
      if (s.day !== shownDay) age();
      const moved = !before || before.x !== s.x || before.y !== s.y;
      if (moved) {
        if (on) stop();
        origin = null;
        aimed = null;
        trail.push(null);
      }
      if (moved || before === s) plan();
      else if (points.length && (before.day !== s.day || before.hour !== s.hour || before.weather !== s.weather)) {
        // another moment: other snow, ice, rivers and light (asked once the hand rests)
        window.clearTimeout(moment);
        moment = window.setTimeout(plan, 250);
      }
      show();
    },
    draw(g, at, lit) {
      const ink = (c: string) => (lit === 1 ? c : `rgb(${[1, 3, 5].map((i) => Math.round(parseInt(c.slice(i, i + 2), 16) / lit)).join(" ")})`);
      const s = host.state();
      if (!s) return;
      g.save();
      g.lineCap = g.lineJoin = "round";
      // the paths, paler as they grow over
      const [near, km] = [at(0, 0), at(1, 0)];
      const size = Math.min(1.5, Math.max(0.55, (km[0] - near[0]) / 800));
      g.strokeStyle = ink(PATH_INK);
      for (const l of lines) {
        const [wide, dash] = PATHS[l.level - 1] ?? PATHS[0];
        g.globalAlpha = 1 - 0.6 * l.pale;
        g.lineWidth = wide * size;
        g.setLineDash(dash.map((d) => d * size));
        g.beginPath();
        l.points.forEach((q, i) => (i ? g.lineTo(...at(...q)) : g.moveTo(...at(...q))));
        g.stroke();
      }
      g.setLineDash([]);
      g.globalAlpha = 1;
      // the line behind the explorer: dots that fade with the hours
      const now = absolute(s);
      let run = 0;
      let prev: [number, number] | null = null;
      for (const q of trail) {
        if (!q) {
          prev = null;
          continue;
        }
        const c = at(q[0], q[1]);
        const left = 1 - (now - q[2]) / rules.trail_hours;
        if (prev && left > 0 && left <= 1) {
          const far = Math.hypot(c[0] - prev[0], c[1] - prev[1]);
          for (let d = 8 - run; d <= far; d += 8) {
            const [x, y] = [prev[0] + ((c[0] - prev[0]) * d) / far, prev[1] + ((c[1] - prev[1]) * d) / far];
            for (const [r, colour] of [[2.7, "#f7f4ea"], [1.7, "#a3172a"]] as const) {
              g.globalAlpha = left * (r > 2 ? 0.7 : 1);
              g.fillStyle = colour;
              g.beginPath();
              g.arc(x, y, r, 0, 2 * Math.PI);
              g.fill();
            }
          }
          run = (run + far) % 8;
        }
        prev = c;
      }
      g.globalAlpha = 1;
      // the line aimed for, when the feet left it: it stays where it was drawn
      if (aimed) {
        const p = aimed.points;
        const from = walk ? walk.metres + aimed.from : p[0].m;
        const c = aimed.to;
        g.globalAlpha = lit === 1 ? 0.75 : 0.25;
        for (const [width, colour, dash] of [[4.6, "#f7f4ea", []], [2, "#5d86ad", [7, 5]]] as const) {
          g.lineWidth = width;
          g.strokeStyle = ink(colour);
          g.setLineDash([...dash]);
          g.beginPath();
          let begun = false;
          for (const q of p) {
            if (q.m < from) continue;
            if (begun) g.lineTo(...at(q.x, q.y));
            else g.moveTo(...at(q.x, q.y));
            begun = true;
          }
          g.stroke();
          g.globalAlpha = 1;
        }
        g.setLineDash([]);
        if (!on) dot(g, at(...c), 5.5, ink("#8f9689"), ink("#f7f4ea"));
      }
      const w = on && aimed ? null : way;
      if (w && w.points.length > 1) {
        const p = w.points;
        const from = on ? past("m", gone) : 1;
        const first: [number, number] = on ? at(s.x, s.y) : at(p[0].x, p[0].y);
        const trace = (a: number, b: number) => {
          g.beginPath();
          g.moveTo(...(a === from ? first : at(p[a - 1].x, p[a - 1].y)));
          for (let i = a; i <= b; i++) g.lineTo(...at(p[i].x, p[i].y));
          g.stroke();
        };
        // (a pale edge: a dark one makes the hard stretches look like contours)
        g.globalAlpha = lit === 1 ? 0.75 : 0.25;
        g.lineWidth = 4.6;
        g.strokeStyle = ink("#f7f4ea");
        trace(from, p.length - 1);
        g.globalAlpha = 1;
        g.lineWidth = 2.2;
        for (let i = from; i < p.length; ) {
          const [b, k, a] = [band(p[i - 1], p[i]), p[i].known, i];
          while (i < p.length && band(p[i - 1], p[i]) === b && p[i].known === k) i++;
          g.strokeStyle = ink(k ? BANDS[b][1] : "#8f9689");
          g.setLineDash(k ? [] : [5, 7]);
          trace(a, i - 1);
        }
        g.setLineDash([]);
        // where a stream is waded, by how hard it is
        for (let i = from; i < p.length; i++) {
          const f = p[i].ford;
          if (f) dot(g, at(p[i].x, p[i].y), 4, ink(BANDS[wading(f)][1]), ink("#f7f4ea"));
        }
      }
      // the points, and what cannot be walked to
      let end: [number, number] | null = null;
      if (w?.stop) {
        const q = w.points[w.points.length - 1];
        end = at(q.x, q.y);
        const goal = points[w.ends.length];
        if (goal) {
          g.strokeStyle = "rgb(20 26 30 / 55%)";
          g.lineWidth = 1.5;
          g.setLineDash([2, 6]);
          g.beginPath();
          g.moveTo(...end);
          g.lineTo(...at(...goal));
          g.stroke();
          g.setLineDash([]);
        }
      }
      points.forEach((q, i) => dot(g, at(...q), 5.5, ink(!w || i < w.ends.length ? "#2f8fff" : "#8f9689"), ink("#f7f4ea")));
      if (end) {
        for (const [width, colour] of [[6, "#f7f4ea"], [3, "#d3122e"]] as const) {
          g.lineWidth = width;
          g.strokeStyle = colour;
          g.beginPath();
          g.moveTo(end[0] - 5, end[1] - 5);
          g.lineTo(end[0] + 5, end[1] + 5);
          g.moveTo(end[0] - 5, end[1] + 5);
          g.lineTo(end[0] + 5, end[1] - 5);
          g.stroke();
        }
      }
      // the time it takes and the hour of arrival, by the last point (U5)
      if (w && !on && w.points.length > 1) {
        const q = w.points[w.points.length - 1];
        const text = `${lasting(q.hours)} · ${clock(s.hour + q.hours)}`;
        const [x, y] = at(q.x, q.y);
        g.font = `12px ${getComputedStyle(box).fontFamily}`;
        const wide = g.measureText(text).width + 12;
        g.fillStyle = "rgb(20 26 30 / 85%)";
        // (on the left of the point where it would leave the map)
        const l = x + 17 + wide > g.canvas.clientWidth ? x - 11 - wide : x + 11;
        g.fillRect(l, y - 25, wide, 19);
        g.fillStyle = "#f7f4ea";
        g.fillText(text, l + 6, y - 11.5);
      }
      g.restore();
    },
    paths: () => worn,
    wear(paths) {
      epoch++;
      [worn, lines, shownDay] = [paths, [], 0];
      trip = null;
      pressed();
      // (their lines come with the day of the state)
      if (points.length) plan();
    },
    crossings(x, y) {
      const n = Math.round(square.km * 50);
      const k = Math.floor((y - square.y0) * 50) * n + Math.floor((x - square.x0) * 50);
      const c = worn.find((q) => q[0] === k);
      return c ? `path: ${c[3]} crossing${c[3] === 1 ? "" : "s"}, last on ${dateOf(c[4])}` : "";
    },
    dispose() {
      disposed = true;
      on = false;
      window.clearTimeout(moment);
      cancelAnimationFrame(frame);
    },
  };
}

function dot(g: CanvasRenderingContext2D, [x, y]: [number, number], r: number, fill: string, ring: string): void {
  g.beginPath();
  g.arc(x, y, r, 0, 2 * Math.PI);
  g.fillStyle = fill;
  g.fill();
  g.lineWidth = 2;
  g.strokeStyle = ring;
  g.stroke();
}
