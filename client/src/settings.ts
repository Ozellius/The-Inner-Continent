// The settings: kept on this computer (local storage), applied at once, and the window that
// changes them, opened from the title screen and from the sandbox. Only what already works is
// shown (user, 23 Dec, TRANSMISSION 492).
import { api } from "./api";
import { KEYS, keyChip, readKeys, rebind } from "./keys";
import { applyLook, BORDER_COLOURS, borderSwatch, DEFAULT_LOOK, tape, TAPE_COLOURS, TEXT_COLOURS, type Look } from "./look";
import type { DepthStyle, FogPattern, ShadowStyle } from "./skymap";

/** The boxes of the game's interface (gameui.ts). */
const BOXES = ["env", "legend", "status", "cond", "seen", "act", "route", "btns"] as const;
export type BoxId = (typeof BOXES)[number];
/** Where a box lies: from its nearest side, px. */
export interface BoxPlace {
  x: "left" | "middle" | "right";
  dx: number;
  y: "top" | "bottom";
  dy: number;
}
export type BoxPlaces = Partial<Record<BoxId, BoxPlace>>;

export interface Settings extends Look {
  /** The interface font. */
  font: string;
  /** Interface size, percent. */
  size: number;
  /** How the sun's shadows are drawn on the map: even tones, or as the sun casts them. */
  shadows: ShadowStyle;
  /** The slopes most turned to the sun drawn brighter, the twin of the shadows. */
  sunlit: "on" | "off";
  /** Hollows drawn darker than open ground, whatever the light. (Not "hollows", its name while it
   * was on by default: that default is kept in the players' settings.) */
  skyShade: DepthStyle;
  /** How vivid the ground's colours are, percent of the map as drawn. */
  saturation: number;
  /** The ground never seen, on the explorer's map: its colour, its pattern, the pattern's colour. */
  fog: string;
  fogPattern: FogPattern;
  fogInk: string;
  /** The colour of the explorer's cross, which is also the third ink of the notes; whether the
   * great places without a name say so. */
  cross: string;
  unnamed: "on" | "off";
  /** When the rapids and the portages show: with a boat on the rig, near the water, or always. */
  waterSigns: "boat" | "near" | "always";
  /** How many triggers may set off a passing thought, and how it is written over the map; the
   * pop-ups of the statuses. */
  thoughts: "often" | "sometimes" | "rare" | "off";
  popups: "on" | "off";
  outline: "thin" | "thick" | "shade" | "strip" | "cream" | "tape";
  letters: "upright" | "italic" | "light" | "medium" | "bold" | "large";
  /** The boxes moved by hand (boxes.ts); the others keep the place they have at first. */
  places: BoxPlaces;
  /** The keys changed by the player, by action (keys.ts). */
  keys: Record<string, string>;
}
type Colour = keyof Look | "fog" | "fogInk" | "cross";

/** The interface fonts (user, 28 Dec): every letter as wide as the others, for the read-outs. */
const FONTS = ["IBM Plex Mono", "Roboto Mono", "JetBrains Mono", "Share Tech Mono"];
const SHADOWS: [string, ShadowStyle][] = [
  ["Flat", "flat"],
  ["Cast", "cast"],
];
const THOUGHTS: [string, Settings["thoughts"]][] = [
  ["Often", "often"],
  ["Sometimes", "sometimes"],
  ["Rare", "rare"],
  ["Off", "off"],
];
/** (style.css draws them; user, 30 Dec: thick outline, medium italic at first) */
const OUTLINES: [string, Settings["outline"]][] = [
  ["Thin", "thin"],
  ["Thick", "thick"],
  ["Shade", "shade"],
  ["Strip", "strip"],
  ["Cream", "cream"],
  ["Tape", "tape"],
];
const LETTERS: [string, Settings["letters"]][] = [
  ["Upright", "upright"],
  ["Italic", "italic"],
  ["Light", "light"],
  ["Medium", "medium"],
  ["Bold", "bold"],
  ["Large", "large"],
];
const WATER_SIGNS: [string, Settings["waterSigns"]][] = [
  ["With a boat", "boat"],
  ["Near water", "near"],
  ["Always", "always"],
];
const ON_OFF: [string, "on" | "off"][] = [
  ["On", "on"],
  ["Off", "off"],
];
const DEPTHS: [string, DepthStyle][] = [
  ["Off", "off"],
  ["Half-soft", "half"],
  ["Soft", "soft"],
];
const FOGS: [string, string][] = [
  ["Paper", "#efe6d2"],
  ["White", "#f8f6f0"],
  ["Sand", "#dccba6"],
  ["Grey", "#c4c3bd"],
  ["Blue-grey", "#a7b4bf"],
  ["Slate", "#3c444c"],
];
const FOG_PATTERNS: [string, FogPattern][] = [
  ["None", "none"],
  ["Hachures", "hachures"],
  ["Crossed", "crossed"],
  ["Dots", "dots"],
  ["Grain", "grain"],
];
const FOG_INKS: [string, string][] = [
  ["Dark paper", "#d7cbb2"],
  ["White", "#f8f6f0"],
  ["Brown", "#a8845c"],
  ["Grey", "#8f8d86"],
  ["Blue", "#6f9ab8"],
  ["Orange", "#e8762c"],
  ["Graphite", "#2b2f33"],
];
const CROSSES: [string, string][] = [
  ["Red", "#c0182a"],
  ["Magenta", "#b5178f"],
  ["Violet", "#6a35c2"],
  ["Blue", "#1f55c4"],
  ["Teal", "#0c6f73"],
  ["Brown", "#7a3d12"],
  ["Black", "#1b1a18"],
];
const SIZE = { min: 70, max: 130, step: 5 };
const VIVID = { min: 0, max: 200, step: 10 };
const DEFAULTS: Settings = { ...DEFAULT_LOOK, font: FONTS[0], size: 100, shadows: "flat", sunlit: "on", skyShade: "off", saturation: 100, fog: "#efe6d2", fogPattern: "none", fogInk: "#d7cbb2", cross: CROSSES[0][1], unnamed: "on", waterSigns: "boat", thoughts: "often", outline: "thick", letters: "medium", popups: "on", places: {}, keys: {} };
/** The pages of the window, and what the default values of each bring back. */
const PAGES = {
  Interface: ["text", "border", "tape", "font", "size", "places"],
  Map: ["shadows", "sunlit", "skyShade", "saturation", "fog", "fogPattern", "fogInk"],
  Signs: ["cross", "unnamed", "waterSigns"],
  Texts: ["thoughts", "outline", "letters", "popups"],
  Keys: ["keys"],
} as const satisfies Record<string, readonly (keyof Settings)[]>;
type Page = keyof typeof PAGES;
const STORE = "settings";

function readPlaces(raw: unknown): BoxPlaces {
  const out: BoxPlaces = {};
  if (!raw || typeof raw !== "object") return out;
  for (const id of BOXES) {
    const p = (raw as Record<string, unknown>)[id] as Partial<BoxPlace> | null | undefined;
    if (!p || !["left", "middle", "right"].includes(String(p.x)) || !["top", "bottom"].includes(String(p.y))) continue;
    if (Number.isFinite(p.dx) && Number.isFinite(p.dy)) out[id] = { x: p.x, dx: p.dx, y: p.y, dy: p.dy } as BoxPlace;
  }
  return out;
}

/** The settings of a stored text; anything missing or broken takes its default. */
function read(text: string | null): Settings {
  const out = { ...DEFAULTS };
  let raw: Partial<Record<keyof Settings, unknown>> = {};
  try {
    const v: unknown = JSON.parse(text ?? "{}");
    if (v && typeof v === "object") raw = v;
  } catch {
    // broken: the defaults
  }
  for (const k of ["text", "border", "tape", "fog", "fogInk", "cross"] as const) {
    const c = raw[k];
    if (typeof c === "string" && (/^#[0-9a-f]{6}$/i.test(c) || (k === "border" && c === ""))) out[k] = c;
  }
  if (typeof raw.size === "number" && raw.size >= SIZE.min && raw.size <= SIZE.max) out.size = raw.size;
  if (SHADOWS.some(([, id]) => id === raw.shadows)) out.shadows = raw.shadows as ShadowStyle;
  for (const k of ["sunlit", "popups", "unnamed"] as const) if (raw[k] === "on" || raw[k] === "off") out[k] = raw[k];
  if (WATER_SIGNS.some(([, id]) => id === raw.waterSigns)) out.waterSigns = raw.waterSigns as Settings["waterSigns"];
  if (THOUGHTS.some(([, id]) => id === raw.thoughts)) out.thoughts = raw.thoughts as Settings["thoughts"];
  if (OUTLINES.some(([, id]) => id === raw.outline)) out.outline = raw.outline as Settings["outline"];
  if (LETTERS.some(([, id]) => id === raw.letters)) out.letters = raw.letters as Settings["letters"];
  if (DEPTHS.some(([, id]) => id === raw.skyShade)) out.skyShade = raw.skyShade as DepthStyle;
  if (typeof raw.saturation === "number" && raw.saturation >= VIVID.min && raw.saturation <= VIVID.max) out.saturation = raw.saturation;
  if (FOG_PATTERNS.some(([, id]) => id === raw.fogPattern)) out.fogPattern = raw.fogPattern as FogPattern;
  if (FONTS.includes(String(raw.font))) out.font = String(raw.font);
  out.places = readPlaces(raw.places);
  out.keys = readKeys(raw.keys);
  return out;
}

let current: Settings = DEFAULTS;

/** The settings in use; "settings" is sent to the window when they change. */
export const settings = (): Readonly<Settings> => current;

function apply(): void {
  applyLook(current);
  api()?.zoom(current.size / 100);
  // (the big paper map: style.css)
  document.documentElement.style.setProperty("--vivid", String(current.saturation / 100));
  document.documentElement.style.setProperty("--ui", `"${current.font}", ui-monospace, monospace`);
  // (the thoughts over the map: style.css)
  document.documentElement.dataset.outline = current.outline;
  document.documentElement.dataset.letters = current.letters;
  window.dispatchEvent(new Event("settings"));
}

/** Reads the kept settings and puts them on the page (once, at the start). */
export function loadSettings(): void {
  let text: string | null = null;
  try {
    text = localStorage.getItem(STORE);
  } catch {
    // no storage: the defaults
  }
  current = read(text);
  apply();
}

function change(part: Partial<Settings>): void {
  current = { ...current, ...part };
  try {
    localStorage.setItem(STORE, JSON.stringify(current));
  } catch {
    // no storage: kept until the game closes
  }
  apply();
}

/** Keeps the places of the boxes. */
export const keepPlaces = (places: BoxPlaces): void => change({ places });

const el = <K extends keyof HTMLElementTagNameMap>(tag: K, cls?: string, text?: string) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
};

/** Opens the settings window over the page; everything behind it waits until it closes. `move`
 * lets the player move the boxes of the game's interface, where it is on the screen. */
export function openSettings(root: HTMLElement, move?: (done: () => void) => void): void {
  if (root.querySelector(".settings-over")) return;
  const before = document.activeElement as HTMLElement | null;
  const behind = [...root.children].filter((e): e is HTMLElement => e instanceof HTMLElement && !e.inert);
  for (const e of behind) e.inert = true;

  const over = el("div", "settings-over");
  const box = el("section", "box settings");
  box.setAttribute("role", "dialog");
  box.setAttribute("aria-modal", "true");
  box.setAttribute("aria-label", "Settings");
  // the pages, one shown at a time
  const pages = new Map<Page, { tab: HTMLButtonElement; rows: HTMLElement }>();
  const tabs = el("div", "set-tabs");
  tabs.setAttribute("role", "tablist");
  let shown: Page = "Interface";
  let rows = el("div");
  const page = (name: Page) => {
    rows = el("div", "well set-page");
    rows.setAttribute("role", "tabpanel");
    rows.setAttribute("aria-label", name);
    const tab = el("button", "tab", name);
    tab.type = "button";
    tab.setAttribute("role", "tab");
    tab.addEventListener("click", () => turn(name));
    tabs.append(tab);
    pages.set(name, { tab, rows });
  };
  const turn = (name: Page) => {
    listen(null);
    shown = name;
    for (const [n, p] of pages) {
      p.rows.hidden = n !== name;
      p.tab.setAttribute("aria-selected", String(n === name));
      p.tab.tabIndex = n === name ? 0 : -1;
    }
  };
  tabs.addEventListener("keydown", (ev) => {
    const names = [...pages.keys()];
    const by = ev.key === "ArrowRight" ? 1 : ev.key === "ArrowLeft" ? -1 : 0;
    if (!by) return;
    ev.preventDefault();
    turn(names[(names.indexOf(shown) + by + names.length) % names.length]);
    pages.get(shown)?.tab.focus();
  });
  const row = (name: string, ...parts: HTMLElement[]) => {
    const r = el("div", "set-row");
    r.append(el("span", undefined, name), ...parts);
    rows.append(r);
  };

  /** A title over the rows that go together. */
  const part = (name: string) => rows.append(el("h4", undefined, name));

  // a colour: the proposed ones, or any other
  const swatches = (key: Colour, name: string, list: [string, string][], shown: (c: string) => string) => {
    const wrap = el("div", "swatches");
    wrap.dataset.set = key;
    const buttons = list.map(([label, c]) => {
      const b = el("button");
      b.type = "button";
      b.title = label;
      b.setAttribute("aria-label", `${name}: ${label}`);
      b.addEventListener("click", () => update({ [key]: c }));
      wrap.append(b);
      return [b, c] as const;
    });
    const other = el("label", "key-btn");
    const dot = el("i");
    const input = el("input");
    input.type = "color";
    input.setAttribute("aria-label", `${name}: another colour`);
    input.addEventListener("change", () => update({ [key]: input.value }));
    other.append(dot, "Other", input);
    wrap.append(other);
    row(name, wrap);
    return () => {
      const now = current[key];
      for (const [b, c] of buttons) {
        b.style.background = shown(c);
        b.setAttribute("aria-pressed", String(c === now));
      }
      other.classList.toggle("on", !list.some(([, c]) => c === now));
      dot.style.background = shown(now);
      input.value = now || borderSwatch("");
    };
  };
  page("Interface");
  part("Colours");
  const refresh = [
    swatches("text", "Text colour", TEXT_COLOURS, (c) => c),
    swatches("border", "Border colour", BORDER_COLOURS, borderSwatch),
    swatches("tape", "Label colour", TAPE_COLOURS, (c) => c),
  ];

  // the size applies when the cursor is let go, so the slider never slides away under it
  const size = el("input", "size");
  size.type = "range";
  size.min = String(SIZE.min);
  size.max = String(SIZE.max);
  size.step = String(SIZE.step);
  size.setAttribute("aria-label", "Interface size, percent");
  const shownSize = el("span", "size-val");
  size.addEventListener("input", () => (shownSize.textContent = `${size.value} %`));
  size.addEventListener("change", () => update({ size: Number(size.value) }));
  const sizeBox = el("div", "size-row");
  sizeBox.append(size, shownSize);
  // how vivid the ground is: seen at once on the map behind
  const vivid = el("input", "size");
  vivid.type = "range";
  [vivid.min, vivid.max, vivid.step] = [VIVID.min, VIVID.max, VIVID.step].map(String);
  vivid.setAttribute("aria-label", "Ground colour saturation, percent");
  const shownVivid = el("span", "size-val");
  vivid.addEventListener("input", () => update({ saturation: Number(vivid.value) }));
  const vividBox = el("div", "size-row");
  vividBox.append(vivid, shownVivid);

  // the font, each written in itself
  const fonts = el("div", "swatches");
  fonts.dataset.set = "font";
  for (const f of FONTS) {
    const b = el("button", "key-btn", f);
    b.type = "button";
    b.style.fontFamily = `"${f}"`;
    b.addEventListener("click", () => update({ font: f }));
    fonts.append(b);
    refresh.push(() => {
      b.classList.toggle("on", f === current.font);
      b.setAttribute("aria-pressed", String(f === current.font));
    });
  }
  part("Text and boxes");
  row("Interface font", fonts);
  if (api()) row("Interface size", sizeBox);

  // the places of the boxes: moved over the map itself, then back here
  const places = el("div", "swatches");
  const placesBtn = (label: string, run: () => void) => {
    const b = el("button", "key-btn", label);
    b.type = "button";
    b.addEventListener("click", () => b.ariaDisabled !== "true" && run());
    places.append(b);
    return b;
  };
  const moveBtn = placesBtn("Move the boxes", () => {
    close();
    move?.(() => openSettings(root, move));
  });
  if (!move) {
    moveBtn.ariaDisabled = "true";
  }
  row("Boxes", places);
  const resetBtn = placesBtn("Reset places", () => update({ places: {} }));
  if (!move) places.append(el("span", "set-aside", "moved over an open map"));
  refresh.push(() => (resetBtn.ariaDisabled = String(!Object.keys(current.places).length)));

  // a choice between a few named keys
  const choice = <K extends "shadows" | "sunlit" | "unnamed" | "skyShade" | "fogPattern" | "waterSigns" | "thoughts" | "popups" | "outline" | "letters">(key: K, name: string, list: [string, Settings[K]][]) => {
    const wrap = el("div", "swatches");
    wrap.dataset.set = key;
    const buttons = list.map(([label, id]) => {
      const b = el("button", "key-btn", label);
      b.type = "button";
      b.addEventListener("click", () => update({ [key]: id }));
      wrap.append(b);
      return [b, id] as const;
    });
    row(name, wrap);
    return () => {
      for (const [b, id] of buttons) {
        b.classList.toggle("on", id === current[key]);
        b.setAttribute("aria-pressed", String(id === current[key]));
      }
    };
  };
  page("Map");
  part("Light and colours");
  refresh.push(
    choice("shadows", "Map shadows", SHADOWS),
    choice("sunlit", "Sunlit slopes", ON_OFF),
    choice("skyShade", "Depth shading", DEPTHS),
  );
  row("Ground colours", vividBox);
  part("Fog of war");
  refresh.push(
    swatches("fog", "Fog of war", FOGS, (c) => c),
    choice("fogPattern", "Fog pattern", FOG_PATTERNS),
    swatches("fogInk", "Pattern colour", FOG_INKS, (c) => c),
  );
  const inkRow = rows.lastElementChild as HTMLElement;

  page("Signs");
  refresh.push(
    swatches("cross", "Your cross, your ink", CROSSES, (c) => c),
    choice("unnamed", "Unnamed places", ON_OFF),
    choice("waterSigns", "Rapids, portages", WATER_SIGNS),
  );

  page("Texts");
  part("Thoughts");
  refresh.push(choice("thoughts", "How often", THOUGHTS), choice("outline", "Outline", OUTLINES), choice("letters", "Letters", LETTERS));
  const sample = el("div", "set-thought");
  sample.append(el("div", "thought", "Rain on the hood. That drumming sound."));
  row("Over the map", sample);
  part("Statuses");
  refresh.push(choice("popups", "Pop-ups", ON_OFF));

  // the keys: a click on one, then the new key; an action whose key is taken gets the old one
  page("Keys");
  const HELP = "Click a key, then press the new one.";
  const told = el("p", "set-note", HELP);
  told.setAttribute("role", "status");
  const lists = el("div", "set-keys");
  let waiting: { id: string; name: string; button: HTMLButtonElement } | null = null;
  const listen = (next: typeof waiting, say = HELP) => {
    waiting?.button.classList.remove("on");
    waiting = next;
    next?.button.classList.add("on");
    told.textContent = next ? `${next.name}: press its new key, or Esc to leave it as it is.` : say;
  };
  for (const group of new Set(KEYS.map((k) => k.group))) {
    const g = el("div");
    g.append(el("h4", undefined, group));
    for (const { id, name } of KEYS.filter((k) => k.group === group)) {
      const line = el("div", "set-key");
      const b = el("button", "key-btn");
      b.type = "button";
      b.dataset.rebind = id;
      b.setAttribute("aria-label", `Key of ${name}`);
      b.append(keyChip(id));
      b.addEventListener("click", () => listen({ id, name, button: b }));
      line.append(el("span", undefined, name), b);
      g.append(line);
    }
    lists.append(g);
  }
  rows.append(told, lists);
  /** The key pressed while an action waits for one. */
  const give = (ev: KeyboardEvent) => {
    // (the key that chose the action may still be held)
    if (!waiting || ev.repeat || /^(Shift|Control|Alt|AltGraph|Meta)$/.test(ev.key)) return;
    const { id, name } = waiting;
    if (ev.key === "Escape") return listen(null);
    const done = rebind(id, ev);
    if (!done) {
      told.textContent = `${name}: this key cannot be used, press another one.`;
      return;
    }
    update({ keys: done.keys });
    listen(null, done.other ? `${done.other.name} had this key: the two are swapped.` : HELP);
  };

  const foot = el("div", "set-foot");
  const button = (label: string, key: string, run: () => void) => {
    const b = el("button", "key-btn");
    b.type = "button";
    b.append(el("span", undefined, label));
    if (key) b.append(el("span", "key", key));
    b.addEventListener("click", run);
    foot.append(b);
  };
  button("Default values", "", () => {
    listen(null);
    update(Object.fromEntries(PAGES[shown].map((k) => [k, DEFAULTS[k]])));
  });
  button("Close", "Esc", () => close());
  const book = el("div", "set-pages");
  book.append(...[...pages.values()].map((p) => p.rows));
  box.append(tape("Settings"), tabs, book, foot);
  over.append(box);
  root.append(over);

  function update(part?: Partial<Settings>): void {
    if (part) change(part);
    for (const f of refresh) f();
    size.value = String(current.size);
    // without a pattern its colour changes nothing
    inkRow.inert = current.fogPattern === "none";
    shownSize.textContent = `${current.size} %`;
    vivid.value = String(current.saturation);
    shownVivid.textContent = `${current.saturation} %`;
  }
  // the keys of the screen behind must not run while this window is open
  const onKey = (ev: KeyboardEvent) => {
    if (waiting) {
      ev.preventDefault();
      ev.stopImmediatePropagation();
      give(ev);
    } else if (ev.key === "Escape") {
      ev.preventDefault();
      ev.stopImmediatePropagation();
      close();
    } else if (!(ev.target instanceof Node && over.contains(ev.target))) ev.stopImmediatePropagation();
  };
  const hold = (ev: KeyboardEvent) => ev.stopPropagation();
  window.addEventListener("keydown", onKey, true);
  over.addEventListener("keydown", hold);
  function close(): void {
    window.removeEventListener("keydown", onKey, true);
    over.remove();
    for (const e of behind) e.inert = false;
    before?.focus();
  }
  update();
  turn(shown);
  (pages.get(shown)?.rows.querySelector("button[aria-pressed='true']") as HTMLElement | null ?? size).focus();
}
