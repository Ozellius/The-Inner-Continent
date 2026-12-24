// The interface's look (design "Zone detector", TRANSMISSION 496 to 499): grimy plastic casing
// with thin borders, keys in relief, dark screens and titles on worn label tape. The textures
// are drawn here in large pixels from a few shades, so any text, border or tape colour chosen
// in Settings gives a whole new casing. The parts themselves are in look.css.

/** What the player chooses (settings.ts keeps it). */
export interface Look {
  text: string;
  /** Only its hue is used: the casing stays dark. "" is the first grey-green. */
  border: string;
  tape: string;
}

export const TEXT_COLOURS: [string, string][] = [
  ["Gold", "#f7cf46"],
  ["Light red", "#ff9c8a"],
  ["Orange", "#ffa552"],
  ["Green", "#9fdc7c"],
  ["Cyan", "#86dfe4"],
  ["White", "#ece9de"],
];
export const BORDER_COLOURS: [string, string][] = [
  ["Grey-green", ""],
  ["Graphite", "#62656a"],
  ["Blue", "#3c5f8c"],
  ["Rust", "#8c4a2a"],
  ["Olive", "#77702a"],
  ["Plum", "#6a4a78"],
];
export const TAPE_COLOURS: [string, string][] = [
  ["Cream", "#e2dac0"],
  ["Acid yellow", "#d8e619"],
  ["Orange", "#f08a24"],
  ["Red", "#a3261b"],
  ["Green", "#5f9c3c"],
  ["Blue", "#2f6fae"],
  ["Black", "#1b1e20"],
];
export const DEFAULT_LOOK: Look = { text: "#f7cf46", border: "", tape: "#e2dac0" };

// ---- colours ----
type Ramp = readonly string[]; // six shades, dark to light
const PLASTIC: Ramp = ["#0b0d0b", "#1b201c", "#2b322c", "#3a433b", "#545f54", "#7a8578"];
const KEYS: Ramp = ["#090a09", "#161916", "#232824", "#303631", "#525a53", "#7f8a7f"];

const clamp = (v: number, a: number, b: number) => Math.min(Math.max(v, a), b);
const mod = (a: number, n: number) => ((a % n) + n) % n;
/** The red, green and blue of a colour, 0 to 255. */
export const rgb = (h: string) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
const toHex = (c: number[]) => `#${c.map((v) => Math.round(clamp(v, 0, 255)).toString(16).padStart(2, "0")).join("")}`;
const mix = (a: string, b: string, t: number) => {
  const [p, q] = [rgb(a), rgb(b)];
  return toHex(p.map((v, i) => v + (q[i] - v) * t));
};
function hsl(h: string): [number, number, number] {
  const [r, g, b] = rgb(h).map((v) => v / 255);
  const [hi, lo] = [Math.max(r, g, b), Math.min(r, g, b)];
  const [l, d] = [(hi + lo) / 2, hi - lo];
  if (!d) return [0, 0, l];
  const hue = hi === r ? mod((g - b) / d, 6) : hi === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [hue * 60, d / (1 - Math.abs(2 * l - 1)), l];
}
function fromHsl(h: number, s: number, l: number): string {
  const a = s * Math.min(l, 1 - l);
  const f = (n: number) => {
    const k = mod(n + h / 30, 12);
    return 255 * (l - a * Math.max(-1, Math.min(k - 3, 9 - k, 1)));
  };
  return toHex([f(0), f(8), f(4)]);
}
/** Relative luminance (WCAG), 0 to 1. */
export function luminance(h: string): number {
  const [r, g, b] = rgb(h).map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}
/** A text colour too dark to read on its screen is made lighter. */
export function readable(c: string): string {
  const [h, s, l] = hsl(c);
  let out = c;
  for (let k = l; luminance(out) < 0.34 && k < 0.97; ) out = fromHsl(h, s, (k += 0.02));
  return out;
}
/** The shades of a casing in the hue of `c`, as dark as the first ones. */
const tint = (ramp: Ramp, c: string): Ramp => {
  if (!c) return ramp;
  const [h, s] = hsl(c);
  return ramp.map((x) => fromHsl(h, Math.min(s, 0.5) * 0.8, hsl(x)[2]));
};
/** The colour of a border swatch in Settings. */
export const borderSwatch = (c: string): string => tint(PLASTIC, c)[4];
const lightLetters = (tape: string) => luminance(tape) < 0.31;

// ---- textures: value noise reduced to the few shades of a ramp ----
const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5].map((v) => v / 16 - 0.47);
const dither = (x: number, y: number) => BAYER[(y & 3) * 4 + (x & 3)];
const hash = (x: number, y: number, s: number) => {
  let h = (x * 374761393 + y * 668265263 + s * 2147483647) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const smooth = (t: number) => t * t * (3 - 2 * t);
/** Value noise that repeats every `px` by `py` steps. */
function noise(x: number, y: number, px: number, py: number, s: number): number {
  const [i, j] = [Math.floor(x), Math.floor(y)];
  const [u, v] = [smooth(x - i), smooth(y - j)];
  const g = (a: number, b: number) => hash(mod(a, px), mod(b, py), s);
  return (g(i, j) * (1 - u) + g(i + 1, j) * u) * (1 - v) + (g(i, j + 1) * (1 - u) + g(i + 1, j + 1) * u) * v;
}
const SIDE = 64; // side of a repeating texture, in its own pixels
function layers(x: number, y: number, f: number, s: number): number {
  let [v, a, t] = [0, 0.5, 0];
  for (let k = 0; k < 3; k++, a /= 2, f *= 2) {
    v += a * noise((x * f) / SIDE, (y * f) / SIDE, f, f, s + k * 17);
    t += a;
  }
  return v / t;
}

/** A picture of w by h pixels, each `size` screen pixels wide, as a CSS image. */
function picture(w: number, h: number, size: number, colour: (x: number, y: number) => string | undefined): string {
  const small = document.createElement("canvas");
  small.width = w;
  small.height = h;
  const g = small.getContext("2d") as CanvasRenderingContext2D;
  const im = g.createImageData(w, h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const c = colour(x, y);
      if (c) im.data.set([...rgb(c), 255], (y * w + x) * 4);
    }
  }
  g.putImageData(im, 0, 0);
  const out = document.createElement("canvas");
  out.width = w * size;
  out.height = h * size;
  const q = out.getContext("2d") as CanvasRenderingContext2D;
  q.imageSmoothingEnabled = false;
  q.drawImage(small, 0, 0, out.width, out.height);
  return `url(${out.toDataURL()})`;
}

/** Moulded plastic: fine grain and worn spots. */
const plastic = (ramp: Ramp, strength: number, size: number) =>
  picture(SIDE, SIDE, size, (x, y) => {
    const v = (hash(x, y, 5) - 0.5) * 0.9 + (layers(x, y, 5, 6) > 0.66 ? -0.7 : 0);
    return ramp[clamp(Math.round(2 + v * strength + dither(x, y) * 0.7), 0, 5)];
  });
/** Woven felt, for the tray a map lies in. */
const felt = (ramp: Ramp) =>
  picture(SIDE, SIDE, 2, (x, y) => {
    const v = ((x + y) & 1 ? -0.35 : 0.35) + (layers(x, y, 4, 2) - 0.5);
    return mix(ramp[clamp(Math.round(1 + v * 0.8 + dither(x, y) * 0.5), 0, 5)], "#000000", 0.2);
  });

/** Slice of a border picture, in screen pixels (look.css uses the same number). */
const SLICE = 10;
/** A border picture: a dark line, a lit or shaded edge, then `inner` more rows. */
function border(ramp: Ramp, edges: string, sunken: boolean): string {
  const c = SLICE / 2;
  const n = 2 * c + 16;
  return picture(n, n, 2, (x, y) => {
    const [X, Y] = [n - 1 - x, n - 1 - y];
    const [dx, dy] = [Math.min(x, X), Math.min(y, Y)];
    if (dx + dy < 1) return undefined;
    const lit = (Math.min(x, y) < Math.min(X, Y) || (Math.min(x, y) === Math.min(X, Y) && y < x)) !== sunken;
    switch (edges[Math.min(dx, dy)]) {
      case "o":
        return ramp[0];
      case "h":
        return ramp[lit ? 5 : 1];
      case "i":
        return ramp[lit ? 4 : 2];
      default:
        return undefined;
    }
  });
}

/** A strip of label tape: ends cut with pinking shears, creases, grime, scuffs and one corner
 * that has come unstuck. `seed` makes each one different. */
function tapePicture(colour: string, w: number, h: number, seed: number): string {
  const light = lightLetters(colour);
  const T = [
    mix(colour, "#050505", 0.86),
    mix(colour, "#0a0a04", light ? 0.45 : 0.36),
    mix(colour, "#0a0a04", 0.1),
    mix(colour, "#ffffff", light ? 0.07 : 0.12),
    mix(colour, "#ffffff", light ? 0.24 : 0.42),
    mix(colour, "#ffffff", light ? 0.5 : 0.72),
  ];
  const glue = ["#6f6a58", "#948d76", "#b5ae95"];
  const dirt = mix(colour, "#2c2410", light ? 0.6 : 0.42);
  const wear = mix(colour, "#2c2410", light ? 0.4 : 0.2);
  const shade = light ? T[0] : mix(T[1], T[2], 0.45);
  const creases = [
    [w * 0.3 + (seed % 11), 0.45, 0.55],
    [w * 0.72 - (seed % 9), -0.3, 0.4],
  ];
  return picture(w, h, 1, (x, y) => {
    const [X, Y] = [w - 1 - x, h - 1 - y];
    const n = hash(x, y, seed);
    const d = dither(x, y);
    const zig = (o: number) => Math.abs(mod(y + seed + o, 6) - 3);
    if (x < zig(0) || X < zig(2)) return undefined;
    const corner = X + y * 1.15;
    if (corner < 7.5) return undefined;
    if (corner < 11) return glue[clamp(Math.round((corner - 7.5) * 0.7 + d), 0, 2)];
    if (corner < 13) return T[0];
    if (x < zig(0) + 1) return T[4];
    if (y === 0) return n > 0.94 ? glue[1] : T[5];
    if (y === 1) return T[4];
    if (Y === 0) return T[0];
    if (Y === 1) return T[1];
    // the raised rails of a dark tape
    if (light && (y === 3 || Y === 4)) return T[0];
    if (light && (y === 4 || Y === 3)) return T[4];
    for (const [at, slope, worn] of creases) {
      const c = x - at - (y - h / 2) * slope;
      if (c > -0.8 && c < 0.2) return light ? T[n < worn ? 5 : 4] : T[4];
      if (c >= 0.2 && c < 1.4) return shade;
    }
    const edge = Math.min(x, X, y * 1.5, Y * 1.5);
    if (layers(x * 0.9, y * 2.2, 5, seed) + (edge < 6 ? 0.09 : 0) > 0.71 && n > 0.3) return n > 0.75 ? dirt : wear;
    if (hash(x >> 3, y, seed + 3) > 0.975 && n > 0.25) return light ? T[4] : T[5];
    const gloss = 1 - Math.abs(mod(x + y * 1.4 + seed * 9, 86) - 43) / 43;
    const v = 1.75 + gloss * gloss * 1.4 + (noise(x / 8, y / 3, 8, 22, seed) - 0.5) * 0.7 + d * 0.7;
    return T[clamp(Math.round(v), light ? 1 : 2, 3)];
  });
}

// ---- the look put on the page ----
let look: Look = DEFAULT_LOOK;
const TAPE_H = 26;
const tapeCache = new Map<string, string>();

function dressTape(e: HTMLElement): void {
  const text = e.textContent ?? "";
  // the interface font has one width for every letter: 0.6 of its size, plus the spacing
  const w = Math.round(text.length * 14.5 * 0.75 + 22);
  const seed = [...text].reduce((a, c) => (a * 31 + c.charCodeAt(0)) % 997, 7);
  const key = `${look.tape} ${w} ${seed}`;
  let pic = tapeCache.get(key);
  if (!pic) tapeCache.set(key, (pic = tapePicture(look.tape, w, TAPE_H, seed)));
  e.style.width = `${w}px`;
  e.style.backgroundImage = pic;
  e.style.rotate = `${((seed % 5) - 2) * 0.4 || 0.6}deg`;
}

/** The title of a box, on a strip of label tape. */
export function tape(text: string, tag: "h2" | "span" = "h2"): HTMLElement {
  const e = document.createElement(tag);
  e.className = "tape";
  e.textContent = text;
  dressTape(e);
  return e;
}

/** Puts a look on the whole page; every open screen changes at once. */
export function applyLook(l: Look): void {
  look = l;
  const s = document.documentElement.style;
  const set = (k: string, v: string) => s.setProperty(`--${k}`, v);
  const text = readable(l.text);
  const [h, sat] = hsl(text);
  set("text", text);
  set("screen", fromHsl(h, Math.min(sat, 0.75), 0.05));
  const p = tint(PLASTIC, l.border);
  const k = tint(KEYS, l.border);
  set("edge-dark", p[0]);
  set("edge-light", p[4]);
  set("plastic", plastic(p, 0.9, 3));
  set("felt", felt(p));
  set("box", border(p, "oi", false));
  set("box-in", border(p, "oi", true));
  set("key-face", plastic(k, 0.4, 2));
  set("key-up", border(k, "ohi", false));
  set("key-down", border(k, "ohi", true));
  set("tape-ink", lightLetters(l.tape) ? "#f7f4ea" : "#0c0d06");
  set("tape-shine", lightLetters(l.tape) ? "rgb(0 0 0 / 85%)" : "rgb(255 255 255 / 40%)");
  tapeCache.clear();
  for (const e of document.querySelectorAll<HTMLElement>(".tape")) dressTape(e);
}
