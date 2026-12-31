// Draws the test map with the snow, the ice, the sun's shadows and the night laid over it by the
// graphics card, so that a change of date or hour shows at once. The map's pictures come from
// the core; so do the numbers (snow and ice a cell, the sun, the light). The relief is
// told by the contours, by the sun's shadows, and by hollows a little darker than open ground
// whatever the sun (user, 23 and 25 Dec); the contours carry their altitudes.
// Two ways to draw the shadows, chosen in Settings: "flat" (the default), smoothed, one even tone with a clean edge;
// "cast", as the sun throws them, crisp by the ridge and softer the farther they fall.
// Neither has a border nor hides what the map shows. Their twin is the light on the ground most
// turned to the sun, brighter than the rest (user, 26 Dec). The colours of the season are laid
// over the undated pictures pixel by pixel, along hard edges, and the plants are drawn here one
// by one, in the same symbols at every zoom, in the colour of the day. Fog is opaque: nothing shows beyond the sight range. Style of the night (NL9): glowing contours on graphite, the ground inside the
// sight range drawn dimly.

import type { Altitude } from "./api";
import { rgb } from "./look";

export type ShadowStyle = "flat" | "cast";
/** Hollows darker than open ground, whatever the light (user, 25 Dec): not at all, in a soft tone
 * (the default), or half as much. */
export type DepthStyle = "off" | "half" | "soft";
/** What is drawn on the ground never seen, over its plain colour (Settings). */
export type FogPattern = "none" | "hachures" | "crossed" | "dots" | "grain";
const PATTERNS: FogPattern[] = ["none", "hachures", "crossed", "dots", "grain"];

/** The light over the map at one moment. */
export interface Light {
  /** Height and bearing of the sun, degrees. */
  sun: number;
  bearing: number;
  /** 0 to 1: how bright the moon makes the ground. */
  moon: number;
  /** Whether the sun casts shadows (not under clouds), and the light the clouds let through. */
  shadows: boolean;
  style: ShadowStyle;
  depth: DepthStyle;
  /** The faces turned to the sun brighter than the rest. */
  expose: boolean;
  /** How vivid the ground's colours are: 1 as drawn. */
  saturation: number;
  through: number;
  /** How much the weather veils what the explorer does not see now; and on their own map. */
  veil: number;
  veilKnown: number;
  /** Ice that freezes a slow river, cm; ice that can be walked on, cm. */
  riverIce: number;
  walkIce: number;
}

/** How the ground never seen looks: its colour, its pattern and the pattern's colour. */
export interface FogLook {
  colour: string;
  pattern: FogPattern;
  ink: string;
}

export interface SkyMap {
  readonly canvas: HTMLCanvasElement;
  /** The ground: heights (km) and masks of `n` x `n` cells, over `km` km; `corner`: where the
   * square begins in the world, km. */
  ground(n: number, km: number, corner: [number, number], heights: Float32Array, veg: Uint8Array, water: Uint8Array): void;
  /** Where dark marks of hot ground are painted, km in the world: at night they are drawn light
   * where the explorer sees. After `ground`. */
  hot(at: [number, number][]): void;
  /** Snow and ice of a day, `n` x `n` cells. */
  day(n: number, snow: Uint8Array, ice: Uint8Array): void;
  /** Every plant of the map (core/src/mapdraw/draw.rs, `plants`). */
  plants(v: Uint8Array): void;
  /** How each kind of ground and each plant is coloured on the day shown
   * (core/src/mapdraw/tint.rs). */
  colours(tint: Int16Array, leaves: Uint8Array): void;
  /** Puts a picture of the map at (x, y) km, `km` wide, with what grows on each of its pixels;
   * the same name replaces it. */
  picture(name: string, im: ImageBitmap, season: ImageBitmap | null, x: number, y: number, km: number): void;
  drop(name: string): void;
  /** How clearly each cell shows now (84 a level), and the ground known, known at map detail and
   * known at every symbol, each with its smooth edge (core/src/know.rs); with `only`, the map shows what
   * was seen and no more. */
  sight(n: number, now: Uint8Array, cover: Uint8Array, detail: Uint8Array, symbols: Uint8Array, only: boolean): void;
  /** The altitudes written along the contours. */
  numbers(all: Altitude[]): void;
  light(l: Light): void;
  fog(f: FogLook): void;
  /** The view: the corner of the screen in km, pixels a km. */
  view(ox: number, oy: number, zoom: number, detail: boolean): void;
  /** A piece of the map in plain daylight, without snow nor veil, round a point (km): for the
   * legend. */
  excerpt(x: number, y: number, zoom: number, width: number, height: number): ImageData;
  dispose(): void;
}

/** Ground just seen opens in so many ms. */
const OPENS_MS = 450;

const VS = `#version 300 es
in vec2 p; uniform vec4 uBox; uniform vec4 uView; out vec2 vKm; out vec2 vUv;
void main() { vUv = p; vKm = uBox.xy + p * uBox.zw; vec2 s = (vKm - uView.xy) / uView.zw; gl_Position = vec4(s.x * 2. - 1., 1. - s.y * 2., 0., 1.); }`;

/** Shared: the height of a point (km) read smoothly from the 20 m cells, with its slope. */
const HEIGHT = `
uniform highp sampler2D uHeight; uniform float uKm; uniform float uCells;
vec4 bw(float f) { float g = 1. - f; return vec4(g*g*g, 4. - 6.*f*f + 3.*f*f*f, 4. - 6.*g*g + 3.*g*g*g, f*f*f) / 6.; }
vec4 bd(float f) { float g = 1. - f; return vec4(-g*g, 3.*f*f - 4.*f, 4.*g - 3.*g*g, f*f) / 2.; }
float cell(vec2 c) { return texelFetch(uHeight, ivec2(clamp(c, vec2(0.), vec2(uCells - 1.))), 0).r; }
// four cells of a row (written out: some graphics drivers read vectors by index wrongly)
vec4 row(vec2 b) { return vec4(cell(b + vec2(-1., 0.)), cell(b), cell(b + vec2(1., 0.)), cell(b + vec2(2., 0.))); }
vec3 heightAt(vec2 km) {
  vec2 c = km / uKm * uCells - .5; vec2 b = floor(c), f = c - b;
  vec4 kx = bw(f.x), ky = bw(f.y), ex = bd(f.x), ey = bd(f.y);
  vec4 r0 = row(b + vec2(0., -1.)), r1 = row(b), r2 = row(b + vec2(0., 1.)), r3 = row(b + vec2(0., 2.));
  vec4 v = vec4(dot(r0, kx), dot(r1, kx), dot(r2, kx), dot(r3, kx));
  vec4 q = vec4(dot(r0, ex), dot(r1, ex), dot(r2, ex), dot(r3, ex));
  return vec3(dot(v, ky), vec2(dot(q, ky), dot(v, ey)) * uCells / uKm);
}`;

/** Red: how far the relief stands above the line to the sun, from -1 to 1 (above 0: in the shade).
 * Blue: how much more squarely than flat ground the ground faces the sun, 0 to 1. */
const SHADE_FS = `#version 300 es
precision highp float; in vec2 vUv; out vec4 o; uniform vec2 uDir; uniform float uRise; uniform float uTop; uniform float uSoft;
uniform highp sampler2D uHeight; uniform float uKm; uniform float uCells;
float h(vec2 km) { vec2 c = km / uKm * uCells - .5; vec2 b = floor(c), f = c - b; ivec2 m = ivec2(uCells) - 1;
  float a = texelFetch(uHeight, clamp(ivec2(b), ivec2(0), m), 0).g, q = texelFetch(uHeight, clamp(ivec2(b) + ivec2(1, 0), ivec2(0), m), 0).g;
  float r = texelFetch(uHeight, clamp(ivec2(b) + ivec2(0, 1), ivec2(0), m), 0).g, t = texelFetch(uHeight, clamp(ivec2(b) + 1, ivec2(0), m), 0).g;
  return mix(mix(a, q, f.x), mix(r, t, f.x), f.y); }
void main() { vec2 p = vec2(vUv.x, vUv.y) * uKm; float h0 = h(p), s = .03, v = -1.;
  for (int i = 0; i < 330; i++) { vec2 q = p + uDir * s; float ray = h0 + s * uRise;
    if (ray > uTop || q.x < 0. || q.y < 0. || q.x > uKm || q.y > uKm) break;
    v = max(v, (h(q) - ray) / (uSoft > 0. ? s * uSoft : .006)); if (v > 1.) break; s += .012 + s * .0055; }
  float e = uKm / uCells; vec2 d = vec2(h(p + vec2(e, 0.)) - h(p - vec2(e, 0.)), h(p + vec2(0., e)) - h(p - vec2(0., e))) / (2. * e);
  vec3 up = normalize(vec3(-d, 1.)), sun = normalize(vec3(uDir, uRise)); float steep = length(d);
  float face = clamp((dot(up, sun) - sun.z) / max(1. - sun.z, .05), 0., 1.) * smoothstep(.10, .36, steep);
  o = vec4(clamp(v, -1., 1.) * .5 + .5, 1., face, 1.); }`;

/** How much of the sky the ground round a point hides, 0 to 1: the height of the horizon in 16
 * directions, up to 1.2 km away; and how far the ground falls away below it, the same way. It does not depend on the sun: done once for a map. */
const DEPTH_FS = `#version 300 es
precision highp float; in vec2 vUv; out vec4 o; uniform highp sampler2D uHeight; uniform float uKm; uniform float uCells;
float h(vec2 km) { vec2 c = km / uKm * uCells - .5; vec2 b = floor(c), f = c - b; ivec2 m = ivec2(uCells) - 1;
  float a = texelFetch(uHeight, clamp(ivec2(b), ivec2(0), m), 0).g, q = texelFetch(uHeight, clamp(ivec2(b) + ivec2(1, 0), ivec2(0), m), 0).g;
  float r = texelFetch(uHeight, clamp(ivec2(b) + ivec2(0, 1), ivec2(0), m), 0).g, t = texelFetch(uHeight, clamp(ivec2(b) + 1, ivec2(0), m), 0).g;
  return mix(mix(a, q, f.x), mix(r, t, f.x), f.y); }
void main() { vec2 p = vUv * uKm; float h0 = h(p), sum = 0., fall = 0.;
  for (int d = 0; d < 16; d++) { float a = (float(d) + .5) * .3926991; vec2 dir = vec2(cos(a), sin(a)); float up = -9., s = .03;
    for (int i = 0; i < 16; i++) { up = max(up, (h(p + dir * s) - h0) / s); s *= 1.28; }
    up /= sqrt(1. + up * up); sum += max(up, 0.); fall += max(-up, 0.); }
  o = vec4(sum / 16., fall / 16., 0., 1.); }`;

const BLUR_FS = `#version 300 es
precision highp float; in vec2 vUv; out vec4 o; uniform sampler2D uSrc, uShare; uniform vec2 uStep;
void main() { vec2 s = vec2(0.); float w = 0.; for (int i = -2; i <= 2; i++) { float k = exp(-float(i * i) / 1.3); s += k * texture(uSrc, vUv + float(i) * uStep).rb; w += k; } s /= w; vec2 all = texture(uShare, vUv).rb; o = vec4(s.x, all.x, s.y, all.y); }`;

/** The share of shaded ground round each point, over about 120 m, and that of ground facing the
 * sun, to tell the small patches. */
/** From how much the ground counts as facing the sun (`SHADE_FS`, blue). */
const FACING = 0.3;
const SHARE_FS = `#version 300 es
precision highp float; in vec2 vUv; out vec4 o; uniform sampler2D uSrc; uniform vec2 uStep; uniform float uCut;
void main() { vec2 s = vec2(0.); float w = 0.; for (int i = -8; i <= 8; i++) { float k = exp(-float(i * i) / 18.); vec2 v = texture(uSrc, vUv + float(i) * uStep).rb; s += k * (uCut > .5 ? step(vec2(.5, ${FACING}), v) : v); w += k; } o = vec4(s.x / w, 0., s.y / w, 1.); }`;

/** The frayed edge of the known ground, for the map and for the plants on it. The noises count in
 * km from the corner of the world (`uFrom`: the corner of this square), so that the same ground
 * keeps the same edge on every square; whole numbers in the hash, exact however far that is. */
const FRAY = `precision highp int; uniform vec2 uFrom;
float hash(vec2 p) { uvec2 q = uvec2(ivec2(p)); uint h = q.x * 374761393u + q.y * 668265263u; h = (h ^ (h >> 13)) * 1274126177u; return float((h ^ (h >> 16)) >> 8) / 16777216.; }
float soft(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f); return mix(mix(hash(i), hash(i + vec2(1., 0.)), f.x), mix(hash(i + vec2(0., 1.)), hash(i + 1.), f.x), f.y); }
// The edges of the known ground are frayed like the glaciers' (user, 24 Dec): the place where they
// are read is pushed about by a fractal noise, 130 m down to 8 m, so fingers and islands interlock.
vec2 fray(vec2 km) { vec2 w = vec2(0.); float a = .042, f = 8.5;
  for (int i = 0; i < 5; i++) { float k = 1. - smoothstep(.25, .8, f * uPx); if (k <= 0.) break;
    w += a * k * (vec2(soft(km * f), soft(km * f + 37.)) * 2. - 1.); a *= .60; f *= 2.05; km += 13.7; }
  return w; }`;

/** The plants, one symbol each: broadleaf, conifer, tropical, thorn tree, tree alone, shrub,
 * tussock, stone (core/src/mapdraw/draw.rs, `S_...`), always the same drawing, larger from closer:
 * one flat colour without a border (user, 27 Dec). */
const PLANT_VS = `#version 300 es
in vec2 p; in vec2 aAt; in vec4 aHow; uniform vec4 uView; uniform vec2 uSize; uniform float uKm, uR, uStone;
uniform sampler2D uLeaves, uSnow, uSight; uniform float uOnly, uPx; out vec2 vQ; flat out vec3 vCol; flat out vec3 vR; // (radius, form, strength)
${FRAY}
vec4 leaf(float row) { return texelFetch(uLeaves, ivec2(aHow.z > 6.5 ? 0 : int(aHow.y + .5), int(row + .5)), 0); }
void main() { vec2 c = (aAt * uKm - uView.xy) / uView.zw * uSize; float form = aHow.z, u = aHow.w / 255.;
  // (a stone has its own size where the others have their delay)
  float r = form > 6.5 ? uStone * aHow.y * .01 : uR * (.86 + .28 * fract(u * 7.31)) * (form > 5.5 ? .8 : form > 4.5 ? .62 : form > 3.5 ? .9 : 1.), e = r * 1.45 + 1.5;
  if (c.x < -e || c.y < -e || c.x > uSize.x + e || c.y > uSize.y + e) { gl_Position = vec4(2., 2., 2., 1.); return; }
  // on the explorer's map a plant is there whole or not at all: its foot is on ground seen up close
  if (uOnly > .5) { vec2 km = aAt * uKm, seen = textureLod(uSight, (km + fray(km + uFrom)) / uKm, 0.).ba; if (min(seen.x, seen.y) < .42) { gl_Position = vec4(2., 2., 2., 1.); return; } }
  // (a shrub in flower or fruit: the row after its own says how many are)
  vec4 own = leaf(aHow.x), show = leaf(aHow.x + 1.); vCol = show.a > u ? show.rgb : own.rgb;
  // snow whitens the crowns and buries the low plants
  float cm = pow(textureLod(uSnow, aAt, 0.).r * 25.5, 2.); vCol = mix(vCol, vec3(.965, .975, .985), .55 * smoothstep(3., 25., cm));
  float bury = form > 6.5 ? smoothstep(10., 45., cm) : form > 5.5 ? smoothstep(12., 35., cm) : form > 4.5 ? smoothstep(40., 100., cm) : 0.;
  vQ = (p * 2. - 1.) * e; vR = vec3(r, form, 1. - bury); vec2 at = (c + vQ) / uSize; gl_Position = vec4(at.x * 2. - 1., 1. - at.y * 2., 0., 1.); }`;
const PLANT_FS = `#version 300 es
precision highp float; in vec2 vQ; flat in vec3 vCol; flat in vec3 vR; out vec4 o;
float stroke(vec2 a, vec2 b) { vec2 v = b - a; return length(vQ - a - v * clamp(dot(vQ - a, v) / dot(v, v), 0., 1.)); }
void main() { float r = vR.x, d; vec2 q = vQ;
  if (vR.y > 5.5 && vR.y < 6.5) { vec2 foot = vec2(0., .6 * r); d = min(stroke(foot, vec2(0., -.9 * r)), min(stroke(foot, vec2(-.85, -.5) * r), stroke(foot, vec2(.85, -.5) * r))) - max(.5, .14 * r);
    float a = clamp(.5 - d, 0., 1.) * vR.z; o = vec4(vCol * .72 * a, a); return; }
  if (vR.y > .5 && vR.y < 1.5) { float t = 1.2 * r; d = max(.894 * abs(q.x) - .447 * q.y - .447 * .9 * t, q.y - .8 * t); }
  else if (vR.y > 1.5 && vR.y < 2.5) d = length(q) - r * (.95 + .2 * cos(6. * atan(q.y, q.x)));
  else if (vR.y > 2.5 && vR.y < 3.5) d = min((length((q + vec2(0., .3 * r)) * vec2(.72, 1.5)) - .85 * r) / 1.2, max(abs(q.x) - max(.5, .12 * r), abs(q.y - .5 * r) - .5 * r));
  else d = length(q) - r;
  float a = clamp(.5 - d, 0., 1.) * vR.z;
  // (a plant a little darker than its leaves, to stand out from the ground of the same colour)
  o = vec4(vCol * (vR.y > 6.5 ? 1. : .9) * a, a); }`;

const MAP_FS = `#version 300 es
precision highp float; in vec2 vKm; in vec2 vUv; out vec4 o;
uniform sampler2D uBase, uSnow, uPlants, uShade, uShadeB, uMask, uSeason, uSeasonBig; // (snow and ice: red and green; two moments of the shade)
 uniform float uLod; uniform float uPx; // km a screen pixel
uniform vec4 uSun; // height, moon, shadows on, light through the clouds
uniform float uVeil, uOnly; uniform sampler2D uSight, uMass, uBig, uWoods, uDepth, uText; uniform float uDeep; uniform vec2 uCanvas; // (pixels a css pixel, height); the veil; only what was seen; how clearly; the ground at map detail, its big shapes
uniform vec3 uFog, uInk; uniform float uPattern; // the ground never seen: its colour, its pattern (PATTERNS) and the pattern's colour
uniform vec2 uFreeze; uniform float uCast, uFade, uExpose, uSat; uniform vec3 uMassAt; // corner of the picture at map detail, 1 / its side, km
uniform highp isampler2D uTint;
${HEIGHT}
${FRAY}
vec2 wKm; // the point, km from the corner of the world
float vn(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + 1.), f.x), f.y); }
// The patterns of the ground never seen are fixed on the ground, each second mark fading in as the
// map comes closer, so they never slide nor jump when it zooms.
// Hachures, 3 to 6 pixels apart, across the direction given:
float hachures(vec2 across) { float dpr = uCanvas.x, px = uPx * dpr; float oct = log2(px * 6.), s = exp2(floor(oct)), f = fract(oct);
  // (both noises pass from one doubling of the spacing to the next without a step)
  float sway = mix(s * (soft(wKm / s * .027) - .5), 2. * s * (soft(wKm / s * .0135) - .5), f);
  float swell = mix(soft(wKm / s * .066 + 5.), soft(wKm / s * .033 + 5.), f);
  float v = dot(wKm, across) + sway * .7; float i = floor(v / s + .5), d = abs(v / s - i) * s / px;
  float a = clamp(mix(.3, .6, swell) + .5 / dpr - d, 0., 1.) * mix(1., 1. - f, mod(i, 2.)) * mix(.6, 1., swell);
  return a; }
// Dots, 6 to 12 pixels apart, in slanted rows:
float dots() { float dpr = uCanvas.x, px = uPx * dpr; float oct = log2(px * 12.), s = exp2(floor(oct)), f = fract(oct);
  vec2 q = vec2(wKm.x + wKm.y, wKm.y - wKm.x) * .70711 / s, i = floor(q + .5); float d = length(q - i) * s / px;
  float kept = max(mod(i.x, 2.), mod(i.y, 2.)) > .5 ? 1. - f : 1.; return clamp(1.25 + .5 / dpr - d, 0., 1.) * kept; }
// Grain, like the fibres and specks of a rough paper:
float grain() { float px = uPx * uCanvas.x, oct = log2(px * 2.), s = exp2(floor(oct)), f = fract(oct);
  return smoothstep(.45, .95, mix(soft(wKm / s), soft(wKm / s * .5), f) * .7 + mix(soft(wKm / s * .5 + 9.), soft(wKm / s * .25 + 9.), f) * .3); }
vec3 unknown() { float a = 0.;
  if (uPattern > 3.5) a = grain(); else if (uPattern > 2.5) a = dots(); else if (uPattern > .5) a = hachures(vec2(.70711));
  if (uPattern > 1.5 && uPattern < 2.5) a = max(a, hachures(vec2(.70711, -.70711)));
  return mix(uFog, uInk, a); }
// A picture looked at from closer than its own pixels: read through a smooth curve (B-spline),
// so its edges show no steps.
vec4 close(sampler2D t, vec2 at) { vec2 n = vec2(textureSize(t, 0)), p = at * n - .5, w = fwidth(at * n); vec4 plain = texture(t, at);
  float near = 1. - smoothstep(.45, .8, max(w.x, w.y)); if (near <= 0.) return plain;
  vec2 i = floor(p), f = p - i, f2 = f * f, f3 = f2 * f; vec2 w0 = (1. - 3. * f + 3. * f2 - f3) / 6., w1 = (4. - 6. * f2 + 3. * f3) / 6., w3 = f3 / 6., w2 = 1. - w0 - w1 - w3;
  vec2 g0 = w0 + w1, g1 = w2 + w3, a = (i - .5 + w1 / g0) / n, b = (i + 1.5 + w3 / g1) / n;
  vec4 c = (textureLod(t, a, 0.) * g0.x + textureLod(t, vec2(b.x, a.y), 0.) * g1.x) * g0.y + (textureLod(t, vec2(a.x, b.y), 0.) * g0.x + textureLod(t, b, 0.) * g1.x) * g1.y;
  return mix(plain, c, near); }
float lum(vec3 c) { return dot(c, vec3(.3, .59, .11)); }
// The marks of the cliffs are one pixel of the picture (1 m) wide: each point of a cliff takes the
// darkest of those just around, so the lines are fuller, and more so from closer (user, 30 Dec).
// Not the blue of a stream.
void bold(inout vec4 pic, float slope) {
  vec2 n = vec2(textureSize(uBase, 0)); float texel = max(fwidth(vUv.x * n.x), 1e-4); // (picture pixels a screen pixel)
  float on = smoothstep(.45, .7, slope) * (1. - smoothstep(1.4, 2., texel)); if (on <= 0.) return;
  float r = mix(.42, .3, smoothstep(.45, 1., texel)); vec4 dark = pic;
  for (int i = 0; i < 8; i++) { float a = float(i) * .7853982; vec4 c = textureLod(uBase, vUv + r * vec2(cos(a), sin(a)) / n, 0.);
    if (lum(c.rgb) < lum(dark.rgb) && c.b - c.r < .06) dark = c; }
  pic = mix(pic, dark, on); }
// a line w pixels wide where v crosses a multiple of s; under one pixel it gets fainter instead
float line(float v, float s, float d, float w) { float t = abs(fract(v / s - .5) - .5) * s / max(d, 1e-9); return clamp(max(w, 1.) * .5 + .5 - t, 0., 1.) * min(w, 1.); }
// the width of the 20 m contours, in pixels: it follows the zoom, more slowly than the ground
// (0.4 with 10 km on the screen, 1.2 at 1 m a pixel, 2.1 at the closest; user, 24 Dec)
float pen() { float dpr = uCanvas.x; return .4 * pow(.0137 / (uPx * dpr), .42) * dpr; }
// The plants' colours of the day: each pixel of a picture says what grows there and how late it
// is, so the colours of a season meet along edges as sharp as the picture's own.
vec4 change(vec2 rg) { // the colour added (rgb) and the share kept (a)
  ivec2 k = ivec2(rg * 255. + .5); if (k.x == 0) return vec4(0., 0., 0., 1.);
  return vec4(texelFetch(uTint, k.yx, 0)) / vec4(vec3(32. * 255.), 8192.); }
vec4 season(sampler2D t, vec2 at) { vec2 n = vec2(textureSize(t, 0)), c = at * n - .5, b = floor(c), f = c - b; ivec2 i = ivec2(b), m = ivec2(n) - 1;
  vec2 v0 = texelFetch(t, clamp(i, ivec2(0), m), 0).rg, v1 = texelFetch(t, clamp(i + ivec2(1, 0), ivec2(0), m), 0).rg, v2 = texelFetch(t, clamp(i + ivec2(0, 1), ivec2(0), m), 0).rg, v3 = texelFetch(t, clamp(i + 1, ivec2(0), m), 0).rg;
  if (v0 == v1 && v1 == v2 && v2 == v3) return change(v0);
  return mix(mix(change(v0), change(v1), f.x), mix(change(v2), change(v3), f.x), f.y); }
vec3 dye(vec3 c, vec4 t) { c = clamp(c * t.a + t.rgb, 0., 1.); return clamp(mix(vec3(lum(c)), c, uSat), 0., 1.); }
void main() {
  wKm = vKm + uFrom; vec2 uv = vKm / uKm; vec4 pic = texture(uBase, vUv); vec3 hg = heightAt(vKm); bold(pic, length(hg.yz)); vec3 base = pic.rgb; vec3 far = textureLod(uBase, vUv, uLod).rgb;
  vec4 tone = season(uSeason, vUv); base = dye(base, tone); far = dye(far, tone);
  // clarity: 1 big shapes, 2 map detail, 3 every symbol
  vec4 st = texture(uSight, uOnly > .5 ? uv + fray(wKm) / uKm : uv); vec2 cell = 1. / vec2(textureSize(uSight, 0)); float known = 3., edge = st.g;
  // (what is in view now fades out softly, never along the 20 m cells)
  vec2 wuv = uv + cell * 1.1 * (vec2(soft(wKm * 31.), soft(wKm * 31. + 57.)) + .6 * vec2(soft(wKm * 83. + 11.), soft(wKm * 83. + 91.)) - .8); float eye = 0.;
  for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) eye += (i == 0 ? .5 : .25) * (j == 0 ? .5 : .25) * texture(uSight, wuv + cell * .9 * vec2(i, j)).r * 255. / 84.;
  // (three drawings, each a clean map of its own, with a sharp edge between them: user, 24 Dec)
  if (uOnly > .5) { vec2 e = st.ba, w = max(fwidth(e), vec2(1e-3)), in2 = smoothstep(.42 - w, .42 + w, e);
    float two = in2.x, three = min(in2.x, in2.y); known = 1. + two + three;
    vec4 mass4 = close(uMass, (vKm - uMassAt.xy) * uMassAt.z), big4 = close(uBig, uv); vec3 mass = dye(mass4.rgb, tone), big = dye(big4.rgb, season(uSeasonBig, uv));
    pic.a = mix(mix(big4.a, mass4.a, two), pic.a, three);
    base = mix(mix(mix(big, vec3(.955, .945, .90), .30), mass, two), base, three); far = mix(mix(big, mass, two), far, three); }
  // trees, stones, cliff marks and streams stand before the contours: how much they hide here,
  // whole even where they are painted thin (the pictures' transparency: write_webp_over in core/src/mapdraw/mod.rs)
  // the altitudes along the contours: the ground round the figures, and the figures (user, 25 Dec)
  vec2 text = texelFetch(uText, ivec2(gl_FragCoord.x, uCanvas.y - gl_FragCoord.y), 0).rg;
  float clear_ = 1. - smoothstep(.08, .4, (1. - pic.a) * 255. / 200.);
  vec4 mask = texture(uMask, uv); { vec2 w = texture(uWoods, uv).rg; mask.r = mix(w.g, w.r, step(1.5, known)); } // forests along their drawn edge
  vec3 col = base;
  // still and running water keep their own colour on the map: read there, near water only
  float wat = (1. - smoothstep(.035, .09, distance(base, dye(vec3(.663, .816, .878), vec4(0., 0., 0., 1.))))) * step(.02, mask.g);
  col = base; float ice = texture(uSnow, uv).g * 255.; float lake = step(.5, mask.b);
  float frozen = wat * mix(step(uFreeze.x, ice), step(1., ice), lake);
  // the snow: patches where it is thin, a whole cover from about 15 cm, and a thin edge line
  float cm = pow(texture(uSnow, uv).r * 25.5, 2.);
  float fill = smoothstep(15., 90., cm); // deep snow buries the small marks of the ground
  float n = .55 * vn(wKm * 9.) + .3 * vn(wKm * 23. + 7.) + .15 * vn(wKm * 61. + 3.);
  float f = sqrt(cm / 15.) - (.12 + .95 * n); float fw = max(fwidth(f), 1e-4);
  float snow = smoothstep(-fw, fw, f) * (1. - wat * (1. - frozen));
  float rim = (1. - smoothstep(0., 1.6, abs(f) / fw)) * step(1e-3, cm) * (1. - wat);
  if (frozen > 0.) { float thin = step(ice, uFreeze.y) * step(fract((wKm.x + wKm.y) / (uPx * 8.)), .4) * lake; col = mix(col, mix(vec3(.867, .914, .941), base, thin), frozen); }
  if (snow > 0. || rim > 0.) {
    // the snow is white; what the map draws finely (contours, trees, rocks, streams) stays on it
    vec3 r = clamp(base / max(far, vec3(.05)), .3, 1.04); float g = lum(r); vec3 ink = mix(mix(vec3(g), r, .6), vec3(1.), .5 * fill * (1. - smoothstep(.35, .65, mask.r)));
    vec3 white = vec3(.965, .975, .985);
    float under = mix(1., .62, smoothstep(.35, .65, mask.r)); // trees stand out of it
    float deep = .86 + .14 * smoothstep(10., 60., cm);
    col = mix(col, white * ink, snow * under * deep);
    col = mix(col, vec3(.66, .755, .83), rim * .55);
  }
  // the ground in view now is very lightly more vivid, not the contours drawn over it (user, 24 Dec)
  if (uOnly > .5) { float g = lum(col); col = clamp(mix(vec3(g), col, 1. + .14 * smoothstep(.2, 1., eye)), 0., 1.); }
  // the depth: hollows, gullies and the feet of slopes darker than open ground, summits and
  // ridges a little lighter, low open ground barely touched (user, 25 Dec). They lack the light of the sky: whole under clouds, weaker where the sun shines,
  // and weakest in its shadows, so the two never add up to a dark that hides the map.
  // (only where the explorer knows the relief, as the contours)
  if (uDeep > .1) { vec2 sky = texture(uDepth, uv).rg; float k = smoothstep(.10, .52, sky.r), high = smoothstep(.02, .22, sky.g - sky.r);
    float shaded = uSun.z > .5 && uSun.x > 0. ? smoothstep(-.05, .05, mix(texture(uShade, uv).r, texture(uShadeB, uv).r, uFade) - .5) : 0.;
    // (white ground darkens less: user, 26 Dec)
    k *= 1. - .45 * max(snow, smoothstep(.02, .08, far.b - far.r) * smoothstep(-.04, -.01, far.b - far.g) * smoothstep(.62, .78, lum(far)));
    float part = uDeep * smoothstep(1.25, 1.85, known) * (1. - wat);
    col *= 1. - k * part * (uSun.z > .5 && uSun.x > 0. ? mix(.75, .5, shaded) : 1.) * mix(vec3(.38, .36, .31), vec3(.32, .30, .26), snow);
    col = min(col * (1. + .09 * high * part), max(col, vec3(.985))); }
  // the contours carry the relief: lines over the ground, behind the symbols (user, 24 Dec)
  // (brown, grey on rock, blue on ice and snow); not on cliffs nor water
  { float dpr = uCanvas.x, gs = length(hg.yz) * uPx; float open_ = (1. - step(1.2, length(hg.yz))) * (1. - wat);
    float g20 = gs * dpr;
    float l20 = line(hg.x, .02, gs, pen()) * (1. - smoothstep(.0032, .0062, g20)), l100 = line(hg.x, .1, gs, pen() * 1.5) * (1. - smoothstep(.017, .034, g20));
    float sat = max(far.r, max(far.g, far.b)) - min(far.r, min(far.g, far.b));
    float icy = max(smoothstep(.02, .08, far.b - far.r) * smoothstep(-.04, -.01, far.b - far.g) * (1. - wat), snow), rocky = (1. - smoothstep(.05, .12, sat)) * (1. - icy);
    open_ *= smoothstep(1.25, 1.85, known) * clear_;
    text *= smoothstep(1.5, 1.85, known); open_ *= 1. - text.r;
    // (the colours and strengths of the 20 m map: core/src/mapdraw/draw.rs)
    vec3 thin = mix(mix(vec3(.769, .604, .439), vec3(.580, .576, .561), rocky), vec3(.498, .690, .824), icy), thick = mix(mix(vec3(.647, .463, .290), vec3(.439, .435, .420), rocky), vec3(.498, .690, .824), icy);
    col = mix(col, thin, l20 * mix(.6, .5, icy) * open_); col = mix(col, thick, l100 * mix(.9, .8, icy) * open_);
    // the figures stand on the plain ground, before trees and stones, in the ink of their contour, darker
    vec3 plain = mix(far, vec3(.965, .975, .985), snow * (.86 + .14 * smoothstep(10., 60., cm)));
    col = mix(col, plain, .8 * text.r);
    col = mix(col, mix(mix(vec3(.435, .271, .141), vec3(.275, .27, .26), rocky), vec3(.184, .424, .592), icy), text.g); }
  // the plants, before the contours
  vec4 plant = texelFetch(uPlants, ivec2(gl_FragCoord.xy), 0) * (1. - .9 * text.r); plant.rgb = mix(vec3(lum(plant.rgb)), plant.rgb, uSat);
  col = col * (1. - plant.a) + plant.rgb; clear_ *= 1. - plant.a;
  // the sun
  float el = uSun.x; float day = clamp((el + 6.) / 7., 0., 1.); vec3 lit = vec3(1.);
  if (uSun.z > .5) {
    vec4 sv = mix(texture(uShade, uv), texture(uShadeB, uv), uFade); float s = sv.r - .5;
    // small shadows lost in the sun are of steps of a few metres: left out (user, 23 Dec)
    if (uCast < .5) s -= .6 * (1. - smoothstep(.08, .24, sv.g));
    float sw = max(fwidth(s), 1e-4); float sh = uCast > .5 ? smoothstep(-.5, .5, s) : smoothstep(-sw, sw, s);
    float low = clamp(1. - (el - 1.) / 11., 0., 1.); // the last hour's warm light, on what the sun still touches
    vec3 sunny = mix(vec3(1.), vec3(1.05, .965, .84), low);
    // (half as blue as at first, as dark: user, 30 Dec)
    vec3 shady = mix(vec3(.747, .764, .807), vec3(.675, .688, .745), low) * (uCast > .5 ? .93 : 1.);
    shady = mix(shady, vec3(lum(shady)) * vec3(.99, 1., 1.025), .85 * snow); // on snow the shade is a plain grey
    if (el <= 0.) sunny = shady;
    lit = mix(sunny, shady, sh);
    // the ground turned to the sun is brighter, the twin of the shadows: one clear tone with a
    // clean edge, or as the sun gives it (user, 26 Dec); less on ground already near white
    if (uExpose > 0. && el > 0.) { float x = sv.b; if (uCast < .5) { x -= .3 * (1. - smoothstep(.08, .24, sv.a)); float xw = max(fwidth(x), 1e-4); x = smoothstep(${FACING} - xw, ${FACING} + xw, x); }
      x *= (1. - sh) * uExpose * (1. - wat) * smoothstep(0., 3., el); vec3 up = col * mix(vec3(1.11, 1.10, 1.05), vec3(1.13, 1.09, .99), low); col = mix(col, mix(up, vec3(1., .995, .97), .12), x); }
  } else { float g = lum(col); col = mix(col, vec3(g), .28); lit = vec3(mix(.80, .97, uSun.w)) * vec3(.98, 1., 1.02); }
  col *= mix(vec3(.60, .60, .74), lit, day);
  float in_ = smoothstep(.15, 1.7, eye); // what the explorer sees now, fading out by itself
  // the night: graphite and glowing contours; inside the sight range the ground, dimly
  float night = clamp(-el / 8., 0., 1.);
  if (night > 0.) {
    float gd = length(hg.yz) * uPx; float c20 = line(hg.x, .02, gd, pen()) * (1. - smoothstep(.0035, .007, gd)); float c100 = line(hg.x, .1, gd, pen() * 1.5) * (1. - smoothstep(.022, .045, gd));
    float glow = max(max(c20 * .09, c100 * .2) * (1. - text.r), text.g * .5) * smoothstep(1.25, 1.85, known); // (known ground hidden now is a dark blue-grey on the explorer's map, not a hole: user, 24 Dec)
    vec3 dark = mix(uOnly > .5 ? vec3(.180, .222, .275) : vec3(.102, .126, .149), vec3(.373, .62, .85), glow);
    dark = mix(dark, uOnly > .5 ? vec3(.150, .262, .392) : vec3(.118, .204, .306), wat * (1. - .5 * frozen));
    float b = max(.27, .42 * uSun.y * uSun.w + .2); // never black: the ground close by stays readable (NL5)
    vec3 near = mix(vec3(lum(col)), col, .6) * vec3(1.35, 1.6, 1.8) * b + vec3(.03, .05, .09); near += glow * max(clear_, text.g) * vec3(.06, .11, .16) * (1. + 4. * text.g);
    // the vents, mud pots and gas hollows, dark by day, stand light on the dark ground (user, 30 Dec)
    float hot = mask.a * smoothstep(.10, .28, lum(far) - lum(base)) * (1. - plant.a) * (1. - .6 * snow);
    if (hot > 0.) near = mix(near, mix(vec3(1.), base / max(max(base.r, max(base.g, base.b)), .05), .6) * .52, hot);
    col = mix(col, mix(dark, near, in_), night);
  }
  if (uVeil > 0.) { vec3 v = mix(vec3(.89, .90, .885), vec3(.17, .19, .215), night); col = mix(col, v, uVeil * (1. - in_)); }
  // never seen: plain paper, or the colour and pattern of Settings (user, 24 Dec); the ground ends there without a line
  if (uOnly > .5) { float w = max(fwidth(edge), 1e-3); vec3 paper = unknown();
    
    // (at night a grey never darker than the known ground; a dark colour of Settings dims less)
    paper *= mix(vec3(1.), vec3(.94, .97, 1.1), night) * mix(1., mix(.6, .28, smoothstep(.25, .85, lum(uFog))), night);
    col = mix(paper, col, smoothstep(.42 - w, .42 + w, edge)); }
  o = vec4(col, 1.);
}`;

/** Delays a table of plant colours holds (core/src/mapdraw/tint.rs). */
const LATES = 112;

/** Cells whose cover is a forest (codes of data/source/world/vegetation_types.csv, by row). */
const WOODS = [5, 6, 10, 11];
/** Still water: lake, oxbow, pond; running water: stream, river (core/src/worldgen/tile.rs). A
 * seasonal stream is not among them: snow covers its bed like the ground. */
const STILL = [3, 6, 7];
const RUNNING = [1, 2];

/** Heights smoothed over their neighbours (1 2 1, across and down). */
function smooth(v: Float32Array, n: number): Float32Array {
  let from = v;
  for (const step of [1, n]) {
    const to = new Float32Array(n * n);
    for (let k = 0; k < n * n; k++) {
      const c = step === 1 ? k % n : Math.floor(k / n);
      to[k] = (from[c > 0 ? k - step : k] + 2 * from[k] + from[c < n - 1 ? k + step : k]) / 4;
    }
    from = to;
  }
  return from;
}

/** `lost`: the graphics card was reset (a driver update, a crash, a long sleep) and all it held is
 * gone; `back`: it answers again, and a new map can be made in place of this one. */
export function skyMap(card: { lost(): void; back(): void }, woods: number[] = WOODS): SkyMap {
  const canvas = document.createElement("canvas");
  canvas.className = "sky-map";
  const onLost = (ev: Event) => {
    // (without this the browser never gives it back)
    ev.preventDefault();
    card.lost();
  };
  const onBack = () => card.back();
  canvas.addEventListener("webglcontextlost", onLost);
  canvas.addEventListener("webglcontextrestored", onBack);
  const ctx = canvas.getContext("webgl2", { alpha: false, antialias: false, preserveDrawingBuffer: true });
  if (!ctx) throw new Error("this computer's graphics cannot draw the map (WebGL 2 is missing)");
  const g: WebGL2RenderingContext = ctx;
  const fine = g.getExtension("EXT_color_buffer_float") !== null;

  const program = (fs: string, vs = VS) => {
    const pr = g.createProgram() as WebGLProgram;
    for (const [type, src] of [[g.VERTEX_SHADER, vs], [g.FRAGMENT_SHADER, fs]] as const) {
      const s = g.createShader(type) as WebGLShader;
      g.shaderSource(s, src);
      g.compileShader(s);
      if (!g.getShaderParameter(s, g.COMPILE_STATUS)) throw new Error(`shader: ${g.getShaderInfoLog(s) ?? ""}`);
      g.attachShader(pr, s);
    }
    for (const [i, name] of ["p", "aAt", "aHow"].entries()) g.bindAttribLocation(pr, i, name);
    g.linkProgram(pr);
    if (!g.getProgramParameter(pr, g.LINK_STATUS)) throw new Error(`shader: ${g.getProgramInfoLog(pr) ?? ""}`);
    const at = new Map<string, WebGLUniformLocation | null>();
    return {
      use: () => g.useProgram(pr),
      u: (name: string) => {
        if (!at.has(name)) at.set(name, g.getUniformLocation(pr, name));
        return at.get(name) ?? null;
      },
    };
  };
  const [mapP, shadeP, blurP, shareP, depthP] = [program(MAP_FS), program(SHADE_FS), program(BLUR_FS), program(SHARE_FS), program(DEPTH_FS)];
  const plantP = program(PLANT_FS, PLANT_VS);
  // (each sampler keeps its own unit: two kinds of texture may not share one)
  mapP.use();
  g.uniform1i(mapP.u("uTint"), 7);
  const quad = g.createBuffer();
  g.bindBuffer(g.ARRAY_BUFFER, quad);
  g.bufferData(g.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), g.STATIC_DRAW);
  g.enableVertexAttribArray(0);
  g.vertexAttribPointer(0, 2, g.FLOAT, false, 0, 0);
  g.pixelStorei(g.UNPACK_ALIGNMENT, 1);
  g.pixelStorei(g.UNPACK_COLORSPACE_CONVERSION_WEBGL, g.NONE);
  // the plants: one square each, placed and coloured by their own 8 bytes
  const squares = g.createVertexArray();
  const list = g.createBuffer();
  let plantCount = 0;
  g.bindVertexArray(squares);
  g.enableVertexAttribArray(0);
  g.vertexAttribPointer(0, 2, g.FLOAT, false, 0, 0);
  g.bindBuffer(g.ARRAY_BUFFER, list);
  g.enableVertexAttribArray(1);
  g.vertexAttribPointer(1, 2, g.UNSIGNED_SHORT, true, 8, 0);
  g.enableVertexAttribArray(2);
  g.vertexAttribPointer(2, 4, g.UNSIGNED_BYTE, false, 8, 4);
  g.vertexAttribDivisor(1, 1);
  g.vertexAttribDivisor(2, 1);
  g.bindVertexArray(null);

  const texture = (linear: boolean) => {
    const t = g.createTexture() as WebGLTexture;
    g.bindTexture(g.TEXTURE_2D, t);
    const f = linear ? g.LINEAR : g.NEAREST;
    for (const [k, v] of [[g.TEXTURE_MIN_FILTER, f], [g.TEXTURE_MAG_FILTER, f], [g.TEXTURE_WRAP_S, g.CLAMP_TO_EDGE], [g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE]]) g.texParameteri(g.TEXTURE_2D, k, v);
    return t;
  };
  const [height, snowT, maskT, sightT] = [texture(false), texture(true), texture(true), texture(true)];
  const [textT, tintT, leavesT, blankT] = [texture(false), texture(false), texture(false), texture(true)];
  /** (no season, no snow, no text) */
  g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, 1, 1, 0, g.RGBA, g.UNSIGNED_BYTE, new Uint8Array(4));
  /** The altitudes in view, painted on a sheet the size of the screen: red round the figures,
   * yellow the figures. */
  const sheet = document.createElement("canvas");
  let altitudes: Altitude[] = [];
  let written = "";
  let only = false;
  /** What is seen, as it is shown now, and the change under way: its rows, before and after. */
  let sighted: { n: number; v: Uint8Array } | null = null;
  let opening: { from: Uint8Array; to: Uint8Array; rows: [number, number]; since: number } | null = null;
  let mapped: { n: number; cover: Uint8Array; detail: Uint8Array } | null = null;
  let coloured = false;
  /** The masks of the ground as last sent. */
  let masks: { n: number; km: number; corner: [number, number]; m: Uint8Array } | null = null;
  // the shade, at 10 m: traced, then smoothed across and down
  const SHADE_N = 1000;
  const SHARE_N = 500;
  /** A sheet to draw on; `floats`: with half floats where the graphics card has them. */
  const sheetOf = (px: number, floats: boolean) => {
    const t = texture(true);
    const size = (w: number, h: number) => {
      g.activeTexture(g.TEXTURE0);
      g.bindTexture(g.TEXTURE_2D, t);
      if (floats && fine) g.texImage2D(g.TEXTURE_2D, 0, g.RGBA16F, w, h, 0, g.RGBA, g.HALF_FLOAT, null);
      else g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, w, h, 0, g.RGBA, g.UNSIGNED_BYTE, null);
    };
    size(px, px);
    const fb = g.createFramebuffer() as WebGLFramebuffer;
    g.bindFramebuffer(g.FRAMEBUFFER, fb);
    g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, t, 0);
    g.bindFramebuffer(g.FRAMEBUFFER, null);
    return { t, fb, size, w: px, h: px };
  };
  // the shade of two moments, between which the map passes, and that of the next one, traced a
  // slice a frame while the first two are shown: the sun moves without a stutter (user, 26 Dec)
  let [from_, to_, next] = [1, 2, 3].map(() => sheetOf(SHADE_N, true));
  const spare = sheetOf(SHADE_N, true);
  const share = [sheetOf(SHARE_N, true), sheetOf(SHARE_N, true)];
  const depthS = sheetOf(SHADE_N, true);
  const grove = sheetOf(1, false);
  const cut = sheetOf(1, false);

  interface Pic {
    t: WebGLTexture;
    px: number;
    x: number;
    y: number;
    km: number;
    /** What grows on each pixel. */
    season: WebGLTexture | null;
  }
  const pics = new Map<string, Pic>();
  let cells = 0;
  let km = 1;
  let from: [number, number] = [0, 0];
  let top = 0;
  let now: Light | null = null;
  let fog: FogLook | null = null;
  /** The sun whose shade is shown, and the one being traced: up to which row. */
  let traced: Light | null = null;
  let tracing: { l: Light; row: number; since: number } | null = null;
  /** The passage from a moment's shade to the next: when it began, and how long it takes. */
  let pass = { since: 0, ms: 0 };
  let deep = false;
  let at = { ox: 0, oy: 0, zoom: 1, detail: false };
  let asked = 0;

  const bind = (p: ReturnType<typeof program>, name: string, unit: number, t: WebGLTexture) => {
    g.activeTexture(g.TEXTURE0 + unit);
    g.bindTexture(g.TEXTURE_2D, t);
    g.uniform1i(p.u(name), unit);
  };
  const whole = (p: ReturnType<typeof program>) => {
    // the square upside down: row 0 of the texture is the north
    g.uniform4f(p.u("uBox"), 0, 0, 1, 1);
    g.uniform4f(p.u("uView"), 0, 1, 1, -1);
  };
  const onto = (sh: { fb: WebGLFramebuffer; w: number; h: number }) => {
    g.bindFramebuffer(g.FRAMEBUFFER, sh.fb);
    g.viewport(0, 0, sh.w, sh.h);
  };
  /** The hollows of the ground, once for a map. */
  const hollows = () => {
    if (deep) return;
    deep = true;
    depthP.use();
    whole(depthP);
    bind(depthP, "uHeight", 0, height);
    g.uniform1f(depthP.u("uKm"), km);
    g.uniform1f(depthP.u("uCells"), cells);
    onto(depthS);
    g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
    g.bindFramebuffer(g.FRAMEBUFFER, null);
  };
  /** Writes the altitudes of the view, always the same size; on the explorer's map only those on
   * ground they know at map detail, whole. */
  const write = (w: number, h: number, dpr: number) => {
    const key = [w, h, dpr, at.ox, at.oy, at.zoom].join(" ");
    if (key === written) return;
    written = key;
    if (sheet.width !== canvas.width || sheet.height !== canvas.height) [sheet.width, sheet.height] = [canvas.width, canvas.height];
    const c = sheet.getContext("2d");
    if (!c) return;
    c.setTransform(1, 0, 0, 1, 0, 0);
    c.fillStyle = "#000";
    c.fillRect(0, 0, sheet.width, sheet.height);
    c.font = '600 11px "IBM Plex Mono", monospace';
    c.textAlign = "center";
    c.textBaseline = "middle";
    c.lineWidth = 4;
    c.lineJoin = "round";
    c.strokeStyle = "#f00";
    c.fillStyle = "#ff0";
    const knows = (x: number, y: number) => {
      if (!only || !mapped) return true;
      const cell = (v: number) => Math.min(mapped!.n - 1, Math.max(0, Math.floor((v / km) * mapped!.n)));
      const k = cell(y) * mapped.n + cell(x);
      return mapped.cover[k] > 150 && mapped.detail[k] > 150;
    };
    for (const [x, y, turn, alt, from] of altitudes) {
      if (from > at.zoom * 1.01) break;
      const [sx, sy] = [(x - at.ox) * at.zoom, (y - at.oy) * at.zoom];
      if (sx < -20 || sy < -20 || sx > w + 20 || sy > h + 20) continue;
      const a = (turn * Math.PI) / 180;
      const [ex, ey] = [(Math.cos(a) * 16) / at.zoom, (Math.sin(a) * 16) / at.zoom];
      if (![-1, 0, 1].every((e) => knows(x + e * ex, y + e * ey))) continue;
      const [cos, sin] = [Math.cos(a) * dpr, Math.sin(a) * dpr];
      c.setTransform(cos, sin, -sin, cos, sx * dpr, sy * dpr);
      c.strokeText(String(alt), 0, 0.5);
      c.fillText(String(alt), 0, 0.5);
    }
    g.activeTexture(g.TEXTURE0 + 15);
    g.bindTexture(g.TEXTURE_2D, textT);
    g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, g.RGBA, g.UNSIGNED_BYTE, sheet);
  };
  /** Rows of the shade traced in a frame, while another is shown. */
  const SLICE = 64;
  /** How far apart two suns are, degrees; a jump is not passed through but shown at once. */
  const apart = (a: Light, b: Light) => {
    if (a.style !== b.style) return 180;
    const turn = Math.abs(((a.bearing - b.bearing + 540) % 360) - 180);
    return Math.hypot(a.sun - b.sun, turn * Math.cos((Math.min(a.sun, b.sun) * Math.PI) / 180));
  };
  const JUMP = 6;
  /** Traces the shade of a sun from row `a` to row `b` of `next`. */
  const traceRows = (l: Light, a: number, b: number) => {
    shadeP.use();
    whole(shadeP);
    bind(shadeP, "uHeight", 0, height);
    const t = (l.bearing * Math.PI) / 180;
    g.uniform2f(shadeP.u("uDir"), Math.sin(t), -Math.cos(t));
    g.uniform1f(shadeP.u("uRise"), Math.tan((Math.max(l.sun, 0.4) * Math.PI) / 180));
    g.uniform1f(shadeP.u("uTop"), top);
    // (a sun a little wider than the real one, so the softening shows on a map)
    g.uniform1f(shadeP.u("uSoft"), l.style === "cast" ? 0.035 : 0);
    g.uniform1f(shadeP.u("uKm"), km);
    g.uniform1f(shadeP.u("uCells"), cells);
    onto(next);
    g.enable(g.SCISSOR_TEST);
    g.scissor(0, a, SHADE_N, b - a);
    g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
    g.disable(g.SCISSOR_TEST);
  };
  /** Smooths the shade just traced (the cast shadows keep the edges the sun gives them). */
  const settle = (l: Light) => {
    if (l.style === "cast") return;
    shareP.use();
    whole(shareP);
    for (const [src, dst, dx, dy] of [[next, share[0], 1, 0], [share[0], share[1], 0, 1]] as const) {
      bind(shareP, "uSrc", 0, src.t);
      g.uniform2f(shareP.u("uStep"), dx / SHARE_N, dy / SHARE_N);
      g.uniform1f(shareP.u("uCut"), src === next ? 1 : 0);
      onto(dst);
      g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
    }
    blurP.use();
    whole(blurP);
    bind(blurP, "uShare", 1, share[1].t);
    for (const [src, dst, dx, dy] of [[next, spare, 1, 0], [spare, next, 0, 1]] as const) {
      bind(blurP, "uSrc", 0, src.t);
      g.uniform2f(blurP.u("uStep"), dx / SHADE_N, dy / SHADE_N);
      onto(dst);
      g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
    }
  };
  /** Follows the sun; true while there is more to do. */
  const follow = (l: Light): boolean => {
    if (!l.shadows || l.sun <= 0) return false;
    const t = performance.now();
    if (!traced || apart(traced, l) > JUMP) {
      traceRows(l, 0, SHADE_N);
      settle(l);
      [to_, next] = [next, to_];
      traced = { ...l };
      tracing = null;
      pass = { since: 0, ms: 0 };
      g.bindFramebuffer(g.FRAMEBUFFER, null);
      return false;
    }
    if (!tracing && apart(traced, l) > 0.02 && t >= pass.since + pass.ms) tracing = { l: { ...l }, row: 0, since: t };
    if (tracing) {
      const b = Math.min(SHADE_N, tracing.row + SLICE);
      traceRows(tracing.l, tracing.row, b);
      tracing.row = b;
      if (b === SHADE_N) {
        settle(tracing.l);
        [from_, to_, next] = [to_, next, from_];
        // (the passage lasts as long as the tracing did, while the next one is under way)
        pass = { since: t, ms: Math.min(600, t - tracing.since) };
        traced = tracing.l;
        tracing = null;
      }
      g.bindFramebuffer(g.FRAMEBUFFER, null);
    }
    return tracing !== null || t < pass.since + pass.ms || apart(traced, l) > 0.02;
  };
  /** The radius of a tree's symbol, css pixels: it grows more slowly than the ground (user, 26
   * Dec: plainly visible from close, the same drawing at every zoom). */
  const crown = (zoom: number) => 5 * Math.pow(zoom / 1000, 0.6);
  interface View {
    ox: number;
    oy: number;
    zoom: number;
    detail: boolean;
  }
  /** Draws the plants of a view on their own sheet, of the size of the picture made. */
  const grow = (v: View, w: number, h: number, dpr: number, just: boolean) => {
    if (grove.w !== w || grove.h !== h) {
      [grove.w, grove.h] = [w, h];
      grove.size(w, h);
    }
    onto(grove);
    g.clearColor(0, 0, 0, 0);
    g.clear(g.COLOR_BUFFER_BIT);
    if (plantCount && coloured) {
      plantP.use();
      bind(plantP, "uLeaves", 0, leavesT);
      bind(plantP, "uSnow", 1, snowed ? snowT : blankT);
      bind(plantP, "uSight", 2, sightT);
      g.uniform1f(plantP.u("uOnly"), just && pics.has("masses") && pics.has("far") ? 1 : 0);
      g.uniform1f(plantP.u("uPx"), 1 / v.zoom / dpr);
      const r = crown(v.zoom) * dpr;
      g.uniform4f(plantP.u("uView"), v.ox, v.oy, w / dpr / v.zoom, h / dpr / v.zoom);
      g.uniform2f(plantP.u("uSize"), w, h);
      g.uniform1f(plantP.u("uKm"), km);
      g.uniform2f(plantP.u("uFrom"), ...from);
      g.uniform1f(plantP.u("uR"), r);
      // (stones shrink with the ground from afar, so that they stay as sparse)
      g.uniform1f(plantP.u("uStone"), Math.min(r, (5 * v.zoom * dpr) / 1000));
      g.enable(g.BLEND);
      g.blendFunc(g.ONE, g.ONE_MINUS_SRC_ALPHA);
      g.bindVertexArray(squares);
      g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 4, plantCount);
      g.bindVertexArray(null);
      g.disable(g.BLEND);
    }
    g.bindFramebuffer(g.FRAMEBUFFER, null);
  };
  let snowed = true;
  /** Draws a view of the map on the screen, or on a sheet. */
  const paint = (into: WebGLFramebuffer | null, v: View, w: number, h: number, dpr: number, now: Light, just: boolean) => {
    g.bindFramebuffer(g.FRAMEBUFFER, into);
    g.viewport(0, 0, w, h);
    const [wide, high] = [w / dpr / v.zoom, h / dpr / v.zoom];
    mapP.use();
    bind(mapP, "uText", 15, into ? blankT : textT);
    bind(mapP, "uHeight", 1, height);
    bind(mapP, "uSnow", 2, snowed ? snowT : blankT);
    bind(mapP, "uPlants", 3, grove.t);
    bind(mapP, "uShade", 4, from_.t);
    bind(mapP, "uShadeB", 11, to_.t);
    g.uniform1f(mapP.u("uFade"), pass.ms ? Math.min(1, (performance.now() - pass.since) / pass.ms) : 1);
    bind(mapP, "uMask", 5, maskT);
    g.uniform4f(mapP.u("uView"), v.ox, v.oy, wide, high);
    g.uniform1f(mapP.u("uKm"), km);
    g.uniform2f(mapP.u("uFrom"), ...from);
    g.uniform1f(mapP.u("uCells"), cells);
    g.uniform1f(mapP.u("uPx"), 1 / (v.zoom * dpr));
    g.uniform4f(mapP.u("uSun"), now.sun, now.moon, now.shadows ? 1 : 0, now.through);
    const mass = pics.get("masses");
    const big = pics.get("far");
    const own = just && mass && big;
    g.uniform1f(mapP.u("uVeil"), own ? now.veilKnown : now.veil);
    bind(mapP, "uDepth", 14, depthS.t);
    g.uniform1f(mapP.u("uDeep"), { off: 0, half: 0.5, soft: 1 }[now.depth]);
    g.uniform1f(mapP.u("uExpose"), now.expose ? 1 : 0);
    g.uniform1f(mapP.u("uSat"), now.saturation);
    g.uniform1f(mapP.u("uOnly"), own ? 1 : 0);
    g.uniform2f(mapP.u("uCanvas"), dpr, h);
    if (fog) {
      for (const [name, c] of [["uFog", fog.colour], ["uInk", fog.ink]] as const) {
        const [r, v, b] = rgb(c);
        g.uniform3f(mapP.u(name), r / 255, v / 255, b / 255);
      }
      g.uniform1f(mapP.u("uPattern"), PATTERNS.indexOf(fog.pattern));
    }
    bind(mapP, "uSight", 9, sightT);
    bind(mapP, "uBig", 12, big?.t ?? sightT);
    bind(mapP, "uSeasonBig", 6, big?.season ?? blankT);
    bind(mapP, "uWoods", 13, pics.get("woods")?.t ?? maskT);
    bind(mapP, "uTint", 7, tintT);
    g.uniform1f(mapP.u("uCast"), now.style === "cast" ? 1 : 0);
    g.uniform2f(mapP.u("uFreeze"), now.riverIce, now.walkIce);
    // the whole map under its sheets, whichever came first
    for (const [name, p] of [...pics].sort(([a], [b]) => Number(b === "whole") - Number(a === "whole"))) {
      if (name === "masses" || name === "far" || name === "woods" || name.startsWith("ground_") || (name !== "whole" && !v.detail)) continue;
      if (p.x > v.ox + wide || p.y > v.oy + high || p.x + p.km < v.ox || p.y + p.km < v.oy) continue;
      bind(mapP, "uBase", 0, p.t);
      bind(mapP, "uSeason", 8, (coloured && p.season) || blankT);
      // the ground at map detail: the sheet's own where it is there, else the whole square's
      const near = pics.get(`ground_${name}`) ?? mass;
      bind(mapP, "uMass", 10, near?.t ?? sightT);
      g.uniform3f(mapP.u("uMassAt"), near?.x ?? 0, near?.y ?? 0, 1 / (near?.km ?? km));
      g.uniform4f(mapP.u("uBox"), p.x, p.y, p.km, p.km);
      // the picture smoothed over about 25 m, to tell its lines from its ground
      g.uniform1f(mapP.u("uLod"), Math.log2((0.025 * p.px) / p.km));
      g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
    }
    g.bindFramebuffer(g.FRAMEBUFFER, null);
  };
  /** The ground just seen opens softly, instead of all at once (user, 31 Dec); whether it still
   * does. */
  const open = (): boolean => {
    if (!opening || !sighted) return false;
    const { n, v } = sighted;
    const { from, to, rows, since } = opening;
    const t = Math.min(1, (performance.now() - since) / OPENS_MS);
    const [a, b] = [4 * n * rows[0], 4 * n * rows[1]];
    if (t < 1) for (let q = a; q < b; q++) v[q] = from[q - a] + (to[q] - from[q - a]) * t;
    else v.set(to.subarray(a, b), a);
    g.activeTexture(g.TEXTURE0);
    g.bindTexture(g.TEXTURE_2D, sightT);
    g.texSubImage2D(g.TEXTURE_2D, 0, 0, rows[0], n, rows[1] - rows[0], g.RGBA, g.UNSIGNED_BYTE, v.subarray(a, b));
    if (t >= 1) opening = null;
    return t < 1;
  };
  const draw = () => {
    asked = 0;
    const dpr = window.devicePixelRatio;
    const [w, h] = [canvas.clientWidth, canvas.clientHeight];
    if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
    }
    const css = getComputedStyle(canvas).backgroundColor.match(/[\d.]+/g)?.map(Number) ?? [20, 20, 20];
    const more = [now && cells ? follow(now) : false, open()].some(Boolean);
    if (now && cells && now.depth !== "off") hollows();
    if (now && cells && w) grow(at, canvas.width, canvas.height, dpr, only);
    g.viewport(0, 0, canvas.width, canvas.height);
    g.clearColor(css[0] / 255, css[1] / 255, css[2] / 255, 1);
    g.clear(g.COLOR_BUFFER_BIT);
    if (!now || !cells || !w) return;
    write(w, h, dpr);
    paint(null, at, canvas.width, canvas.height, dpr, now, only);
    if (more) ask();
  };
  const ask = () => {
    if (!asked) asked = requestAnimationFrame(draw);
  };
  return {
    canvas,
    ground(n, side, corner, heights, veg, water) {
      cells = n;
      km = side;
      from = corner;
      top = heights.reduce((a, b) => Math.max(a, b), 0);
      traced = tracing = null;
      deep = false;
      g.activeTexture(g.TEXTURE0);
      g.bindTexture(g.TEXTURE_2D, height);
      // the ground, and the ground without its smallest ribs, for the shadows
      const layers = new Float32Array(2 * n * n);
      const soft = smooth(heights, n);
      for (let k = 0; k < n * n; k++) layers.set([heights[k], soft[k]], 2 * k);
      g.texImage2D(g.TEXTURE_2D, 0, g.RG32F, n, n, 0, g.RG, g.FLOAT, layers);
      // forest; near any water; near still water
      const m = new Uint8Array(4 * n * n);
      for (let k = 0; k < n * n; k++) {
        if (woods.includes(veg[k])) m[4 * k] = 255;
        const still = STILL.includes(water[k]);
        if (!still && !RUNNING.includes(water[k])) continue;
        const [i, j] = [k % n, Math.floor(k / n)];
        for (let b = Math.max(0, j - 2); b <= Math.min(n - 1, j + 2); b++) {
          for (let a = Math.max(0, i - 2); a <= Math.min(n - 1, i + 2); a++) {
            m[4 * (b * n + a) + 1] = 255;
            if (still) m[4 * (b * n + a) + 2] = 255;
          }
        }
      }
      g.bindTexture(g.TEXTURE_2D, maskT);
      g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, n, n, 0, g.RGBA, g.UNSIGNED_BYTE, m);
      masks = { n, km, corner, m };
      ask();
    },
    hot(at) {
      if (!masks || !at.length) return;
      const { n, km, corner, m } = masks;
      for (const [x, y] of at) {
        const [i, j] = [Math.floor(((x - corner[0]) / km) * n), Math.floor(((y - corner[1]) / km) * n)];
        for (let b = Math.max(0, j - 2); b <= Math.min(n - 1, j + 2); b++) for (let a = Math.max(0, i - 2); a <= Math.min(n - 1, i + 2); a++) m[4 * (b * n + a) + 3] = 255;
      }
      g.activeTexture(g.TEXTURE0);
      g.bindTexture(g.TEXTURE_2D, maskT);
      g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, n, n, 0, g.RGBA, g.UNSIGNED_BYTE, m);
      ask();
    },
    day(n, snow, ice) {
      const v = new Uint8Array(2 * n * n);
      for (let k = 0; k < n * n; k++) [v[2 * k], v[2 * k + 1]] = [snow[k], ice[k]];
      g.activeTexture(g.TEXTURE0);
      g.bindTexture(g.TEXTURE_2D, snowT);
      g.texImage2D(g.TEXTURE_2D, 0, g.RG8, n, n, 0, g.RG, g.UNSIGNED_BYTE, v);
      ask();
    },
    plants(v) {
      plantCount = v.length / 8;
      g.bindBuffer(g.ARRAY_BUFFER, list);
      g.bufferData(g.ARRAY_BUFFER, v, g.STATIC_DRAW);
      ask();
    },
    colours(tint, leaves) {
      g.activeTexture(g.TEXTURE0);
      g.bindTexture(g.TEXTURE_2D, tintT);
      g.texImage2D(g.TEXTURE_2D, 0, g.RGBA16I, LATES, tint.length / 4 / LATES, 0, g.RGBA_INTEGER, g.SHORT, tint);
      g.bindTexture(g.TEXTURE_2D, leavesT);
      g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, LATES, leaves.length / 4 / LATES, 0, g.RGBA, g.UNSIGNED_BYTE, leaves);
      coloured = true;
      ask();
    },
    picture(name, im, season, x, y, side) {
      const old = pics.get(name);
      const t = old?.t ?? texture(true);
      g.activeTexture(g.TEXTURE0);
      g.bindTexture(g.TEXTURE_2D, t);
      g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, g.RGBA, g.UNSIGNED_BYTE, im);
      g.generateMipmap(g.TEXTURE_2D);
      g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MIN_FILTER, g.LINEAR_MIPMAP_LINEAR);
      let grows = old?.season ?? null;
      if (season) {
        grows ??= texture(false);
        g.bindTexture(g.TEXTURE_2D, grows);
        g.texImage2D(g.TEXTURE_2D, 0, g.RG8, g.RG, g.UNSIGNED_BYTE, season);
        season.close();
      }
      pics.set(name, { t, px: im.width, x, y, km: side, season: grows });
      im.close();
      ask();
    },
    drop(name) {
      const p = pics.get(name);
      if (p) g.deleteTexture(p.t);
      if (p?.season) g.deleteTexture(p.season);
      pics.delete(name);
      ask();
    },
    sight(n, seen, cover, detail, symbols, just) {
      const same = sighted?.n === n && only === just;
      only = just;
      mapped = { n, cover, detail };
      written = "";
      const v = new Uint8Array(4 * n * n);
      for (let k = 0; k < n * n; k++) {
        v[4 * k] = seen[k];
        v[4 * k + 1] = cover[k];
        v[4 * k + 2] = detail[k];
        v[4 * k + 3] = symbols[k];
      }
      if (same && sighted) {
        // (only the rows that change)
        const old = sighted.v;
        let [a, b] = [0, v.length - 1];
        while (a < v.length && v[a] === old[a]) a++;
        while (b > a && v[b] === old[b]) b--;
        opening = null;
        if (a === v.length) return;
        const rows: [number, number] = [Math.floor(a / 4 / n), Math.floor(b / 4 / n) + 1];
        opening = { from: old.slice(4 * n * rows[0], 4 * n * rows[1]), to: v, rows, since: performance.now() };
      } else {
        [sighted, opening] = [{ n, v }, null];
        g.activeTexture(g.TEXTURE0);
        g.bindTexture(g.TEXTURE_2D, sightT);
        g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, n, n, 0, g.RGBA, g.UNSIGNED_BYTE, v);
      }
      ask();
    },
    numbers(all) {
      altitudes = all;
      written = "";
      ask();
    },
    light(l) {
      now = l;
      ask();
    },
    fog(f) {
      fog = f;
      ask();
    },
    view(ox, oy, zoom, detail) {
      at = { ox, oy, zoom, detail };
      ask();
    },
    excerpt(x, y, zoom, width, height) {
      const v = { ox: x - width / 2 / zoom, oy: y - height / 2 / zoom, zoom, detail: true };
      if (cut.w !== width || cut.h !== height) {
        [cut.w, cut.h] = [width, height];
        cut.size(width, height);
      }
      const day: Light = { ...(now as Light), sun: 40, moon: 0, shadows: false, through: 1, veil: 0, veilKnown: 0, depth: "off", expose: false };
      snowed = false;
      grow(v, width, height, 1, false);
      paint(cut.fb, v, width, height, 1, day, false);
      snowed = true;
      const out = new ImageData(width, height);
      g.bindFramebuffer(g.FRAMEBUFFER, cut.fb);
      g.readPixels(0, 0, width, height, g.RGBA, g.UNSIGNED_BYTE, out.data);
      g.bindFramebuffer(g.FRAMEBUFFER, null);
      // (a sheet's first row is its lowest)
      const row = width * 4;
      const up = out.data.slice();
      for (let j = 0; j < height; j++) out.data.set(up.subarray((height - 1 - j) * row, (height - j) * row), j * row);
      ask();
      return out;
    },
    dispose() {
      if (asked) cancelAnimationFrame(asked);
      canvas.removeEventListener("webglcontextlost", onLost);
      canvas.removeEventListener("webglcontextrestored", onBack);
      g.getExtension("WEBGL_lose_context")?.loseContext();
    },
  };
}
