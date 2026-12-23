// The sandbox's Map generation tab (M2): Random (one button), Custom (sea sides, winds,
// temperature, rain, highest ranges, tectonics, diversity, age mix, size, seed; each can be left
// to chance) and From code (paste a world code). A live preview of the world sheet beside the
// form, examples on hover for the settings that are hard to picture, and the queue of worlds
// being made with what each step makes, as it comes. The form is kept between visits.
import { api, type Job, type Preview, type Started } from "./api";

const el = <K extends keyof HTMLElementTagNameMap>(tag: K, cls?: string, text?: string) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
};
const button = (cls: string, text: string, key?: string) => {
  const b = el("button", cls);
  b.type = "button";
  if (key) b.append(el("span", "key", key), " ");
  b.append(text);
  return b;
};
const SVG = "http://www.w3.org/2000/svg";
const svg = <K extends keyof SVGElementTagNameMap>(tag: K, attrs: Record<string, string | number> = {}) => {
  const e = document.createElementNS(SVG, tag);
  for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, String(v));
  return e;
};

/** The 16 wind directions of the world code (core/src/worldgen/world.rs, COMPASS). */
const DIRS = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];
/** The seasons of a wind, by their letter in the code; several may be chosen (user, 21 Dec),
 * none is all year. */
const SEASONS: [string, string][] = [
  ["w", "Winter"],
  ["p", "Spring"],
  ["s", "Summer"],
  ["a", "Autumn"],
];
const seasonWords = (c: string) =>
  c ? SEASONS.filter(([l]) => c.includes(l)).map(([, n]) => n.toLowerCase()).join(" and ") : "all year";
const SETTINGS: [string, string][] = [
  ["random", "Random"],
  ["stable", "Stable shield"],
  ["collision", "Collision belt"],
  ["subduction", "Subduction coast"],
  ["rift", "Rift"],
];
/** The most tectonic provinces a world of this size may hold (G6, user 21 Dec): two up to
 * 100 km, then two more than the fewest the seed would draw, never more than six. */
const provCap = (km: number) => (km <= 100 ? 2 : Math.min(6, Math.max(1, Math.floor(0.4 + km / 250)) + 2));
/** The provinces of field A: "auto" leaves their number and settings to the seed. */
const provList = (a: string) => (a === "auto" ? [] : a.split("+").map((p) => (p === "auto" ? "random" : p)));
/** The largest world the sandbox makes until the bake works region by region: a 100 km bake peaks at 7.3 GB of memory, growing with the area (16 GB on this PC). */
/** The largest world this computer can make: the bake needs about 0.65 MB a km² (6.1 GB at
 * 100 km), kept within 80% of the memory; 130 km until the memory is known. The engine has
 * no other size limit up to the game's 1,000 km (user, 21 Dec: only memory may limit). */
let MAX_KM = 130;
const maxKmFor = (bytes: number) => Math.min(1000, Math.max(10, Math.floor(Math.sqrt((0.8 * bytes) / 0.65e6) / 10) * 10));
const WIND_COLOURS = ["#2b6cb0", "#c8642a", "#2f855a", "#805ad5"];

interface Wind {
  dir: number;
  share: number;
  season: string;
}
type Key = "size" | "sea" | "winds" | "t" | "p" | "h" | "a" | "d" | "y" | "seed";
interface Form {
  name: string;
  size: number;
  sea: { N: boolean; E: boolean; S: boolean; W: boolean };
  winds: Wind[];
  t: number;
  p: number;
  h: number;
  a: string;
  d: number;
  y: number;
  seed: number;
  rnd: Record<Key, boolean>;
}

const DEFAULT: Form = {
  name: "",
  size: 100,
  sea: { N: false, E: false, S: false, W: true },
  winds: [],
  t: 10,
  p: 900,
  h: 3000,
  a: "random",
  d: 0.6,
  y: 0.5,
  seed: 1,
  rnd: { size: false, sea: false, winds: false, t: false, p: false, h: false, a: false, d: false, y: false, seed: true },
};

const STORE = "sandbox.generate.form";
const clone = <T>(v: T): T => JSON.parse(JSON.stringify(v)) as T;
const loadForm = (): Form => {
  try {
    const s = localStorage.getItem(STORE);
    if (s) {
      // the settings left to chance are drawn again at each visit
      const f = { ...clone(DEFAULT), ...(JSON.parse(s) as Partial<Form>) };
      rollDice(f);
      return f;
    }
  } catch {
    // no storage
  }
  const f = clone(DEFAULT);
  rollDice(f);
  return f;
};

// ---- chance (Proposed ranges for random worlds) ----
const rand = (a: number, b: number) => a + Math.random() * (b - a);
const pick = <T>(v: T[]) => v[Math.floor(Math.random() * v.length)];
const step = (v: number, s: number) => Math.round(v / s) * s;
/** The share of the year a wind blows (the several-winds rule, user 20 Dec). */
const yearShare = (w: Wind) => (w.season ? w.season.length / 4 : 1);
/** The strongest a wind may be after the ones before it: each added wind is no stronger than the
 * one before, compared by strength × share of the year (design, Several winds). */
const maxShare = (winds: Wind[], i: number) =>
  i === 0 ? 100 : Math.min(100, Math.floor((winds[i - 1].share * yearShare(winds[i - 1])) / yearShare(winds[i])));
const clampWinds = (winds: Wind[]) => {
  winds.forEach((w, i) => (w.share = Math.max(1, Math.min(w.share, maxShare(winds, i)))));
};

function roll(f: Form, k: Key): void {
  switch (k) {
    case "size":
      f.size = Math.random() < 0.6 ? 100 : step(rand(50, MAX_KM), 10);
      break;
    case "sea": {
      const n = pick([0, 1, 1, 1, 1, 1, 2, 2, 2, 3]);
      const sides = ["N", "E", "S", "W"].sort(() => Math.random() - 0.5).slice(0, n);
      f.sea = { N: sides.includes("N"), E: sides.includes("E"), S: sides.includes("S"), W: sides.includes("W") };
      break;
    }
    case "winds": {
      const n = pick([0, 0, 1, 1, 1, 2, 2, 3]);
      f.winds = [];
      for (let i = 0; i < n; i++) {
        const season = i && Math.random() < 0.5 ? ["w", "p", "s", "a"].filter(() => Math.random() < 0.4).join("") : "";
        f.winds.push({ dir: Math.floor(Math.random() * 16), share: step(rand(30, 100), 5), season: season.length === 4 ? "" : season });
      }
      clampWinds(f.winds);
      break;
    }
    case "t":
      f.t = Math.round(rand(-8, 28));
      break;
    case "p":
      f.p = step(Math.exp(rand(Math.log(150), Math.log(3500))), 50);
      break;
    case "h":
      f.h = step(rand(800, 4500), 100);
      break;
    case "a":
      // the seed draws how many provinces and their settings
      f.a = "auto";
      break;
    case "d":
      f.d = step(rand(0.2, 1), 0.05);
      break;
    case "y":
      f.y = step(rand(0, 1), 0.05);
      break;
    case "seed":
      f.seed = 1 + Math.floor(Math.random() * 999999);
      break;
  }
}
const KEYS: Key[] = ["size", "sea", "winds", "t", "p", "h", "a", "d", "y", "seed"];
const rollDice = (f: Form) => KEYS.filter((k) => f.rnd[k]).forEach((k) => roll(f, k));

// ---- the code and the words ----
const num = (v: number) => String(Math.round(v * 100) / 100);
function codeOf(f: Form, version: number): string {
  const sides = (["N", "E", "S", "W"] as const).filter((s) => f.sea[s]).join("") || "0";
  // (a list longer than the size allows is cut)
  const provs = provList(f.a).slice(0, provCap(f.size));
  const a = f.rnd.a ? "auto" : provs.length ? provs.join("+") : "random";
  let c = `G${version}_S${f.size}_R${num(f.h / 1000)}_T${num(f.t)}_P${Math.round(f.p)}_C${sides}_W${f.seed}_A${a}_D${num(f.d)}_Y${num(f.y)}`;
  if (f.winds.length) c += `_F${f.winds.map((w) => `${DIRS[w.dir]}${w.share}${w.season}`).join("+")}`;
  return c;
}
const tempWord = (t: number) => (t < -5 ? "Polar" : t < 3 ? "Cold" : t < 10 ? "Cool" : t < 18 ? "Mild" : t < 24 ? "Warm" : "Hot");
const rainWord = (p: number) => (p < 250 ? "very dry" : p < 500 ? "dry" : p < 1200 ? "moderately wet" : p < 2500 ? "wet" : "very wet");
const reliefWord = (h: number) =>
  h < 600 ? `low hills (relief ${h} m)` : h < 1500 ? `hills (relief ${h} m)` : h < 3000 ? `mountains (relief ${h} m)` : `high mountains (relief ${h} m)`;
const SIDE_NAMES: Record<string, string> = { N: "north", E: "east", S: "south", W: "west" };
function summary(f: Form): string {
  const sides = (["N", "E", "S", "W"] as const).filter((s) => f.sea[s]).map((s) => SIDE_NAMES[s]);
  const sea = sides.length ? `sea to the ${sides.join(" and ")}` : "no sea";
  const winds = f.winds.length
    ? f.winds.map((w) => `wind from ${DIRS[w.dir]} (${seasonWords(w.season)})`).join(", ")
    : "west wind";
  const provs = f.rnd.a ? [] : provList(f.a);
  const set = provs.length
    ? provs.map((p) => SETTINGS.find((s) => s[0] === p)?.[1].toLowerCase() ?? p).join(" + ")
    : "random tectonics";
  const div = f.d < 0.33 ? "uniform" : f.d < 0.66 ? "a few landscapes" : "a mosaic";
  return `${tempWord(f.t)} and ${rainWord(f.p)} (${num(f.t)} °C, ${Math.round(f.p)} mm), ${reliefWord(f.h)}, ${sea}, ${winds}; ${set}, ${div}; ${f.size} km.`;
}
const minutes = (s: number) => (s < 90 ? `${Math.round(s)} s` : `${Math.round(s / 60)} min`);

// ---- examples on hover: three previews of the current settings with one setting changed ----
interface Example {
  key: Key;
  title: string;
  text: string;
  values: [number, string][];
  set: (f: Form, v: number) => void;
}
const EXAMPLES: Example[] = [
  {
    key: "d",
    title: "Diversity",
    text:
      "How many different landscapes the world mixes. Low: one landscape, few rock regions, the base biome favoured, softer local relief and rain. High: more ranges in more directions, up to five rock regions per 100 km, stronger regional rain differences, a mosaic of biomes.",
    values: [
      [0, "0 uniform"],
      [0.5, "0.5"],
      [1, "1 mosaic"],
    ],
    set: (f, v) => (f.d = v),
  },
  {
    key: "y",
    title: "Age mix",
    text:
      "Whether all mountain ranges share one age. Low: every range as young or as old as the tectonics make it. High: young, sharp ranges stand beside old, worn ones. It shows mostly on the 20 m map (sharp crests or rounded ones); the preview shows the relief it leaves.",
    values: [
      [0, "0 one age"],
      [0.5, "0.5"],
      [1, "1 young beside old"],
    ],
    set: (f, v) => (f.y = v),
  },
  {
    key: "t",
    title: "Temperature",
    text:
      "Mean yearly temperature at sea level on the middle row of the map. The north is colder and the south warmer (0.75 °C per 100 km), every 1000 m up is 6.5 °C colder, and south faces are warmer.",
    values: [
      [-8, "−8 °C"],
      [10, "10 °C"],
      [26, "26 °C"],
    ],
    set: (f, v) => (f.t = v),
  },
  {
    key: "p",
    title: "Rain",
    text:
      "Yearly rain before the relief acts: the winds bring it, slopes facing them get more, the lee of ranges less, and it lessens inland. Under 250 mm is desert, over 3000 mm rainforest where it is warm.",
    values: [
      [200, "200 mm"],
      [900, "900 mm"],
      [3000, "3000 mm"],
    ],
    set: (f, v) => (f.p = v),
  },
  {
    key: "h",
    title: "Relief",
    text:
      "How high the ranges are built before erosion: the height of the highest ranges for a strong mountain world, but the tectonics, erosion and volcanoes change the real summits a lot (the preview shows the real highest ground).",
    values: [
      [1000, "1000 m"],
      [2500, "2500 m"],
      [4500, "4500 m"],
    ],
    set: (f, v) => (f.h = v),
  },
];

export interface GenContext {
  /** Opens a world in the Map library tab. */
  openWorld(code: string): void;
  /** The library changed (a world made or deleted). */
  refresh(): void;
}

export interface GenTab {
  /** Handles a key while the tab is shown; false when the sandbox should (Escape: back). */
  onKey(ev: KeyboardEvent): boolean;
  /** Called when the tab is shown. */
  shown(): void;
  dispose(): void;
  /** A short line for the tab bar while worlds are being made, or "". */
  busy(): string;
}

export function showGenerate(box: HTMLElement, ctx: GenContext, onBusy: (text: string) => void): GenTab {
  const g = api();
  let version = 5;
  void g?.genVersion().then((v) => (version = v)).catch(() => undefined);
  void g
    ?.genMemory()
    .then((b) => {
      MAX_KM = maxKmFor(b);
      render();
    })
    .catch(() => undefined);
  let form = loadForm();
  let mode: "random" | "custom" | "code" = "custom";
  try {
    mode = (localStorage.getItem(`${STORE}.mode`) as typeof mode) || "custom";
  } catch {
    // no storage
  }
  const save = () => {
    try {
      localStorage.setItem(STORE, JSON.stringify(form));
      localStorage.setItem(`${STORE}.mode`, mode);
    } catch {
      // no storage
    }
  };

  const root = el("div", "gen");
  const left = el("section", "well gen-form");
  const mid = el("section", "well gen-preview");
  const right = el("section", "well gen-queue");
  root.append(left, mid, right);
  box.append(root);

  // ---- sub-tabs ----
  const tabs = el("div", "gen-tabs");
  const tabBtns: Record<string, HTMLButtonElement> = {
    random: button("tab", "Random", "1"),
    custom: button("tab", "Custom", "2"),
    code: button("tab", "From code", "3"),
  };
  for (const [k, b] of Object.entries(tabBtns)) {
    b.addEventListener("click", () => setMode(k as typeof mode));
    tabs.append(b);
  }
  const body = el("div", "gen-body");
  left.append(tabs, body);

  // ---- the preview column ----
  const pvTitle = el("h4", undefined, "Preview: the world sheet, 1 km per pixel");
  const pvImg = el("img", "pv-img");
  pvImg.alt = "Preview of the world sheet";
  const pvNote = el("p", "count");
  const pvFacts = el("table", "facts");
  const pvSummary = el("p", "summary");
  const pvCode = el("div", "code-line");
  const est = el("p", "count");
  const genBtn = button("big", "Generate this world", "Enter");
  const genMsg = el("p", "gen-msg");
  mid.append(pvTitle, pvImg, pvNote, pvSummary, pvFacts, pvCode, est, genBtn, genMsg);

  // ---- the hover examples ----
  const pop = el("div", "example-pop");
  pop.hidden = true;
  root.append(pop);

  let current: Preview | null = null;
  let pvSeq = 0;
  let pvTimer = 0;
  /** The code the form makes now (Random and Custom), or the pasted one (From code). */
  let pasted = "";
  let rolled: Form | null = null;
  /** The settings the preview shows: the Random tab's roll, or the Custom form. */
  const formNow = () => (mode === "random" ? rolled : mode === "custom" ? form : null);
  const codeNow = () => {
    const f = formNow();
    return f ? codeOf(f, version) : pasted.trim();
  };

  const copyBtn = (code: string) => {
    const b = button("small", "Copy code");
    b.addEventListener("click", () => {
      void navigator.clipboard.writeText(code).then(
        () => (b.textContent = "Copied"),
        () => (b.textContent = "Could not copy"),
      );
      setTimeout(() => (b.textContent = "Copy code"), 1500);
    });
    return b;
  };

  const refreshPreview = (delay = 250) => {
    clearTimeout(pvTimer);
    pvTimer = window.setTimeout(async () => {
      const code = codeNow();
      const seq = ++pvSeq;
      genMsg.textContent = "";
      if (!code) {
        current = null;
        pvImg.removeAttribute("src");
        pvImg.hidden = true;
        pvNote.textContent = "Paste a world code to see it.";
        pvFacts.replaceChildren();
        pvCode.replaceChildren();
        pvSummary.textContent = "";
        est.textContent = "";
        genBtn.disabled = true;
        return;
      }
      pvNote.textContent = "Drawing the preview…";
      const p = g ? await g.genPreview(code) : { error: "The sandbox needs the game window (npm start)." };
      if (seq !== pvSeq) return; // a newer one is on its way
      current = p;
      if (p.error || !p.image) {
        pvImg.removeAttribute("src");
        pvImg.hidden = true;
        pvNote.textContent = `This code cannot be made: ${p.error ?? "no picture"}`;
        pvFacts.replaceChildren();
        pvCode.replaceChildren();
        genBtn.disabled = true;
        return;
      }
      pvImg.src = p.image;
      pvImg.hidden = false;
      widgetImg?.setAttribute("href", p.image);
      pvNote.textContent = `${p.km} × ${p.km} km`;
      pvFacts.replaceChildren(
        ...(p.facts ?? []).map(([a, b]) => {
          const tr = el("tr");
          // (the four main biomes only: short)
          const v = a === "Biomes" ? b.split(", ").slice(0, 4).join(", ") : b;
          tr.append(el("th", undefined, a), el("td", undefined, v));
          return tr;
        }),
      );
      const fn = formNow();
      // (in Custom the settings are on screen: no summary)
      pvSummary.textContent = fn && mode !== "custom" ? summary(fn) : "";
      pvCode.replaceChildren(el("code", undefined, p.code ?? code), copyBtn(p.code ?? code));
      const km = p.km ?? 100;
      est.textContent = `About ${minutes(20 + 0.06 * km * km)}, ${Math.round(0.09 * km * km)} MB. Runs in the background.`;
      genBtn.disabled = km > MAX_KM;
      if (km > MAX_KM) genMsg.textContent = `Over ${MAX_KM} km: needs more memory than this computer has.`;
    }, delay);
  };

  // ---- generating ----
  const start = async (code: string, label: string) => {
    if (!g) return;
    genMsg.textContent = "Checking…";
    const r: Started = await g.genStart(code, label);
    genMsg.replaceChildren();
    if (r.exists) {
      const open = button("small", "Open it in the library");
      open.addEventListener("click", () => ctx.openWorld(r.exists as string));
      genMsg.append("This world is already in the library. ", open);
    } else if (r.queued) genMsg.textContent = "This world is already in the queue.";
    else if (r.error) genMsg.textContent = `Not started: ${r.error}`;
    else {
      genMsg.textContent = "Added to the queue: see its progress on the right.";
      // the next world from the dice will differ
      if (mode === "custom" && KEYS.some((k) => form.rnd[k])) {
        rollDice(form);
        save();
        render();
      }
    }
  };
  genBtn.addEventListener("click", () => {
    if (current?.code) void start(current.code, form.name);
  });

  // ---- controls ----
  const dice = (k: Key, onAfter: () => void) => {
    const b = el("button", "dice");
    b.type = "button";
    b.title = "Leave it to chance (drawn now, shown in the preview, drawn again after each world)";
    b.setAttribute("aria-pressed", String(form.rnd[k]));
    b.textContent = form.rnd[k] ? "Random ✓" : "Random";
    b.addEventListener("click", () => {
      form.rnd[k] = !form.rnd[k];
      if (form.rnd[k]) roll(form, k);
      save();
      onAfter();
    });
    return b;
  };

  const group = (k: Key, title: string, content: HTMLElement, example?: Example) => {
    const sec = el("div", "ctl");
    if (form.rnd[k]) sec.classList.add("is-random");
    const head = el("div", "ctl-head");
    const h = el("span", "ctl-title", title);
    head.append(h, dice(k, render));
    if (example) {
      const q = el("span", "ex-q", "?");
      q.tabIndex = 0;
      q.title = "Show examples";
      const showEx = () => void showExample(example, sec);
      q.addEventListener("mouseenter", showEx);
      q.addEventListener("focus", showEx);
      q.addEventListener("mouseleave", hideExample);
      q.addEventListener("blur", hideExample);
      head.insertBefore(q, head.lastChild);
    }
    sec.append(head, content);
    return sec;
  };

  let exSeq = 0;
  const exCache = new Map<string, Preview>();
  const showExample = async (ex: Example, anchor: HTMLElement) => {
    const seq = ++exSeq;
    pop.hidden = false;
    const r = anchor.getBoundingClientRect();
    const rr = root.getBoundingClientRect();
    pop.style.left = `${r.right - rr.left + 8}px`;
    pop.style.top = `${Math.max(0, r.top - rr.top - 20)}px`;
    const row = el("div", "ex-row");
    pop.replaceChildren(el("h4", undefined, ex.title), el("p", undefined, ex.text), row);
    for (const [v, cap] of ex.values) {
      const f = clone(form);
      ex.set(f, v);
      const code = codeOf(f, version);
      const fig = el("figure");
      const img = el("img");
      fig.append(img, el("figcaption", undefined, cap));
      row.append(fig);
      let p = exCache.get(code);
      if (!p && g) {
        p = await g.genPreview(code);
        exCache.set(code, p);
      }
      if (seq !== exSeq) return;
      if (p?.image) img.src = p.image;
    }
    pop.append(el("p", "count", "With your other settings; only this one changes."));
  };
  const hideExample = () => {
    exSeq++;
    pop.hidden = true;
  };

  /** A vertical slider drawn as a thermometer or a vial (log scale for the rain). */
  const vslider = (o: {
    kind: "thermo" | "vial";
    min: number;
    max: number;
    log?: boolean;
    value: number;
    stepBy: number;
    fmt: (v: number) => string;
    marks: [number, string][];
    disabled: boolean;
    onChange: (v: number) => void;
  }) => {
    const wrap = el("div", `vs vs-${o.kind}`);
    const tube = el("div", "vs-tube");
    const fill = el("div", "vs-fill");
    const bulb = el("div", "vs-bulb");
    const val = el("div", "vs-val");
    const scale = el("div", "vs-marks");
    tube.append(fill);
    tube.tabIndex = o.disabled ? -1 : 0;
    tube.setAttribute("role", "slider");
    const to01 = (v: number) =>
      o.log ? (Math.log(v) - Math.log(o.min)) / (Math.log(o.max) - Math.log(o.min)) : (v - o.min) / (o.max - o.min);
    const from01 = (u: number) => {
      const v = o.log ? Math.exp(Math.log(o.min) + u * (Math.log(o.max) - Math.log(o.min))) : o.min + u * (o.max - o.min);
      return Math.min(o.max, Math.max(o.min, step(v, o.stepBy)));
    };
    let v = o.value;
    const show = () => {
      fill.style.height = `${to01(v) * 100}%`;
      val.textContent = o.fmt(v);
      tube.setAttribute("aria-valuenow", String(v));
      tube.setAttribute("aria-valuetext", o.fmt(v));
    };
    for (const [mv, label] of o.marks) {
      const m = el("span", undefined, label);
      m.style.bottom = `${to01(mv) * 100}%`;
      scale.append(m);
    }
    const setFromY = (y: number) => {
      const r = tube.getBoundingClientRect();
      v = from01(1 - Math.min(1, Math.max(0, (y - r.top) / r.height)));
      show();
    };
    if (!o.disabled) {
      tube.addEventListener("pointerdown", (ev) => {
        tube.setPointerCapture(ev.pointerId);
        setFromY(ev.clientY);
      });
      tube.addEventListener("pointermove", (ev) => {
        if (tube.hasPointerCapture(ev.pointerId)) setFromY(ev.clientY);
      });
      tube.addEventListener("pointerup", () => o.onChange(v));
      tube.addEventListener("keydown", (ev) => {
        const k = ev.key;
        if (k !== "ArrowUp" && k !== "ArrowDown" && k !== "PageUp" && k !== "PageDown") return;
        ev.preventDefault();
        const u = to01(v) + (k === "ArrowUp" ? 0.01 : k === "ArrowDown" ? -0.01 : k === "PageUp" ? 0.1 : -0.1);
        v = from01(Math.min(1, Math.max(0, u)));
        show();
        o.onChange(v);
      });
    }
    show();
    const col = el("div", "vs-col");
    col.append(tube, bulb);
    wrap.append(val, el("div", "vs-row"));
    (wrap.lastChild as HTMLElement).append(col, scale);
    return wrap;
  };

  const slider = (o: { min: number; max: number; stepBy: number; value: number; left: string; right: string; disabled: boolean; onChange: (v: number) => void }) => {
    const w = el("div", "hs");
    const r = el("input");
    r.type = "range";
    r.min = String(o.min);
    r.max = String(o.max);
    r.step = String(o.stepBy);
    r.value = String(o.value);
    r.disabled = o.disabled;
    const v = el("span", "hs-val", num(o.value));
    r.addEventListener("input", () => (v.textContent = num(Number(r.value))));
    r.addEventListener("change", () => o.onChange(Number(r.value)));
    const ends = el("div", "hs-ends");
    ends.append(el("span", undefined, o.left), v, el("span", undefined, o.right));
    w.append(r, ends);
    return w;
  };

  /** The world widget (user, 21 Dec): the preview inside the square whose sides are clicked for
   * sea or land, and the ring of the 16 wind directions around it, with the winds' list. */
  let widgetImg: SVGImageElement | null = null;
  const worldWidget = () => {
    const box = el("div", "world-widget");
    const V = 380;
    const C = V / 2;
    const Q = 110; // half the square
    const RW = 166; // the wind ring
    const s = svg("svg", { viewBox: `0 0 ${V} ${V}`, width: 470, height: 470, "aria-label": "Sea sides and winds" });
    s.append(svg("circle", { cx: C, cy: C, r: RW, fill: "none", stroke: "var(--dim)", "stroke-dasharray": "3 4" }));
    s.append(svg("rect", { x: C - Q, y: C - Q, width: 2 * Q, height: 2 * Q, fill: "var(--raised)", stroke: "var(--dim)" }));
    widgetImg = svg("image", { x: C - Q, y: C - Q, width: 2 * Q, height: 2 * Q, preserveAspectRatio: "none", style: "image-rendering: pixelated" });
    if (current?.image) widgetImg.setAttribute("href", current.image);
    s.append(widgetImg);
    // the sea sides: a bar outside each side of the square
    const n = () => (["N", "E", "S", "W"] as const).filter((k) => form.sea[k]).length;
    const B = 13;
    const edges: [keyof Form["sea"], number, number, number, number][] = [
      ["N", C - Q, C - Q - B, 2 * Q, B],
      ["E", C + Q, C - Q, B, 2 * Q],
      ["S", C - Q, C + Q, 2 * Q, B],
      ["W", C - Q - B, C - Q, B, 2 * Q],
    ];
    for (const [k, x, y, w, h] of edges) {
      const on = form.sea[k];
      const blocked = !on && n() >= 3;
      const r = svg("rect", {
        x,
        y,
        width: w,
        height: h,
        fill: on ? "#5a8cbe" : "#c9bc93",
        class: `sea-edge${blocked ? " blocked" : ""}`,
        tabindex: form.rnd.sea || blocked ? -1 : 0,
        role: "checkbox",
        "aria-checked": String(on),
        "aria-label": `Sea on the ${SIDE_NAMES[k]}`,
      });
      const t = svg("title");
      t.textContent = form.rnd.sea
        ? "Sea sides left to chance"
        : blocked
          ? "At most three sea sides: a world is not an island"
          : on
            ? `Sea on the ${SIDE_NAMES[k]}: click for land`
            : `Land on the ${SIDE_NAMES[k]}: click for sea`;
      r.append(t);
      const toggle = () => {
        if (form.rnd.sea || blocked) return;
        form.sea[k] = !form.sea[k];
        save();
        render();
      };
      r.addEventListener("click", toggle);
      r.addEventListener("keydown", (ev) => {
        const key = (ev as KeyboardEvent).key;
        if (key === " " || key === "Enter") {
          ev.preventDefault();
          toggle();
        }
      });
      s.append(r);
      const lab = svg("text", { x: x + w / 2, y: y + h / 2 + 3.5, "text-anchor": "middle", class: "sea-lab" });
      // along the side it names
      if (h > w) lab.setAttribute("transform", `rotate(-90 ${x + w / 2} ${y + h / 2})`);
      lab.textContent = on ? "sea" : "land";
      s.append(lab);
    }
    // the winds: a point per direction on the ring, an arrow per wind pointing inward
    const at = (i: number, r: number) => {
      const a = (i * 22.5 * Math.PI) / 180;
      return [C + r * Math.sin(a), C - r * Math.cos(a)];
    };
    const locked = form.rnd.winds;
    form.winds.forEach((w, k) => {
      const len = 22 + (60 * w.share) / 100;
      const [x1, y1] = at(w.dir, RW - 4);
      const [x2, y2] = at(w.dir, RW - 4 - len);
      const col = WIND_COLOURS[k];
      const a = (w.dir * 22.5 * Math.PI) / 180;
      const ux = -Math.sin(a);
      const uy = Math.cos(a);
      const head = `${x2 + ux * 10},${y2 + uy * 10} ${x2 - uy * 7},${y2 + ux * 7} ${x2 + uy * 7},${y2 - ux * 7}`;
      // a light outline so the arrow reads on the map
      s.append(svg("line", { x1, y1, x2, y2, stroke: "#fff", "stroke-width": 7, "stroke-opacity": 0.8 }));
      s.append(svg("polygon", { points: head, fill: "#fff", stroke: "#fff", "stroke-width": 3, "stroke-opacity": 0.8 }));
      s.append(svg("line", { x1, y1, x2, y2, stroke: col, "stroke-width": 4 }));
      s.append(svg("polygon", { points: head, fill: col }));
    });
    for (let i = 0; i < 16; i++) {
      const [x, y] = at(i, RW);
      const used = form.winds.findIndex((w) => w.dir === i);
      const dot = svg("circle", {
        cx: x,
        cy: y,
        r: i % 4 === 0 ? 7 : 5.5,
        class: "wind-dot",
        fill: used >= 0 ? WIND_COLOURS[used] : "var(--raised)",
        stroke: "var(--text)",
        tabindex: locked ? -1 : 0,
      });
      const t = svg("title");
      t.textContent = locked
        ? "Winds left to chance"
        : used >= 0
          ? `Wind ${used + 1} from ${DIRS[i]}: click to remove`
          : form.winds.length >= 4
            ? "At most four winds"
            : `Add a wind from ${DIRS[i]}`;
      dot.append(t);
      const act = () => {
        if (locked) return;
        if (used >= 0) form.winds.splice(used, 1);
        else if (form.winds.length < 4) form.winds.push({ dir: i, share: form.winds.length ? 30 : 100, season: "" });
        else return;
        clampWinds(form.winds);
        save();
        render();
      };
      dot.addEventListener("click", act);
      dot.addEventListener("keydown", (ev) => {
        const key = (ev as KeyboardEvent).key;
        if (key === "Enter" || key === " ") {
          ev.preventDefault();
          act();
        }
      });
      s.append(dot);
      if (i % 2 === 0) {
        const [lx, ly] = at(i, RW + 15);
        const lab = svg("text", { x: lx, y: ly + 4, "text-anchor": "middle", class: "wind-lab" });
        lab.textContent = DIRS[i];
        s.append(lab);
      }
    }
    const head = el("div", "ctl-head");
    const sea = el("span", "ctl-title", "Sea sides and winds");
    const ds = dice("sea", render);
    ds.textContent = `Sea: ${ds.textContent}`;
    const dw = dice("winds", render);
    dw.textContent = `Winds: ${dw.textContent}`;
    head.append(sea, ds, dw);
    const list = el("div", "wind-list");
    list.append(
      el(
        "p",
        "count",
        `${n() ? "" : "No sea. "}Click a side: sea or land. Click a ring point: add or remove a wind (up to 4).`,
      ),
    );
    if (!form.winds.length) list.append(el("p", "count", "No wind: rain comes from the west."));
    form.winds.forEach((w, k) => {
      const row = el("div", "wind-row");
      const sw = el("span", "swatch");
      sw.style.background = WIND_COLOURS[k];
      const lim = maxShare(form.winds, k);
      const r = el("input");
      r.type = "range";
      r.min = "1";
      r.max = String(lim);
      r.value = String(w.share);
      r.disabled = locked;
      r.setAttribute("aria-label", `Strength of wind ${k + 1}`);
      r.title = k ? `Strength, up to ${lim}: no stronger than wind ${k} unless its season is narrower (strength × share of the year)` : "Strength";
      const v = el("span", "count", String(w.share));
      r.addEventListener("input", () => (v.textContent = r.value));
      r.addEventListener("change", () => {
        w.share = Number(r.value);
        clampWinds(form.winds);
        save();
        render();
      });
      // the seasons: labels switched on and off; none is all year
      const chips = el("span", "chips");
      chips.setAttribute("role", "group");
      chips.setAttribute("aria-label", `Seasons of wind ${k + 1}`);
      const all = el("button", "chip", "All year");
      all.type = "button";
      all.disabled = locked;
      all.setAttribute("aria-pressed", String(!w.season));
      all.addEventListener("click", () => {
        w.season = "";
        clampWinds(form.winds);
        save();
        render();
      });
      chips.append(all);
      for (const [c, name] of SEASONS) {
        const b = el("button", "chip", name);
        b.type = "button";
        b.disabled = locked;
        b.setAttribute("aria-pressed", String(w.season.includes(c)));
        b.addEventListener("click", () => {
          const on = new Set(w.season.split("").filter(Boolean));
          if (on.has(c)) on.delete(c);
          else on.add(c);
          // all four seasons is all year
          w.season = on.size === 4 ? "" : SEASONS.map(([l]) => l).filter((l) => on.has(l)).join("");
          clampWinds(form.winds);
          save();
          render();
        });
        chips.append(b);
      }
      const rm = button("small", "×");
      rm.title = "Remove this wind";
      rm.disabled = locked;
      rm.addEventListener("click", () => {
        form.winds.splice(k, 1);
        clampWinds(form.winds);
        save();
        render();
      });
      row.append(sw, el("span", "wind-name", `${k + 1}. from ${DIRS[w.dir]}`), r, v, rm);
      list.append(row, chips);
    });
    if (form.winds.length > 1) list.append(el("p", "count", "A later wind can't be stronger, unless it blows in fewer seasons."));
    const ctl = el("div", "ctl");
    const pic = el("div", "ww-pic");
    if (form.rnd.sea) pic.classList.add("sea-random");
    if (form.rnd.winds) pic.classList.add("winds-random");
    pic.append(s);
    ctl.append(head, pic, list);
    box.append(ctl);
    return box;
  };

  const numberInput = (o: { value: number; min: number; max: number; stepBy: number; unit: string; disabled: boolean; label: string; onChange: (v: number) => void }) => {
    const w = el("label", "num");
    const i = el("input");
    i.type = "number";
    i.min = String(o.min);
    i.max = String(o.max);
    i.step = String(o.stepBy);
    i.value = String(o.value);
    i.disabled = o.disabled;
    i.setAttribute("aria-label", o.label);
    const msg = el("span", "count");
    i.addEventListener("change", () => {
      const v = Number(i.value);
      if (!Number.isFinite(v) || v < o.min || v > o.max) {
        msg.textContent = `Between ${o.min} and ${o.max}`;
        i.value = String(Math.min(o.max, Math.max(o.min, Number.isFinite(v) ? v : o.min)));
      } else msg.textContent = "";
      o.onChange(Number(i.value));
    });
    w.append(i, ` ${o.unit} `, msg);
    return w;
  };

  const set = (f: () => void) => {
    f();
    save();
    render();
  };

  // ---- the three forms ----
  const nameField = () => {
    const l = el("label", "name-field");
    const i = el("input");
    i.type = "text";
    i.maxLength = 60;
    i.placeholder = "optional";
    i.value = form.name;
    i.addEventListener("input", () => {
      form.name = i.value;
      save();
    });
    l.append("Name ", i);
    return l;
  };

  const renderRandom = () => {
    const p = el("div", "random");
    p.append(
      el("p", undefined, "Every setting is random. The preview shows this roll."),
      nameField(),
    );
    const go = button("big", "Generate a random world", "Enter");
    const again = button("small", "Roll again", "R");
    again.addEventListener("click", () => {
      reroll();
      refreshPreview(0);
    });
    go.addEventListener("click", () => {
      if (!rolled) reroll();
      void start(codeOf(rolled as Form, version), form.name || "Random world").then(() => {
        reroll();
        refreshPreview(0);
      });
    });
    p.append(go, " ", again);
    body.replaceChildren(p);
  };
  const reroll = () => {
    const f = clone(form);
    KEYS.forEach((k) => roll(f, k));
    rolled = f;
  };

  const renderCustom = () => {
    const f = form;
    const grid = el("div", "custom");
    const top = el("div", "custom-top");
    const reset = button("small", "Reset to defaults");
    reset.addEventListener("click", () =>
      set(() => {
        const name = form.name;
        form = clone(DEFAULT);
        form.name = name;
        roll(form, "seed");
      }),
    );
    const reroll = button("small", "Roll the dice again", "R");
    reroll.addEventListener("click", () => set(() => rollDice(form)));
    top.append(nameField(), reset, reroll);
    grid.append(top);

    const row1 = el("div", "custom-row");
    // (temperature and rain in one column, one above the other: user, 21 Dec)
    const climate = el("div", "custom-col climate");
    climate.append(
      group(
        "t",
        "Temperature",
        vslider({
          kind: "thermo",
          min: -30,
          max: 40,
          value: f.t,
          stepBy: 1,
          fmt: (v) => `${v} °C, ${tempWord(v).toLowerCase()}`,
          marks: [
            [-20, "−20 polar"],
            [-5, "−5 tundra"],
            [5, "5 boreal"],
            [12, "12 temperate"],
            [20, "20 warm"],
            [27, "27 tropical"],
          ],
          disabled: f.rnd.t,
          onChange: (v) => set(() => (form.t = v)),
        }),
        EXAMPLES[2],
      ),
      group(
        "p",
        "Rain",
        vslider({
          kind: "vial",
          min: 10,
          max: 6000,
          log: true,
          value: f.p,
          stepBy: 10,
          fmt: (v) => `${v} mm, ${rainWord(v)}`,
          marks: [
            [50, "50 desert"],
            [250, "250 dry"],
            [600, "600 steppe"],
            [1500, "1500 wet"],
            [3500, "3500 rainforest"],
          ],
          disabled: f.rnd.p,
          onChange: (v) => set(() => (form.p = v)),
        }),
        EXAMPLES[3],
      ),
    );
    // (the wind list beside the square, under the settings: user, 21 Dec)
    const widget = worldWidget();
    const winds = el("div", "ctl wind-box");
    winds.append(el("div", "ctl-head", "Winds"));
    const wl = widget.querySelector(".wind-list");
    if (wl) {
      // (the how-to sentence stays under the square, the list goes beside it)
      const help = wl.querySelector("p.count");
      if (help) widget.querySelector(".ctl")?.append(help);
      winds.append(wl);
    }
    const side = el("div", "custom-side");
    const cols = el("div", "custom-cols");
    side.append(cols, winds);
    row1.append(widget, side);
    cols.append(
      climate,
      (() => {
        const col = el("div", "custom-col");
        col.append(
          group("h", "Relief", numberInput({ value: f.h, min: 0, max: 5000, stepBy: 100, unit: "m", label: "Relief, m (the preview shows the real highest ground)", disabled: f.rnd.h, onChange: (v) => set(() => (form.h = v)) }), EXAMPLES[4]),
          group("a", "Tectonics", provinceList(f)),
          group("d", "Diversity", slider({ min: 0, max: 1, stepBy: 0.05, value: f.d, left: "uniform", right: "mosaic", disabled: f.rnd.d, onChange: (v) => set(() => (form.d = v)) }), EXAMPLES[0]),
          group("y", "Age mix", slider({ min: 0, max: 1, stepBy: 0.05, value: f.y, left: "one age", right: "mixed ages", disabled: f.rnd.y, onChange: (v) => set(() => (form.y = v)) }), EXAMPLES[1]),
          group("size", "Size", numberInput({ value: f.size, min: 10, max: MAX_KM, stepBy: 10, unit: "km", label: "Size, km a side", disabled: f.rnd.size, onChange: (v) => set(() => (form.size = v)) })),
          group("seed", "Seed", numberInput({ value: f.seed, min: 1, max: 999999999, stepBy: 1, unit: "", label: "Seed", disabled: f.rnd.seed, onChange: (v) => set(() => (form.seed = v)) })),
        );
        return col;
      })(),
    );
    grid.append(row1);
    body.replaceChildren(grid);
  };

  /** The tectonic provinces, listed like the winds (user, 21 Dec): each one's setting picked
   * or random, as many as the size allows; the first is the main one, holding the highest
   * ground. With the dice, the seed draws them all. */
  const provinceList = (f: Form) => {
    const box = el("div", "prov-list");
    if (f.rnd.a) {
      box.append(el("p", "count", "The seed picks how many and which."));
      return box;
    }
    const cap = provCap(f.size);
    const list = provList(f.a);
    if (!list.length) list.push("random");
    if (list.length > cap) list.length = cap;
    const store = () => (form.a = list.join("+"));
    list.forEach((v, k) => {
      const row = el("div", "prov-row");
      const s = el("select");
      s.setAttribute("aria-label", k ? `Province ${k + 1}` : "Main province");
      for (const [val, name] of SETTINGS) {
        const o = el("option", undefined, name);
        o.value = val;
        o.selected = val === v;
        s.append(o);
      }
      s.addEventListener("change", () =>
        set(() => {
          list[k] = s.value;
          store();
        }),
      );
      const rm = button("small", "×");
      rm.title = "Remove this province";
      rm.disabled = list.length < 2;
      rm.addEventListener("click", () =>
        set(() => {
          list.splice(k, 1);
          store();
        }),
      );
      row.append(el("span", "prov-name", k ? `${k + 1}.` : "Main"), s, rm);
      box.append(row);
    });
    const add = button("small", "+ Province");
    add.disabled = list.length >= cap;
    add.title = list.length >= cap ? `At most ${cap} at ${f.size} km` : "Add a province";
    add.addEventListener("click", () =>
      set(() => {
        list.push("random");
        store();
      }),
    );
    box.append(add, el("p", "count", `Up to ${cap} at this size.`));
    return box;
  };

  const renderCode = () => {
    const p = el("div", "from-code");
    const ta = el("textarea");
    ta.rows = 3;
    ta.placeholder = "G8_S400_R3_T10_P900_CW_W1_Acollision+auto_D0.6_Y0.5";
    ta.value = pasted;
    ta.setAttribute("aria-label", "World code");
    ta.addEventListener("input", () => {
      pasted = ta.value.replace(/\s+/g, "");
      refreshPreview(300);
    });
    p.append(
      el("p", undefined, "Paste a world code. The same code always makes the same world."),
      ta,
      nameField(),
    );
    body.replaceChildren(p);
    ta.focus();
  };

  const render = () => {
    for (const [k, b] of Object.entries(tabBtns)) b.setAttribute("aria-selected", String(k === mode));
    if (mode === "random") renderRandom();
    else if (mode === "custom") renderCustom();
    else renderCode();
    if (mode === "random" && !rolled) reroll();
    genBtn.hidden = mode === "random";
    pvImg.classList.toggle("in-widget", mode === "custom");
    pvTitle.textContent = mode === "custom" ? "World sheet" : "Preview, 1 km per pixel";
    refreshPreview();
  };
  const setMode = (m: typeof mode) => {
    mode = m;
    save();
    hideExample();
    render();
  };

  // ---- the queue ----
  let jobs: Job[] = [];
  const confirming = new Set<number>();
  const renderJobs = () => {
    root.classList.toggle("has-jobs", jobs.length > 0);
    right.replaceChildren(el("h4", undefined, "Worlds being made"));
    if (!jobs.length) right.append(el("p", "count", "None. Worlds you generate appear here with each step as it is made; you can keep using the library meanwhile."));
    for (const j of [...jobs].reverse()) {
      const card = el("div", `job job-${j.state}`);
      const head = el("div", "job-head");
      head.append(el("strong", undefined, j.label));
      const state = { waiting: "waiting", running: "being made", done: "done", failed: "failed", cancelled: "cancelled" }[j.state];
      head.append(el("span", "count", state));
      card.append(head, el("code", "job-code", j.code));
      if (j.state === "running" || j.state === "waiting") {
        const bar = el("div", "bar-out");
        const fill = el("div", "bar-in");
        fill.style.width = `${Math.round(j.progress * 100)}%`;
        bar.append(fill);
        const el_ = j.started ? (Date.now() - j.started) / 1000 : 0;
        const left = j.progress > 0.05 ? (el_ / j.progress) * (1 - j.progress) : Math.max(0, j.expected - el_);
        card.append(bar, el("p", "count", j.state === "running" ? `${Math.round(j.progress * 100)}% · ${minutes(el_)} so far · about ${minutes(left)} left` : `waits for the world before it · about ${minutes(j.expected)}`));
        if (j.stepLabel) card.append(el("p", "job-step", `${j.stepLabel}${j.sub ? ` — ${j.sub}` : ""}`));
        if (confirming.has(j.id)) {
          const yes = button("small", "Yes, cancel it");
          const no = button("small", "No, keep it");
          yes.addEventListener("click", () => {
            confirming.delete(j.id);
            void g?.genCancel(j.id);
          });
          no.addEventListener("click", () => {
            confirming.delete(j.id);
            renderJobs();
          });
          const q = el("p", "confirm", "Cancel this world? What it has made so far is removed. ");
          q.append(yes, " ", no);
          card.append(q);
        } else {
          const c = button("small", "Cancel");
          c.addEventListener("click", () => {
            confirming.add(j.id);
            renderJobs();
          });
          card.append(c);
        }
      }
      if (j.state === "done") {
        const open = button("small", "Open in the library");
        open.addEventListener("click", () => ctx.openWorld(j.code));
        const dis = button("small", "Clear");
        dis.addEventListener("click", () => void g?.genDismiss(j.id));
        card.append(el("p", "count", `Made in ${minutes(j.seconds ?? 0)}.`), open, " ", dis);
      }
      if (j.state === "failed" || j.state === "cancelled") {
        if (j.error) card.append(el("pre", "job-err", j.error));
        const retry = button("small", "Try again");
        retry.addEventListener("click", () => {
          void g?.genDismiss(j.id).then(() => start(j.code, j.label));
        });
        const dis = button("small", "Clear");
        dis.addEventListener("click", () => void g?.genDismiss(j.id));
        card.append(retry, " ", dis, " ", copyBtn(j.code));
      }
      // what each step made, as it comes
      for (const s of j.steps) {
        const d = el("details", "job-steps");
        d.open = j.state === "running";
        d.append(el("summary", undefined, s.label));
        if (s.image) {
          const im = el("img", "job-img");
          im.src = s.image;
          im.alt = s.label;
          d.append(im);
        }
        if (s.facts?.length) {
          const t = el("table", "facts");
          for (const [a, b] of s.facts) {
            const tr = el("tr");
            tr.append(el("th", undefined, a), el("td", undefined, b));
            t.append(tr);
          }
          d.append(t);
        }
        card.append(d);
      }
      right.append(card);
    }
  };
  let wasRunning = new Set<number>();
  const onJobs = (list: Job[]) => {
    const doneNow = list.filter((j) => j.state === "done" && wasRunning.has(j.id));
    wasRunning = new Set(list.filter((j) => j.state === "running" || j.state === "waiting").map((j) => j.id));
    jobs = list;
    // keep the open details as they are while a step runs: redraw only the queue column
    renderJobs();
    onBusy(busyText());
    if (doneNow.length) ctx.refresh();
  };
  const busyText = () => {
    const r = jobs.find((j) => j.state === "running");
    const w = jobs.filter((j) => j.state === "waiting").length;
    return r ? `Making “${r.label}” ${Math.round(r.progress * 100)}%${w ? ` · ${w} waiting` : ""}` : "";
  };
  const off = g?.onJobs(onJobs);
  void g?.genJobs().then(onJobs);

  render();

  return {
    onKey(ev: KeyboardEvent): boolean {
      const typing = ev.target instanceof HTMLInputElement || ev.target instanceof HTMLTextAreaElement || ev.target instanceof HTMLSelectElement;
      if (ev.key === "Escape") {
        if (!pop.hidden) {
          hideExample();
          return true;
        }
        if (confirming.size) {
          confirming.clear();
          renderJobs();
          return true;
        }
        if (typing) {
          (ev.target as HTMLElement).blur();
          return true;
        }
        return false;
      }
      if (typing) {
        if (ev.key === "Enter" && ev.target instanceof HTMLTextAreaElement && !genBtn.disabled) {
          ev.preventDefault();
          genBtn.click();
          return true;
        }
        return true;
      }
      if (ev.key === "1" || ev.key === "2" || ev.key === "3") {
        setMode((["random", "custom", "code"] as const)[Number(ev.key) - 1]);
        return true;
      }
      if (ev.key.toUpperCase() === "R" && mode !== "code") {
        if (mode === "random") {
          reroll();
          refreshPreview(0);
        } else set(() => rollDice(form));
        return true;
      }
      if (ev.key === "Enter") {
        if (mode === "random") (body.querySelector("button.big") as HTMLButtonElement | null)?.click();
        else if (!genBtn.disabled) genBtn.click();
        return true;
      }
      return true;
    },
    shown() {
      render();
    },
    busy: busyText,
    dispose() {
      off?.();
      clearTimeout(pvTimer);
      root.remove();
    },
  };
}
