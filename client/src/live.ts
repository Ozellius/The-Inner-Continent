// The live panel of the test map (GM6): the date, the hour and the weather, what they do to the
// light where the explorer stands, the sun and moon dial (NL9), and the saved test states.
import { api, type TestDay, type TestState } from "./api";
import { el } from "./places";
import type { ShadowStyle } from "./skymap";

const MONTHS = [["January", 31], ["February", 28], ["March", 31], ["April", 30], ["May", 31], ["June", 30], ["July", 31], ["August", 31], ["September", 30], ["October", 31], ["November", 30], ["December", 31]] as const;
const MOONS = ["new moon", "waxing crescent", "first quarter", "waxing gibbous", "full moon", "waning gibbous", "last quarter", "waning crescent"];
/** Game hours that pass each second while the day is played. */
const PLAY = 1.5;

/** "15 July" from the day of the year. */
export function dateOf(day: number): string {
  let d = Math.round(day);
  for (const [name, n] of MONTHS) {
    if (d <= n) return `${d} ${name}`;
    d -= n;
  }
  return "31 December";
}

/** Early, mid or late in its season (SE1). */
function seasonOf(day: number): string {
  const from = [["spring", 60], ["summer", 152], ["autumn", 244], ["winter", 335]] as const;
  const s = from.filter(([, d]) => day >= d).pop() ?? from[3];
  const into = (day - s[1] + 365) % 365;
  return `${into < 30 ? "early" : into < 61 ? "mid" : "late"} ${s[0]}`;
}

export const clock = (h: number) => {
  const m = Math.round((((h % 24) + 24) % 24) * 60) % 1440;
  return `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;
};

const metres = (m: number) => (m >= 1000 ? `${(m / 1000).toFixed(m < 9950 ? 1 : 0).replace(/\.0$/, "")} km` : `${m >= 100 ? Math.round(m / 10) * 10 : Math.round(m)} m`);

/** The row of a day table at an hour, its numbers read between two steps. */
export function rowAt(d: TestDay, hour: number): TestDay["rows"][number] {
  const at = (hour / 24) * (d.rows.length - 1);
  const [a, b] = [d.rows[Math.floor(at)], d.rows[Math.min(d.rows.length - 1, Math.floor(at) + 1)]];
  const t = at - Math.floor(at);
  const mid = (i: 0 | 2 | 3 | 4 | 5 | 6) => a[i] + (b[i] - a[i]) * t;
  const turn = ((b[1] - a[1] + 540) % 360) - 180;
  const near = t < 0.5 ? a : b;
  return [mid(0), (a[1] + turn * t + 360) % 360, mid(2), mid(3), mid(4), mid(5), mid(6), near[7], near[8]];
}

export interface Live {
  readonly box: HTMLElement;
  /** Shows a state with its day table (null while it is being worked out). */
  show(s: TestState, d: TestDay | null): void;
  /** The names of the saved states again. */
  refresh(): Promise<void>;
  play(on?: boolean): void;
  /** The whole map, or only what the explorer has seen. */
  toggleView(): void;
  dispose(): void;
}

/** `change` is called with the parts of the state the user moved; `load` with a whole one. */
export function livePanel(weathers: { id: string; name: string }[], change: (part: Partial<TestState>) => void, load: (s: TestState | null, note: string) => void, shadows: (style: ShadowStyle) => void, view: { only(on: boolean): void; forget(): void }): Live {
  const box = el("div", "live");
  const slider = (label: string, min: number, max: number, step: number, set: (v: number) => void) => {
    const row = el("label", "live-row");
    const name = el("span", "live-name", label);
    const value = el("span", "live-value");
    const input = el("input");
    input.type = "range";
    input.min = String(min);
    input.max = String(max);
    input.step = String(step);
    input.addEventListener("input", () => set(Number(input.value)));
    row.append(name, value, input);
    box.append(row);
    return { input, value };
  };
  const date = slider("Date", 1, 365, 1, (day) => change({ day }));
  const hour = slider("Hour", 0, 23.75, 0.25, (h) => change({ hour: h }));
  const playBtn = el("button", "small");
  playBtn.type = "button";
  const sky = el("div", "live-weather");
  sky.setAttribute("role", "group");
  sky.setAttribute("aria-label", "Weather");
  const wBtns = weathers.map((w) => {
    const b = el("button", "small", w.name);
    b.type = "button";
    b.dataset.weather = w.id;
    b.addEventListener("click", () => change({ weather: w.id }));
    sky.append(b);
    return b;
  });
  // two ways to draw the shadows, until one is chosen
  const styles = el("div", "live-weather");
  styles.setAttribute("role", "group");
  styles.setAttribute("aria-label", "Shadows");
  styles.append(el("span", "live-name", "Shadows"));
  const sBtns = ([["flat", "A flat"], ["cast", "B cast"]] as const).map(([id, name]) => {
    const b = el("button", "small", name);
    b.type = "button";
    b.dataset.shadows = id;
    b.setAttribute("aria-pressed", String(id === "flat"));
    b.addEventListener("click", () => {
      sBtns.forEach((o) => o.setAttribute("aria-pressed", String(o === b)));
      shadows(id);
    });
    styles.append(b);
    return b;
  });
  // the whole map, or only what the explorer has seen
  const views = el("div", "live-weather");
  views.setAttribute("role", "group");
  views.setAttribute("aria-label", "Map shown");
  const only = el("button", "small");
  only.type = "button";
  only.append(el("span", "key", "V"), " Explorer's map");
  only.setAttribute("aria-pressed", "false");
  const see = (on: boolean) => {
    only.setAttribute("aria-pressed", String(on));
    view.only(on);
  };
  only.addEventListener("click", () => see(only.getAttribute("aria-pressed") !== "true"));
  const forget = el("button", "small", "Forget all");
  forget.type = "button";
  forget.addEventListener("click", () => view.forget());
  views.append(only, forget);
  const dial = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  dial.setAttribute("viewBox", "0 0 100 100");
  dial.classList.add("live-dial");
  dial.setAttribute("role", "img");
  const facts = el("table");
  const mid = el("div", "live-mid");
  mid.append(dial, facts);
  const reset = el("button", "small", "Back to the start");
  reset.type = "button";
  reset.addEventListener("click", () => load(null, ""));
  const acts = el("div", "live-acts");
  acts.append(playBtn, reset);
  // the saved states
  const name = el("input", "live-save");
  name.id = "test-state-name";
  name.type = "text";
  name.maxLength = 40;
  name.placeholder = "Name of this state";
  name.setAttribute("aria-label", "Name of this state");
  const save = el("button", "small", "Save");
  save.type = "button";
  const saveRow = el("form", "live-acts");
  saveRow.append(name, save);
  const saved = el("div", "live-saved");
  const note = el("p", "count");
  note.setAttribute("role", "status");
  box.append(sky, styles, views, mid, acts, el("h4", undefined, "Saved states"), saveRow, saved, note);

  let state: TestState | null = null;
  let table: TestDay | null = null;
  let frame = 0;
  const say = (e: unknown) => (note.textContent = (e instanceof Error ? e.message : String(e)).replace(/^.*Error: /, ""));

  const refresh = async () => {
    const names = (await api()?.testStates()) ?? [];
    saved.replaceChildren();
    for (const n of names) {
      const row = el("div", "live-acts");
      const open = el("button", "link", n);
      open.type = "button";
      open.addEventListener("click", () => {
        void api()
          ?.testLoad(n)
          .then((r) => {
            note.textContent = r.same ? "" : "This state was saved on another version of the test map.";
            load(r.state, n);
          })
          .catch(say);
      });
      const del = el("button", "small", "Delete");
      del.type = "button";
      del.setAttribute("aria-label", `Delete ${n}`);
      // (a second click deletes it)
      del.addEventListener("click", () => {
        if (del.textContent === "Delete") {
          del.textContent = "Really?";
          window.setTimeout(() => (del.textContent = "Delete"), 3000);
          return;
        }
        void api()?.testForget(n).then(refresh).catch(say);
      });
      row.append(open, del);
      saved.append(row);
    }
    if (!names.length) saved.append(el("span", "count", "none yet"));
  };
  const saveNow = () => {
    if (!state) return;
    const n = name.value.trim();
    void api()
      ?.testSave(n, state)
      .then(() => {
        name.value = "";
        note.textContent = `Saved: ${n}`;
        return refresh();
      })
      .catch(say);
  };
  save.addEventListener("click", saveNow);
  saveRow.addEventListener("submit", (ev) => {
    ev.preventDefault();
    saveNow();
  });

  const setPlay = (on: boolean) => {
    if (frame) cancelAnimationFrame(frame);
    frame = 0;
    playBtn.replaceChildren(el("span", "key", "N"), on ? " Stop" : " Play the day");
    playBtn.setAttribute("aria-pressed", String(on));
    if (!on) return;
    let last = performance.now();
    const tick = (t: number) => {
      frame = requestAnimationFrame(tick);
      if (!state || t - last < 30) return;
      const h = state.hour + (PLAY * Math.min(200, t - last)) / 1000;
      last = t;
      // the same day again and again, so the light of one date can be watched
      change({ hour: h % 24 });
    };
    frame = requestAnimationFrame(tick);
  };
  playBtn.addEventListener("click", () => setPlay(!frame));
  setPlay(false);

  // the dial: midnight at the bottom, noon at the top, the hour by a hand, the moon in the middle
  const drawDial = (s: TestState, d: TestDay) => {
    const R = 38;
    const pt = (h: number, r: number) => {
      const a = (h / 24) * 2 * Math.PI + Math.PI / 2;
      return `${(50 + r * Math.cos(a)).toFixed(2)} ${(50 + r * Math.sin(a)).toFixed(2)}`;
    };
    const arc = (from: number, to: number, cls: string) => (to - from >= 23.99 ? `<circle cx="50" cy="50" r="${R}" class="${cls}"/>` : `<path d="M${pt(from, R)} A${R} ${R} 0 ${to - from > 12 ? 1 : 0} 1 ${pt(to, R)}" class="${cls}"/>`);
    const half = d.day_length / 2;
    const dusk = Math.min(12, half + 0.75);
    const p = d.moon_phase;
    const rx = Math.abs(1 - 2 * d.moon_lit) * 11;
    const wax = p < 0.5;
    dial.innerHTML = `<circle cx="50" cy="50" r="${R}" class="night"/>${half > 0 ? arc(12 - dusk, 12 + dusk, "dusk") + arc(12 - half, 12 + half, "day") : ""}
      ${[0, 6, 12, 18].map((h) => `<text x="${pt(h, 25).split(" ")[0]}" y="${Number(pt(h, 25).split(" ")[1]) + 2.6}">${String(h).padStart(2, "0")}</text>`).join("")}
      <circle cx="50" cy="50" r="11" class="moon-dark"/><path class="moon" d="M50 39 A11 11 0 0 ${wax ? 1 : 0} 50 61 A${rx.toFixed(2)} 11 0 0 ${d.moon_lit > 0.5 === wax ? 1 : 0} 50 39"/>
      <path d="M${pt(s.hour, 29)} L${pt(s.hour, 47)}" class="hand"/>`;
    dial.setAttribute("aria-label", `Sun and moon dial, ${clock(s.hour)}`);
  };

  const show = (s: TestState, d: TestDay | null) => {
    state = s;
    if (d) table = d;
    date.input.value = String(s.day);
    date.value.textContent = `${dateOf(s.day)}, ${seasonOf(s.day)}`;
    hour.input.value = String(s.hour);
    hour.value.textContent = clock(s.hour);
    wBtns.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.weather === s.weather)));
    if (!table) return;
    const t = table;
    const r = rowAt(t, s.hour);
    const rows: [string, string][] = [
      ["sun up", t.day_length >= 24 ? "all day" : t.day_length <= 0 ? "never" : `${clock(12 - t.day_length / 2)} to ${clock(12 + t.day_length / 2)}`],
      ["moon", MOONS[Math.round(t.moon_phase * 8) % 8]],
      ["light", `${r[3].toFixed(2)}, ${r[7].split(/[,:]/)[0].toLowerCase()}${r[8] ? ", in the shade" : ""}`],
      ["sees shapes to", metres(r[4])],
      ["map detail to", metres(r[5])],
      ["symbols to", metres(r[6])],
      ["air, day mean", `${Math.round(t.air_c)} °C`],
      ["snow here", t.snow_cm >= 1 ? `${t.snow_cm} cm` : "none"],
      ["lake ice", t.ice_cm < 1 ? "none" : `${t.ice_cm} cm${t.ice_cm < t.ice_walk ? ", thin" : ""}`],
    ];
    facts.replaceChildren(
      ...rows.map(([a, b]) => {
        const tr = el("tr");
        tr.append(el("th", undefined, a), el("td", undefined, b));
        return tr;
      }),
    );
    drawDial(s, t);
  };

  return { box, show, refresh, play: (on) => setPlay(on ?? !frame), toggleView: () => only.click(), dispose: () => setPlay(false) };
}
