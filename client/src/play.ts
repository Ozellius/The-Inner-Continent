// The game as the page follows it: the core runs it (core/src/play.rs) and tells what changes,
// some thirty times a second while the explorer walks. The page shows the walk a moment late and
// draws the places in between, so the cross glides even when a change is a little long to come.
import { api, type Intent, type Knowledge, type TestState, type Update, type WorldMaps } from "./api";

/** The walk is shown so late, seconds, and is set right at once when it is later than `LOST`. */
const DELAY = 0.08;
const LOST = 0.5;
/** The place shown moves at most once in so many ms. */
const FRAME = 20;
/** Changes waiting to be shown at most (the window is hidden: no use drawing them). */
const MOST = 60;

export interface PlayHost {
  /** Game hours that pass in a real second of walking. */
  rate(): number;
  hear(u: Update, maps: Partial<Knowledge & WorldMaps>): void;
  /** The explorer between two changes: metres along the way, metres of the walk. */
  step(s: TestState, gone: number, metres: number): void;
  /** The game stopped by itself. */
  ended(why: string): void;
  /** Whether an intent still waits for its answer. */
  busy(yes: boolean): void;
}
export interface Play {
  do(intent: Intent): Promise<unknown>;
  dispose(): void;
}
interface Change {
  t: number;
  u: Update;
  maps: Partial<Knowledge & WorldMaps>;
}

const absolute = (s: TestState) => s.day * 24 + s.hour;

export async function play(host: PlayHost): Promise<Play> {
  const g = api();
  if (!g) throw new Error("the game needs its window");
  let queue: Change[] = [];
  /** The explorer walks, as last heard; the game time last heard, and the one shown. */
  let walking = false;
  let heard = 0;
  let clock = 0;
  /** The last walking place shown. */
  let shown: { s: TestState; t: number; gone: number; metres: number } | null = null;
  let frame = 0;
  let last = 0;
  let waits = 0;
  let over = false;

  const apply = (c: Change) => {
    const { state: s, gone, metres } = c.u;
    if (s) shown = typeof gone === "number" && typeof metres === "number" ? { s, t: c.t, gone, metres } : null;
    host.hear(c.u, c.maps);
  };
  const flush = () => {
    const all = queue;
    queue = [];
    clock = heard;
    all.forEach(apply);
  };
  const tick = (now: number) => {
    frame = 0;
    if (over) return;
    if (walking || queue.length) frame = requestAnimationFrame(tick);
    if (now - last < FRAME) return;
    const dt = Math.min(0.2, (now - last) / 1000);
    last = now;
    const rate = host.rate();
    const aim = heard - (walking ? DELAY * rate : 0);
    clock += dt * rate;
    clock += (aim - clock) * Math.min(1, 4 * dt);
    if (Math.abs(clock - aim) > LOST * rate) clock = aim;
    clock = Math.min(clock, heard);
    while (queue.length && queue[0].t <= clock) apply(queue.shift() as Change);
    const next = queue.find((c) => c.u.state);
    if (!shown || !next?.u.state || typeof next.u.metres !== "number" || next.t <= shown.t) return;
    const f = Math.min(1, Math.max(0, (clock - shown.t) / (next.t - shown.t)));
    const [a, b] = [shown.s, next.u.state];
    const on = (next.u.metres - shown.metres) * f;
    const hour = a.hour + (next.t - shown.t) * f;
    if (hour < 24) host.step({ ...a, x: a.x + (b.x - a.x) * f, y: a.y + (b.y - a.y) * f, hour }, shown.gone + on, shown.metres + on);
  };

  const close = await g.testPlay((u, maps, ended) => {
    if (over) return;
    if (!u) return host.ended(ended ?? "the game stopped");
    const t = u.state ? absolute(u.state) : heard;
    const back = t < heard;
    heard = t;
    queue.push({ t, u, maps });
    const before = walking;
    walking = u.gear?.walking ?? walking;
    if (back || (!walking && !before && queue.length === 1) || queue.length > MOST) flush();
    if ((walking || queue.length) && !frame) {
      last = performance.now();
      if (!before) clock = heard;
      frame = requestAnimationFrame(tick);
    }
  });
  return {
    async do(intent) {
      if (!waits++) host.busy(true);
      try {
        return await g.testDo(intent);
      } finally {
        if (!over) {
          // (what the intent changed was heard before its answer)
          if (!walking) flush();
          if (!--waits) host.busy(false);
        }
      }
    },
    dispose() {
      over = true;
      cancelAnimationFrame(frame);
      close();
    },
  };
}
