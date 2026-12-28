// The settings: kept on this computer (local storage), applied at once, and the window that
// changes them, opened from the title screen and from the sandbox. Only what already works is
// shown (user, 23 Dec, TRANSMISSION 492); the place of the boxes, the fonts and the keys join it
// with the game screen.
import { api } from "./api";
import { applyLook, BORDER_COLOURS, borderSwatch, DEFAULT_LOOK, tape, TAPE_COLOURS, TEXT_COLOURS, type Look } from "./look";
import type { DepthStyle, FogPattern, ShadowStyle } from "./skymap";

export interface Settings extends Look {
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
}
type Colour = keyof Look | "fog" | "fogInk";

const SHADOWS: [string, ShadowStyle][] = [
  ["Flat", "flat"],
  ["Cast", "cast"],
];
const SUNLIT: [string, Settings["sunlit"]][] = [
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
const SIZE = { min: 70, max: 130, step: 5 };
const VIVID = { min: 0, max: 200, step: 10 };
const DEFAULTS: Settings = { ...DEFAULT_LOOK, size: 100, shadows: "flat", sunlit: "on", skyShade: "off", saturation: 100, fog: "#efe6d2", fogPattern: "none", fogInk: "#d7cbb2" };
const STORE = "settings";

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
  for (const k of ["text", "border", "tape", "fog", "fogInk"] as const) {
    const c = raw[k];
    if (typeof c === "string" && (/^#[0-9a-f]{6}$/i.test(c) || (k === "border" && c === ""))) out[k] = c;
  }
  if (typeof raw.size === "number" && raw.size >= SIZE.min && raw.size <= SIZE.max) out.size = raw.size;
  if (SHADOWS.some(([, id]) => id === raw.shadows)) out.shadows = raw.shadows as ShadowStyle;
  if (SUNLIT.some(([, id]) => id === raw.sunlit)) out.sunlit = raw.sunlit as Settings["sunlit"];
  if (DEPTHS.some(([, id]) => id === raw.skyShade)) out.skyShade = raw.skyShade as DepthStyle;
  if (typeof raw.saturation === "number" && raw.saturation >= VIVID.min && raw.saturation <= VIVID.max) out.saturation = raw.saturation;
  if (FOG_PATTERNS.some(([, id]) => id === raw.fogPattern)) out.fogPattern = raw.fogPattern as FogPattern;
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

const el = <K extends keyof HTMLElementTagNameMap>(tag: K, cls?: string, text?: string) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
};

/** Opens the settings window over the page; everything behind it waits until it closes. */
export function openSettings(root: HTMLElement): void {
  if (root.querySelector(".settings-over")) return;
  const before = document.activeElement as HTMLElement | null;
  const behind = [...root.children].filter((e): e is HTMLElement => e instanceof HTMLElement && !e.inert);
  for (const e of behind) e.inert = true;

  const over = el("div", "settings-over");
  const box = el("section", "box settings");
  box.setAttribute("role", "dialog");
  box.setAttribute("aria-modal", "true");
  box.setAttribute("aria-label", "Settings");
  const rows = el("div", "well");
  const row = (name: string, ...parts: HTMLElement[]) => {
    const r = el("div", "set-row");
    r.append(el("span", undefined, name), ...parts);
    rows.append(r);
  };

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
  if (api()) row("Interface size", sizeBox);

  // a choice between a few named keys
  const choice = <K extends "shadows" | "sunlit" | "skyShade" | "fogPattern">(key: K, name: string, list: [string, Settings[K]][]) => {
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
  refresh.push(
    choice("shadows", "Map shadows", SHADOWS),
    choice("sunlit", "Sunlit slopes", SUNLIT),
    choice("skyShade", "Depth shading", DEPTHS),
  );
  row("Ground colours", vividBox);
  refresh.push(
    swatches("fog", "Fog of war", FOGS, (c) => c),
    choice("fogPattern", "Fog pattern", FOG_PATTERNS),
    swatches("fogInk", "Pattern colour", FOG_INKS, (c) => c),
  );
  const inkRow = rows.lastElementChild as HTMLElement;

  const foot = el("div", "set-foot");
  const button = (label: string, key: string, run: () => void) => {
    const b = el("button", "key-btn");
    b.type = "button";
    b.append(el("span", undefined, label));
    if (key) b.append(el("span", "key", key));
    b.addEventListener("click", run);
    foot.append(b);
  };
  button("Default values", "", () => update({ ...DEFAULTS }));
  button("Close", "Esc", () => close());
  box.append(tape("Settings"), rows, foot);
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
    if (ev.key === "Escape") {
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
  (rows.querySelector("button[aria-pressed='true']") as HTMLElement | null ?? size).focus();
}
