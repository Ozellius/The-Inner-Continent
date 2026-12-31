// Moving by clicking on the map (design, Movement; user, 24 Dec, TRANSMISSION 545): each click
// adds a point, the core finds the way between them (core/src/walk.rs), Move or Enter starts the
// walk, Esc takes the last point back or stops. The walk itself runs in the core
// (core/src/game.rs). Here: the line on the map, the Route box with its profile, the paths worn
// and the line that fades behind.
import { type Ford, type Intent, type PathLine, type Paths, type Pause, type Said, type Slide, type TestState, type Update } from "./api";
import { clock, dateOf, metres } from "./live";
import { tape } from "./look";
import { el } from "./places";
import { drawSign } from "./signs";

export interface WalkHost {
  state(): TestState | null;
  /** Tells the core what the player wants. */
  do(intent: Intent): Promise<unknown>;
  /** Whether only the explorer's own map is shown: the way is then found on it alone. */
  only(): boolean;
  redraw(): void;
  /** Called when a walk starts and when it ends. */
  walking(on: boolean): void;
}
type At = (x: number, y: number) => [number, number];

export interface Walker {
  /** The Route box, for the game's interface; the sandbox's own keys: the speed and the rig. */
  readonly box: HTMLElement;
  readonly tools: HTMLElement;
  /** What the clock does while the player writes. */
  readonly pause: HTMLElement;
  add(x: number, y: number): void;
  /** Starts the walk, or stops it. */
  go(): void;
  /** Esc: stops, or takes the last point back; false when there was nothing to undo. */
  back(): boolean;
  /** What changed in the game. */
  hear(u: Update): void;
  /** The explorer a little farther, between two changes: metres along the way, and of the walk. */
  step(gone: number, metres: number): void;
  /** An intent waits for its answer. */
  busy(yes: boolean): void;
  /** The way over the map now shown. */
  choose(): void;
  /** Game hours that pass in a real second. */
  rate(): number;
  /** `lit`: how much the page brightens these marks (at night), taken off the colours here. */
  draw(g: CanvasRenderingContext2D, at: At, lit: number): void;
  /** Whether a stream is waded on the way ahead. */
  wades(): boolean;
  /** The paths worn, under what is written on the map. */
  ground(g: CanvasRenderingContext2D, at: At, lit: number): void;
  /** The paths on the ground around the explorer. */
  paths(): PathLine[];
  /** What the ground of a point remembers. */
  crossings(x: number, y: number): string;
}

/** How hard a stretch is: its name and colour (quiet: user, 24 Dec; blue stays the colour of the route). */
const BANDS = [
  ["easy", "#7fa9cf"],
  ["moderate", "#dcc673"],
  ["hard", "#d39256"],
  ["very hard", "#c25f68"],
] as const;
const STOPS: Record<string, string> = { cliff: "A cliff is in the way", water: "Deep water is in the way", gorge: "A gorge without banks is in the way", river: "A river too strong to wade is in the way", ice: "Ice too thin to walk on is in the way", edge: "The edge of the world is in the way" };
const wading = (f: Ford) => Math.min(3, Math.floor(4 * f.difficulty));
/** How hard a crossing is: its name and colour. */
export const crossingBand = (f: Ford) => BANDS[wading(f)];
/** Two marks of crossings are at least so far apart, px: of those nearer, the hardest shows. */
const APART = 16;
/** Times the game's own pace; the walk starts at that pace (user, 27 Dec). */
const SPEEDS = [1, 3, 10, 60];
/** Paths as topographic maps draw them: width and dashes by level, px, the best one unbroken. */
const PATHS: [number, number[]][] = [
  [1, [1.5, 4]],
  [1.2, [5, 4]],
  [1.5, [11, 3.5]],
  [1.6, []],
];
const PATH_INK = "#3a2f29";
/** What the clock does while the player writes on the map (sandbox; a world has its own). */
const PAUSES: [Pause, string, string][] = [
  ["slowed", "Slowed", "runs slowly"],
  ["real", "Stops", "stops"],
  ["none", "Runs", "runs on"],
];
const inked = (c: string, lit: number) => (lit === 1 ? c : `rgb(${[1, 3, 5].map((i) => Math.round(parseInt(c.slice(i, i + 2), 16) / lit)).join(" ")})`);
/** Days the walk is done again at a time (sandbox). */
const TIMES = 10;
const NO_WEAR = { short: (r: Record<string, number>) => `too short to wear a path (at least ${r.trip_least} m in one go)`, winding: () => "too winding to wear a path", ground: () => "no path forms there (rock, stones, snow, water, or walked already today)" };
/** "1 h 05" or "12 min". */
const lasting = (h: number) => {
  const m = Math.max(1, Math.round(h * 60));
  return m < 60 ? `${m} min` : `${Math.floor(m / 60)} h ${String(m % 60).padStart(2, "0")}`;
};
const absolute = (s: TestState) => s.day * 24 + s.hour;

/** A point of the way: the stream waded on the step to it, the causes of its effort by name. */
interface Step {
  x: number;
  y: number;
  z: number;
  m: number;
  hours: number;
  effort: number;
  ford: Ford | null;
  known: boolean;
  why: string[];
}
interface Route {
  points: Step[];
  ends: number[];
  stop: string | null;
}

export function walker(rules: Record<string, number>, names: string[], others: string[], host: WalkHost): Walker {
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
    pressed();
    choose();
  });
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
      ask({ do: "speed", speed: v });
    });
    keys.append(b);
    return [b, v] as const;
  });
  const rigBtn = el("button", "small", "Rig");
  rigBtn.type = "button";
  rigBtn.title = `With the rig ${rules.speed_rig} km/h on easy ground, without it ${rules.speed_free}`;
  rigBtn.addEventListener("click", () => {
    rig = !rig;
    equip();
  });
  const lampBtn = el("button", "small", "Lamp");
  lampBtn.type = "button";
  lampBtn.title = "Headlamp: at night the walk keeps more of its speed";
  lampBtn.addEventListener("click", () => {
    lamp = !lamp;
    equip();
  });
  const againBtn = el("button", "small", `Again ×${TIMES}`);
  againBtn.type = "button";
  againBtn.dataset.again = "";
  againBtn.title = `Walks the last walk again on each of the next ${TIMES} days, to watch a path form`;
  againBtn.addEventListener("click", () => {
    if (on || !gear.again) return;
    ask({ do: "again", times: TIMES });
    local = `Walking it ${TIMES} more times…`;
    show();
  });
  const boatBtn = el("button", "small", "Boat");
  boatBtn.type = "button";
  boatBtn.title = "A canoe or a kayak on the rig: the rapids and the portages show on the map";
  boatBtn.addEventListener("click", () => ask({ do: "boat", on: !boat }));
  const pauseBtn = el("button", "small");
  pauseBtn.type = "button";
  pauseBtn.dataset.pause = "";
  pauseBtn.addEventListener("click", () => ask({ do: "pause", how: PAUSES[(PAUSES.findIndex(([p]) => p === gear.pause) + 1) % PAUSES.length][0] }));
  keys.append(rigBtn, lampBtn, boatBtn, againBtn);
  // the skill, and why the walk slides off its line (sandbox only: the game never says it)
  const hike = el("div", "live-row");
  hike.title = "Hiking: how well the explorer holds their line, and how soon they notice they lost it. Observation: how far they make things out, how fast they Observe. The others let more lines be said";
  const hikeAt = el("span", "live-value", "0");
  const hikeIn = el("input");
  hikeIn.type = "range";
  hikeIn.id = "hiking";
  hikeIn.setAttribute("aria-label", "Level");
  [hikeIn.min, hikeIn.max, hikeIn.step, hikeIn.value] = ["0", "100", "5", "0"];
  hikeIn.addEventListener("input", () => {
    const v = Number(hikeIn.value);
    if (which.value === "Hiking") {
      skill = v;
      return equip();
    }
    skills[which.value] = v;
    pressed();
    ask({ do: "learn", skill: which.value, level: v });
  });
  // (one slider for all: which skill it moves)
  const which = el("select", "live-name");
  which.setAttribute("aria-label", "Skill");
  which.append(...["Hiking", ...others].map((s) => el("option", undefined, s)));
  which.addEventListener("change", () => pressed());
  hike.append(which, hikeAt, hikeIn);
  const slides = el("p", "count live-drift");
  slides.hidden = true;
  tools.append(keys, hike, slides);

  // ---- the state, as the core tells it ----
  let speed = SPEEDS[0];
  let rig = true;
  let lamp = true;
  let boat = false;
  let straight = false;
  let skill = 0;
  let skills: Record<string, number> = {};
  let gear: { again: boolean; pause: Pause; slowed: number } = { again: false, pause: "slowed", slowed: 1 };
  let points: [number, number][] = [];
  let way: Route | null = null;
  let said = "";
  /** Said by the page itself: what went wrong, or what is under way. */
  let local = "";
  let trail: ([number, number, number] | null)[] = [];
  let worn: Paths = [];
  let lines: PathLine[] = [];
  /** The line aimed for, once the feet are not on it any more. */
  let aimed: Update["aimed"] = null;
  /** The walk under way: metres along the way, and since it began. */
  let on = false;
  let gone = 0;
  let walked = 0;

  const ask = (intent: Intent) => {
    local = "";
    host.do(intent).catch((e: unknown) => {
      local = e instanceof Error ? e.message : String(e);
      show();
    });
  };
  const choose = () => ask({ do: "choose", straight, own_map: host.only() });
  const equip = () => {
    pressed();
    ask({ do: "equip", skill, rig, lamp });
  };
  const tellSlide = (s: Slide | null) => {
    slides.hidden = !s;
    if (!s) return;
    const share = (v: number) => `${v < 0.095 ? Number((100 * v).toFixed(1)) : Math.round(100 * v)} %`;
    const why = [s.causes.map(([n, v]) => `${n} ${share(v)}`), s.cuts.map(([n, v]) => `${n} ×${Number(v.toFixed(2))}`)].filter((l) => l.length).map((l) => l.join(", ")).join("; ");
    slides.textContent = s.sure ? `Drift: none, ${s.cuts.some(([n]) => n === "line of cairns") ? "along a line of cairns" : "on the explorer's own line"}` : s.share > 0 ? `Drift: ${share(s.share)} of the distance (${why})` : `Drift: none here (${why})`;
  };
  const words = (s: Said | null): string => {
    switch (s?.what) {
      case "stopped":
        return STOPS[s.stop] + (s.off === null ? "" : `, ${metres(s.off)} off the line`);
      case "beside":
        return `${metres(s.off)} off the point aimed for`;
      case "noticed":
        return `${metres(s.off)} off the line, noticed on the way`;
      case "noway":
        return "Click on the map to draw a way";
      case "again":
        // (the best level along the line walked)
        return `Walked ${s.counted} more times, to ${dateOf(s.day)}: ${s.why ? NO_WEAR[s.why](rules) : s.level ? `a ${names[s.level - 1]} shows` : "nothing shows yet"}`;
      case "failed":
        return s.text;
      default:
        return "";
    }
  };

  const pressed = () => {
    for (const [b, v] of speeds) b.setAttribute("aria-pressed", String(v === speed));
    rigBtn.setAttribute("aria-pressed", String(rig));
    boatBtn.setAttribute("aria-pressed", String(boat));
    lampBtn.setAttribute("aria-pressed", String(lamp));
    line.setAttribute("aria-pressed", String(straight));
    hikeIn.value = hikeAt.textContent = String(which.value === "Hiking" ? skill : (skills[which.value] ?? 0));
    againBtn.disabled = on || !gear.again;
    const [, name, does] = PAUSES.find(([p]) => p === gear.pause) ?? PAUSES[0];
    pauseBtn.textContent = `Clock: ${name.toLowerCase()}`;
    pauseBtn.title = `While you write on the map the clock ${does}. A click changes it`;
  };
  pressed();

  const band = (a: Step, b: Step) => {
    const e = (b.effort - a.effort) / Math.max(0.01, b.m - a.m);
    return e >= rules.severe_from ? 3 : e >= rules.hard_from ? 2 : e >= rules.moderate_from ? 1 : 0;
  };

  /** The band of a crossing: even steps of its difficulty. */

  // ---- the Route box ----
  const show = () => {
    const s = host.state();
    const told = local || said;
    box.hidden = !points.length && !told;
    note.textContent = told;
    note.hidden = !told;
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
      for (const [q, c] of p[i].why.entries()) b.by.set(c, (b.by.get(c) ?? 0) + far / (q + 1));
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
    if (!told && w.stop && !lost) note.textContent = `${STOPS[w.stop]}: the walk ends there`;
    else if (!told && unknown > 1) note.textContent = `${metres(unknown)} never seen: counted as average ground`;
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
  return {
    box,
    tools,
    pause: pauseBtn,
    add: (x, y) => ask({ do: "add", x, y }),
    go: () => ask({ do: "go" }),
    back() {
      if (on || points.length || said || aimed) ask({ do: "back" });
      else if (local) {
        local = "";
        show();
      } else return false;
      return true;
    },
    hear(u) {
      if (u.points) points = u.points;
      if (u.way !== undefined) {
        const w = u.way;
        way = w && {
          points: w.points.map(([x, y, z, m, hours, effort, known, why]) => ({ x, y, z, m, hours, effort, known: known === 1, ford: null, why: why.map((v) => w.causes[v]) })),
          ends: w.ends,
          stop: w.stop,
        };
        for (const [i, f] of w?.fords ?? []) if (way) way.points[i].ford = f;
      }
      if (u.trail_all) trail = [];
      if (u.trail) trail.push(...u.trail);
      if (u.state) {
        // (what has faded for good goes, now and then)
        const old = absolute(u.state) - rules.trail_hours;
        const keep = trail.findIndex((q) => q && q[2] >= old);
        if (keep > 200) trail = trail.slice(keep);
        [gone, walked] = [u.gone ?? 0, u.metres ?? 0];
      }
      if (u.paths) worn = u.paths;
      if (u.lines) lines = u.lines;
      if (u.aimed !== undefined) aimed = u.aimed;
      if (u.said !== undefined) [said, local] = [words(u.said), ""];
      if (u.slide !== undefined) tellSlide(u.slide);
      if (u.gear) {
        ({ skill, skills, rig, lamp, boat, straight } = u.gear);
        gear = u.gear;
        if (on !== u.gear.walking) {
          on = u.gear.walking;
          host.walking(on);
        }
        pressed();
      }
      show();
    },
    step(m, all) {
      [gone, walked] = [m, all];
      show();
    },
    busy(yes) {
      box.ariaBusy = String(yes);
    },
    choose,
    rate: () => (rules.game_speed * speed * gear.slowed) / 3600,
    ground(g, at, lit) {
      // the paths, paler as they grow over
      const [near, km] = [at(0, 0), at(1, 0)];
      g.save();
      g.lineCap = g.lineJoin = "round";
      drawPaths(g, lines, at, Math.min(1.5, Math.max(0.55, (km[0] - near[0]) / 800)), inked(PATH_INK, lit));
      g.restore();
    },
    draw(g, at, lit) {
      const ink = (c: string) => inked(c, lit);
      const s = host.state();
      if (!s) return;
      g.save();
      g.lineCap = g.lineJoin = "round";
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
        const from = on ? walked + aimed.from : p[0][2];
        const c = aimed.to;
        g.globalAlpha = lit === 1 ? 0.75 : 0.25;
        for (const [width, colour, dash] of [[4.6, "#f7f4ea", []], [2, "#5d86ad", [7, 5]]] as const) {
          g.lineWidth = width;
          g.strokeStyle = ink(colour);
          g.setLineDash([...dash]);
          g.beginPath();
          let begun = false;
          for (const q of p) {
            if (q[2] < from) continue;
            if (begun) g.lineTo(...at(q[0], q[1]));
            else g.moveTo(...at(q[0], q[1]));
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
        const fords = p.slice(from).flatMap((q) => (q.ford ? [{ f: q.ford, c: at(q.x, q.y) }] : []));
        const put: [number, number][] = [];
        // (for the window tests)
        g.canvas.dataset.fords = JSON.stringify(fords.map(({ c }) => c));
        for (const { f, c } of fords.sort((a, b) => b.f.difficulty - a.f.difficulty)) {
          if (put.some((o) => Math.hypot(o[0] - c[0], o[1] - c[1]) < APART)) continue;
          put.push(c);
          dot(g, c, 9.6, ink("#f7f4ea"), ink("#f7f4ea"));
          dot(g, c, 8, ink("#f7f4ea"), ink(crossingBand(f)[1]));
          drawSign(g, "ford", ...c, { edge: "#f7f4ea", size: 0.9, shade: ink });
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
    paths: () => lines,
    wades: () => !(on && aimed) && !!way?.points.some((q) => q.ford && (!on || q.m > gone)),
    crossings(x, y) {
      const square = host.state();
      if (!square) return "";
      const n = Math.round(square.km * 50);
      const k = Math.floor((y - square.y0) * 50) * n + Math.floor((x - square.x0) * 50);
      const c = worn.find((q) => q[0] === k);
      return c ? `path: ${c[3]} crossing${c[3] === 1 ? "" : "s"}, last on ${dateOf(c[4])}` : "";
    },
  };
}

/** Paths as topographic maps draw them, paler as they grow over. */
export function drawPaths(g: CanvasRenderingContext2D, lines: PathLine[], at: At, size: number, colour = PATH_INK): void {
  g.strokeStyle = colour;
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
}

/** The animal trails found, dotted. */
export function drawTrails(g: CanvasRenderingContext2D, lines: [number, number][][], at: At, size: number, colour: string, width: number): void {
  g.save();
  g.lineCap = g.lineJoin = "round";
  g.strokeStyle = colour;
  g.lineWidth = width * size;
  g.setLineDash([0.1, 4.6 * size]);
  for (const l of lines) {
    g.beginPath();
    l.forEach((q, i) => (i ? g.lineTo(...at(...q)) : g.moveTo(...at(...q))));
    g.stroke();
  }
  g.restore();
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
