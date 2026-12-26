// Draws the test map with the snow, the ice, the sun's shadows and the night laid over it by the
// graphics card, so that a change of date or hour shows at once. The map's pictures come from
// the core; so do the numbers (snow and ice a cell, the sun, the light). The relief is
// told by the contours, by the sun's shadows, and by hollows a little darker than open ground
// whatever the sun (user, 23 and 25 Dec); the contours carry their altitudes.
// Two ways to draw the shadows, chosen in Settings: "flat" (the default), smoothed, one even tone with a clean edge;
// "cast", as the sun throws them, crisp by the ridge and softer the farther they fall.
// Neither has a border nor hides what the map shows. Fog is opaque: nothing shows beyond the sight range. Style of the night (NL9): glowing contours on graphite, the ground inside the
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
  /** The ground: heights (km) and masks of `n` x `n` cells, over `km` km. */
  ground(n: number, km: number, heights: Float32Array, veg: Uint8Array, water: Uint8Array): void;
  /** Snow and ice of a day, `n` x `n` cells. */
  day(n: number, snow: Uint8Array, ice: Uint8Array): void;
  /** What grows in each cell: its kind of ground and how late it is (core/src/mapdraw/tint.rs). */
  plants(kind: Uint8Array, late: Uint8Array): void;
  /** How the plants colour the ground on a day, for each kind and delay. */
  tint(day: number, v: Int16Array): void;
  has(day: number): boolean;
  /** The day whose plant colours are shown (its tint must be there). */
  season(day: number): void;
  /** Puts a picture of the map, drawn for a day, at (x, y) km, `km` wide; the same name
   * replaces it. */
  picture(name: string, im: ImageBitmap, x: number, y: number, km: number, day: number): void;
  drop(name: string): void;
  /** How clearly each cell shows now (84 a level), and the ground known, known at map detail and
   * known at every symbol, each with its smooth edge (sight.ts); with `only`, the map shows what
   * was seen and no more. */
  sight(n: number, now: Uint8Array, cover: Uint8Array, detail: Uint8Array, symbols: Uint8Array, only: boolean): void;
  /** The altitudes written along the contours. */
  numbers(all: Altitude[]): void;
  light(l: Light): void;
  fog(f: FogLook): void;
  /** The view: the corner of the screen in km, pixels a km. */
  view(ox: number, oy: number, zoom: number, detail: boolean): void;
  dispose(): void;
}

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

/** How far the relief stands above the line to the sun, from -1 to 1 (above 0: in the shade). */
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
  o = vec4(clamp(v, -1., 1.) * .5 + .5, 0., 0., 1.); }`;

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
precision highp float; in vec2 vUv; out vec4 o; uniform sampler2D uSrc; uniform vec2 uStep;
void main() { float s = 0., w = 0.; for (int i = -2; i <= 2; i++) { float k = exp(-float(i * i) / 1.3); s += k * texture(uSrc, vUv + float(i) * uStep).r; w += k; } o = vec4(s / w, 0., 0., 1.); }`;

/** The share of shaded ground round each point, over about 120 m, to tell the small shadows. */
const SHARE_FS = `#version 300 es
precision highp float; in vec2 vUv; out vec4 o; uniform sampler2D uSrc; uniform vec2 uStep; uniform float uCut;
void main() { float s = 0., w = 0.; for (int i = -8; i <= 8; i++) { float k = exp(-float(i * i) / 18.); float v = texture(uSrc, vUv + float(i) * uStep).r; s += k * (uCut > .5 ? step(.5, v) : v); w += k; } o = vec4(s / w, 0., 0., 1.); }`;

const MAP_FS = `#version 300 es
precision highp float; in vec2 vKm; in vec2 vUv; out vec4 o;
uniform sampler2D uBase, uSnow, uIce, uShade, uMask; uniform float uLod; uniform float uPx; // km a screen pixel
uniform vec4 uSun; // height, moon, shadows on, light through the clouds
uniform float uVeil, uOnly; uniform sampler2D uSight, uMass, uBig, uWoods, uShare, uDepth, uText; uniform float uDeep; uniform vec2 uCanvas; // (pixels a css pixel, height); the veil; only what was seen; how clearly; the ground at map detail, its big shapes
uniform vec3 uFog, uInk; uniform float uPattern; // the ground never seen: its colour, its pattern (PATTERNS) and the pattern's colour
uniform vec2 uFreeze; uniform float uPlants, uCast; uniform vec3 uMassAt; // corner of the picture at map detail, 1 / its side, km
uniform highp isampler2D uTintNow, uTintPic; uniform highp usampler2D uKind;
${HEIGHT}
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float soft(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f); return mix(mix(hash(i), hash(i + vec2(1., 0.)), f.x), mix(hash(i + vec2(0., 1.)), hash(i + 1.), f.x), f.y); }
float vn(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + 1.), f.x), f.y); }
// The edges of the known ground are frayed like the glaciers' (user, 24 Dec): the place where they
// are read is pushed about by a fractal noise, 130 m down to 8 m, so fingers and islands interlock.
vec2 fray(vec2 km) { vec2 w = vec2(0.); float a = .042, f = 8.5;
  for (int i = 0; i < 5; i++) { float k = 1. - smoothstep(.25, .8, f * uPx); if (k <= 0.) break;
    w += a * k * (vec2(soft(km * f), soft(km * f + 37.)) * 2. - 1.); a *= .60; f *= 2.05; km += 13.7; }
  return w; }
// The patterns of the ground never seen are fixed on the ground, each second mark fading in as the
// map comes closer, so they never slide nor jump when it zooms.
// Hachures, 3 to 6 pixels apart, across the direction given:
float hachures(vec2 across) { float dpr = uCanvas.x, px = uPx * dpr; float oct = log2(px * 6.), s = exp2(floor(oct)), f = fract(oct);
  // (both noises pass from one doubling of the spacing to the next without a step)
  float sway = mix(s * (soft(vKm / s * .027) - .5), 2. * s * (soft(vKm / s * .0135) - .5), f);
  float swell = mix(soft(vKm / s * .066 + 5.), soft(vKm / s * .033 + 5.), f);
  float v = dot(vKm, across) + sway * .7; float i = floor(v / s + .5), d = abs(v / s - i) * s / px;
  float a = clamp(mix(.3, .6, swell) + .5 / dpr - d, 0., 1.) * mix(1., 1. - f, mod(i, 2.)) * mix(.6, 1., swell);
  return a; }
// Dots, 6 to 12 pixels apart, in slanted rows:
float dots() { float dpr = uCanvas.x, px = uPx * dpr; float oct = log2(px * 12.), s = exp2(floor(oct)), f = fract(oct);
  vec2 q = vec2(vKm.x + vKm.y, vKm.y - vKm.x) * .70711 / s, i = floor(q + .5); float d = length(q - i) * s / px;
  float kept = max(mod(i.x, 2.), mod(i.y, 2.)) > .5 ? 1. - f : 1.; return clamp(1.25 + .5 / dpr - d, 0., 1.) * kept; }
// Grain, like the fibres and specks of a rough paper:
float grain() { float px = uPx * uCanvas.x, oct = log2(px * 2.), s = exp2(floor(oct)), f = fract(oct);
  return smoothstep(.45, .95, mix(soft(vKm / s), soft(vKm / s * .5), f) * .7 + mix(soft(vKm / s * .5 + 9.), soft(vKm / s * .25 + 9.), f) * .3); }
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
// a line w pixels wide where v crosses a multiple of s; under one pixel it gets fainter instead
float line(float v, float s, float d, float w) { float t = abs(fract(v / s - .5) - .5) * s / max(d, 1e-9); return clamp(max(w, 1.) * .5 + .5 - t, 0., 1.) * min(w, 1.); }
// the width of the 20 m contours, in pixels: it follows the zoom, more slowly than the ground
// (0.4 with 10 km on the screen, 1.2 at 1 m a pixel, 2.1 at the closest; user, 24 Dec)
float pen() { float dpr = uCanvas.x; return .4 * pow(.0137 / (uPx * dpr), .42) * dpr; }
// The plants' colours of the day: a picture drawn for another day is recoloured, each kind of
// ground by its own table, smoothly between neighbouring cells.
vec4 change(vec2 c) { // the colour added (rgb) and the share kept (a) at a cell
  ivec2 k = ivec2(texelFetch(uKind, ivec2(clamp(c, vec2(0.), vec2(uCells - 1.))), 0).rg); if (k.x == 0) return vec4(0., 0., 0., 1.);
  vec4 a = vec4(texelFetch(uTintPic, k.yx, 0)) / vec4(vec3(32. * 255.), 8192.), b = vec4(texelFetch(uTintNow, k.yx, 0)) / vec4(vec3(32. * 255.), 8192.);
  float s = b.a / max(a.a, .3); return vec4(b.rgb - a.rgb * s, s); }
vec4 season() { vec2 c = vKm / uKm * uCells - .5; vec2 b = floor(c), f = c - b;
  return mix(mix(change(b), change(b + vec2(1., 0.)), f.x), mix(change(b + vec2(0., 1.)), change(b + 1.), f.x), f.y); }
void main() {
  vec2 uv = vKm / uKm; vec4 pic = texture(uBase, vUv); vec3 base = pic.rgb; vec3 far = textureLod(uBase, vUv, uLod).rgb;
  // clarity: 1 big shapes, 2 map detail, 3 every symbol
  vec4 st = texture(uSight, uOnly > .5 ? uv + fray(vKm) / uKm : uv); vec2 cell = 1. / vec2(textureSize(uSight, 0)); float known = 3., edge = st.g;
  // (what is in view now fades out softly, never along the 20 m cells)
  vec2 wuv = uv + cell * 1.1 * (vec2(soft(vKm * 31.), soft(vKm * 31. + 57.)) + .6 * vec2(soft(vKm * 83. + 11.), soft(vKm * 83. + 91.)) - .8); float eye = 0.;
  for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) eye += (i == 0 ? .5 : .25) * (j == 0 ? .5 : .25) * texture(uSight, wuv + cell * .9 * vec2(i, j)).r * 255. / 84.;
  // (three drawings, each a clean map of its own, with a sharp edge between them: user, 24 Dec)
  if (uOnly > .5) { vec2 e = st.ba, w = max(fwidth(e), vec2(1e-3)), in2 = smoothstep(.42 - w, .42 + w, e);
    float two = in2.x, three = min(in2.x, in2.y); known = 1. + two + three;
    vec4 mass4 = close(uMass, (vKm - uMassAt.xy) * uMassAt.z), big4 = close(uBig, uv); vec3 mass = mass4.rgb, big = big4.rgb;
    pic.a = mix(mix(big4.a, mass4.a, two), pic.a, three);
    base = mix(mix(mix(big, vec3(.955, .945, .90), .30), mass, two), base, three); far = mix(mix(big, mass, two), far, three); }
  // trees, stones, cliff marks and streams stand before the contours: how much they hide here,
  // whole even where they are painted thin (the pictures' transparency: write_webp_over in core/src/mapdraw/mod.rs)
  // the altitudes along the contours: the ground round the figures, and the figures (user, 25 Dec)
  vec2 text = texelFetch(uText, ivec2(gl_FragCoord.x, uCanvas.y - gl_FragCoord.y), 0).rg;
  float clear_ = 1. - smoothstep(.08, .4, (1. - pic.a) * 255. / 200.);
  vec4 mask = texture(uMask, uv); { vec2 w = texture(uWoods, uv).rg; mask.r = mix(w.g, w.r, step(1.5, known)); } // forests along their drawn edge
  vec3 hg = heightAt(vKm); vec3 col = base;
  // still and running water keep their own colour on the map: read there, near water only
  float wat = (1. - smoothstep(.035, .09, distance(base, vec3(.663, .816, .878)))) * step(.02, mask.g);
  if (uPlants > .5) { vec4 t = season(); 
    // water and the grey of bare rock keep their colour
    float sat = max(base.r, max(base.g, base.b)) - min(base.r, min(base.g, base.b)); float rock = (1. - smoothstep(.09, .2, sat)) * (1. - smoothstep(.55, .7, lum(base)));
    vec4 w = mix(t, vec4(0., 0., 0., 1.), max(wat, rock)); base = clamp(base * w.a + w.rgb, 0., 1.); far = clamp(far * w.a + w.rgb, 0., 1.); }
  col = base; float ice = texture(uIce, uv).r * 255.; float lake = step(.5, mask.b);
  float frozen = wat * mix(step(uFreeze.x, ice), step(1., ice), lake);
  // the snow: patches where it is thin, a whole cover from about 15 cm, and a thin edge line
  float cm = pow(texture(uSnow, uv).r * 25.5, 2.);
  float fill = smoothstep(15., 90., cm); // deep snow buries the small marks of the ground
  float n = .55 * vn(vKm * 9.) + .3 * vn(vKm * 23. + 7.) + .15 * vn(vKm * 61. + 3.);
  float f = sqrt(cm / 15.) - (.12 + .95 * n); float fw = max(fwidth(f), 1e-4);
  float snow = smoothstep(-fw, fw, f) * (1. - wat * (1. - frozen));
  float rim = (1. - smoothstep(0., 1.6, abs(f) / fw)) * step(1e-3, cm) * (1. - wat);
  if (frozen > 0.) { float thin = step(ice, uFreeze.y) * step(fract((vKm.x + vKm.y) / (uPx * 8.)), .4) * lake; col = mix(col, mix(vec3(.867, .914, .941), base, thin), frozen); }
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
    float shaded = uSun.z > .5 && uSun.x > 0. ? smoothstep(-.05, .05, texture(uShade, uv).r - .5) : 0.;
    // (white ground darkens less: user, 26 Dec)
    k *= 1. - .45 * max(snow, smoothstep(.02, .08, far.b - far.r) * smoothstep(.62, .78, lum(far)));
    float part = uDeep * smoothstep(1.25, 1.85, known) * (1. - wat);
    col *= 1. - k * part * (uSun.z > .5 && uSun.x > 0. ? mix(.75, .5, shaded) : 1.) * mix(vec3(.38, .36, .31), vec3(.32, .30, .26), snow);
    col = min(col * (1. + .09 * high * part), max(col, vec3(.985))); }
  // the contours carry the relief: lines over the ground, behind the symbols (user, 24 Dec)
  // (brown, grey on rock, blue on ice and snow); not on cliffs nor water
  { float dpr = uCanvas.x, gs = length(hg.yz) * uPx; float open_ = (1. - step(1.2, length(hg.yz))) * (1. - wat);
    float g20 = gs * dpr;
    float l20 = line(hg.x, .02, gs, pen()) * (1. - smoothstep(.0032, .0062, g20)), l100 = line(hg.x, .1, gs, pen() * 1.5) * (1. - smoothstep(.017, .034, g20));
    float sat = max(far.r, max(far.g, far.b)) - min(far.r, min(far.g, far.b));
    float icy = max(smoothstep(.02, .08, far.b - far.r) * (1. - wat), snow), rocky = (1. - smoothstep(.05, .12, sat)) * (1. - icy);
    open_ *= smoothstep(1.25, 1.85, known) * clear_;
    text *= smoothstep(1.5, 1.85, known); open_ *= 1. - text.r;
    // (the colours and strengths of the 20 m map: core/src/mapdraw/draw.rs)
    vec3 thin = mix(mix(vec3(.769, .604, .439), vec3(.604, .580, .549), rocky), vec3(.498, .690, .824), icy), thick = mix(mix(vec3(.647, .463, .290), vec3(.467, .443, .416), rocky), vec3(.498, .690, .824), icy);
    col = mix(col, thin, l20 * mix(.6, .5, icy) * open_); col = mix(col, thick, l100 * mix(.9, .8, icy) * open_);
    // the figures stand on the plain ground, before trees and stones, in the ink of their contour, darker
    vec3 plain = mix(far, vec3(.965, .975, .985), snow * (.86 + .14 * smoothstep(10., 60., cm)));
    col = mix(col, plain, .8 * text.r);
    col = mix(col, mix(mix(vec3(.435, .271, .141), vec3(.29, .27, .25), rocky), vec3(.184, .424, .592), icy), text.g); }
  // the sun
  float el = uSun.x; float day = clamp((el + 6.) / 7., 0., 1.); vec3 lit = vec3(1.);
  if (uSun.z > .5) {
    float s = texture(uShade, uv).r - .5;
    // small shadows lost in the sun are of steps of a few metres: left out (user, 23 Dec)
    if (uCast < .5) s -= .6 * (1. - smoothstep(.08, .24, texture(uShare, uv).r));
    float sw = max(fwidth(s), 1e-4); float sh = uCast > .5 ? smoothstep(-.5, .5, s) : smoothstep(-sw, sw, s);
    float low = clamp(1. - (el - 1.) / 11., 0., 1.); // the last hour's warm light, on what the sun still touches
    vec3 sunny = mix(vec3(1.), vec3(1.05, .965, .84), low);
    vec3 shady = mix(vec3(.73, .765, .85), vec3(.66, .685, .80), low) * (uCast > .5 ? .93 : 1.);
    shady = mix(shady, vec3(lum(shady)) * vec3(.99, 1., 1.025), .85 * snow); // on snow the shade is a plain grey
    if (el <= 0.) sunny = shady;
    lit = mix(sunny, shady, sh);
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
/** Still water: lake, oxbow, pond; running or seasonal water. */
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

export function skyMap(woods: number[] = WOODS): SkyMap {
  const canvas = document.createElement("canvas");
  canvas.className = "sky-map";
  const ctx = canvas.getContext("webgl2", { alpha: false, antialias: false, preserveDrawingBuffer: true });
  if (!ctx) throw new Error("this computer's graphics cannot draw the map (WebGL 2 is missing)");
  const g: WebGL2RenderingContext = ctx;
  const fine = g.getExtension("EXT_color_buffer_float") !== null;

  const program = (fs: string) => {
    const pr = g.createProgram() as WebGLProgram;
    for (const [type, src] of [[g.VERTEX_SHADER, VS], [g.FRAGMENT_SHADER, fs]] as const) {
      const s = g.createShader(type) as WebGLShader;
      g.shaderSource(s, src);
      g.compileShader(s);
      if (!g.getShaderParameter(s, g.COMPILE_STATUS)) throw new Error(`shader: ${g.getShaderInfoLog(s) ?? ""}`);
      g.attachShader(pr, s);
    }
    g.bindAttribLocation(pr, 0, "p");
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
  // (each sampler keeps its own unit: two kinds of texture may not share one)
  mapP.use();
  for (const [name, unit] of [["uTintPic", 6], ["uTintNow", 7], ["uKind", 8]] as const) g.uniform1i(mapP.u(name), unit);
  const quad = g.createBuffer();
  g.bindBuffer(g.ARRAY_BUFFER, quad);
  g.bufferData(g.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), g.STATIC_DRAW);
  g.enableVertexAttribArray(0);
  g.vertexAttribPointer(0, 2, g.FLOAT, false, 0, 0);
  g.pixelStorei(g.UNPACK_ALIGNMENT, 1);

  const texture = (linear: boolean) => {
    const t = g.createTexture() as WebGLTexture;
    g.bindTexture(g.TEXTURE_2D, t);
    const f = linear ? g.LINEAR : g.NEAREST;
    for (const [k, v] of [[g.TEXTURE_MIN_FILTER, f], [g.TEXTURE_MAG_FILTER, f], [g.TEXTURE_WRAP_S, g.CLAMP_TO_EDGE], [g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE]]) g.texParameteri(g.TEXTURE_2D, k, v);
    return t;
  };
  const [height, snowT, iceT, maskT, kindT, sightT] = [texture(false), texture(true), texture(true), texture(true), texture(false), texture(true)];
  const textT = texture(false);
  /** The altitudes in view, painted on a sheet the size of the screen: red round the figures,
   * yellow the figures. */
  const sheet = document.createElement("canvas");
  let altitudes: Altitude[] = [];
  let written = "";
  let only = false;
  let mapped: { n: number; cover: Uint8Array; detail: Uint8Array } | null = null;
  // the plants' colours of the days in use: the one shown and those the pictures were drawn for
  const tints = new Map<number, WebGLTexture>();
  let shown = 0;
  let planted = false;
  // the shade, at 10 m: traced, then smoothed across and down
  const SHADE_N = 1000;
  const SHARE_N = 500;
  // (the last one: how much of the sky the ground hides)
  const shade = [SHADE_N, SHADE_N, SHARE_N, SHARE_N, SHADE_N].map((side, i) => {
    const t = texture(true);
    if (fine && i === 4) g.texImage2D(g.TEXTURE_2D, 0, g.RG16F, side, side, 0, g.RG, g.HALF_FLOAT, null);
    else if (fine) g.texImage2D(g.TEXTURE_2D, 0, g.R16F, side, side, 0, g.RED, g.HALF_FLOAT, null);
    else g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, side, side, 0, g.RGBA, g.UNSIGNED_BYTE, null);
    const fb = g.createFramebuffer() as WebGLFramebuffer;
    g.bindFramebuffer(g.FRAMEBUFFER, fb);
    g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, t, 0);
    return { t, fb };
  });
  g.bindFramebuffer(g.FRAMEBUFFER, null);

  interface Pic {
    t: WebGLTexture;
    px: number;
    x: number;
    y: number;
    km: number;
    day: number;
  }
  const pics = new Map<string, Pic>();
  let cells = 0;
  let km = 1;
  let top = 0;
  let now: Light | null = null;
  let fog: FogLook | null = null;
  let traced = "";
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
  /** The hollows of the ground, once for a map. */
  const hollows = () => {
    if (deep) return;
    deep = true;
    depthP.use();
    whole(depthP);
    bind(depthP, "uHeight", 0, height);
    g.uniform1f(depthP.u("uKm"), km);
    g.uniform1f(depthP.u("uCells"), cells);
    g.viewport(0, 0, SHADE_N, SHADE_N);
    g.bindFramebuffer(g.FRAMEBUFFER, shade[4].fb);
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
  const trace = (l: Light) => {
    const key = l.shadows && l.sun > 0 ? `${l.sun.toFixed(2)} ${l.bearing.toFixed(2)} ${l.style}` : "none";
    if (key === traced || key === "none") return;
    traced = key;
    g.viewport(0, 0, SHADE_N, SHADE_N);
    shadeP.use();
    whole(shadeP);
    bind(shadeP, "uHeight", 0, height);
    const b = (l.bearing * Math.PI) / 180;
    g.uniform2f(shadeP.u("uDir"), Math.sin(b), -Math.cos(b));
    g.uniform1f(shadeP.u("uRise"), Math.tan((Math.max(l.sun, 0.4) * Math.PI) / 180));
    g.uniform1f(shadeP.u("uTop"), top);
    // (a sun a little wider than the real one, so the softening shows on a map)
    g.uniform1f(shadeP.u("uSoft"), l.style === "cast" ? 0.035 : 0);
    g.uniform1f(shadeP.u("uKm"), km);
    g.uniform1f(shadeP.u("uCells"), cells);
    g.bindFramebuffer(g.FRAMEBUFFER, shade[0].fb);
    g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
    // (the cast shadows keep the edges the sun gives them)
    if (l.style === "cast") {
      g.bindFramebuffer(g.FRAMEBUFFER, null);
      return;
    }
    shareP.use();
    whole(shareP);
    g.viewport(0, 0, SHARE_N, SHARE_N);
    for (const [from, to, dx, dy] of [[0, 2, 1, 0], [2, 3, 0, 1]] as const) {
      bind(shareP, "uSrc", 0, shade[from].t);
      g.uniform2f(shareP.u("uStep"), dx / SHARE_N, dy / SHARE_N);
      g.uniform1f(shareP.u("uCut"), from === 0 ? 1 : 0);
      g.bindFramebuffer(g.FRAMEBUFFER, shade[to].fb);
      g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
    }
    g.viewport(0, 0, SHADE_N, SHADE_N);
    blurP.use();
    whole(blurP);
    for (const [from, to, dx, dy] of [[0, 1, 1, 0], [1, 0, 0, 1]] as const) {
      bind(blurP, "uSrc", 0, shade[from].t);
      g.uniform2f(blurP.u("uStep"), dx / SHADE_N, dy / SHADE_N);
      g.bindFramebuffer(g.FRAMEBUFFER, shade[to].fb);
      g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
    }
    g.bindFramebuffer(g.FRAMEBUFFER, null);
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
    if (now && cells) trace(now);
    if (now && cells && now.depth !== "off") hollows();
    g.viewport(0, 0, canvas.width, canvas.height);
    g.clearColor(css[0] / 255, css[1] / 255, css[2] / 255, 1);
    g.clear(g.COLOR_BUFFER_BIT);
    if (!now || !cells || !w) return;
    write(w, h, dpr);
    mapP.use();
    bind(mapP, "uText", 15, textT);
    bind(mapP, "uHeight", 1, height);
    bind(mapP, "uSnow", 2, snowT);
    bind(mapP, "uIce", 3, iceT);
    bind(mapP, "uShade", 4, shade[0].t);
    bind(mapP, "uMask", 5, maskT);
    g.uniform4f(mapP.u("uView"), at.ox, at.oy, w / at.zoom, h / at.zoom);
    g.uniform1f(mapP.u("uKm"), km);
    g.uniform1f(mapP.u("uCells"), cells);
    g.uniform1f(mapP.u("uPx"), 1 / (at.zoom * dpr));
    g.uniform4f(mapP.u("uSun"), now.sun, now.moon, now.shadows ? 1 : 0, now.through);
    const mass = pics.get("masses");
    const big = pics.get("far");
    g.uniform1f(mapP.u("uVeil"), only && mass && big ? now.veilKnown : now.veil);
    bind(mapP, "uShare", 11, shade[3].t);
    bind(mapP, "uDepth", 14, shade[4].t);
    g.uniform1f(mapP.u("uDeep"), { off: 0, half: 0.5, soft: 1 }[now.depth]);
    g.uniform1f(mapP.u("uOnly"), only && mass && big ? 1 : 0);
    g.uniform2f(mapP.u("uCanvas"), dpr, canvas.height);
    if (fog) {
      for (const [name, c] of [["uFog", fog.colour], ["uInk", fog.ink]] as const) {
        const [r, v, b] = rgb(c);
        g.uniform3f(mapP.u(name), r / 255, v / 255, b / 255);
      }
      g.uniform1f(mapP.u("uPattern"), PATTERNS.indexOf(fog.pattern));
    }
    bind(mapP, "uSight", 9, sightT);
    bind(mapP, "uBig", 12, big?.t ?? sightT);
    bind(mapP, "uWoods", 13, pics.get("woods")?.t ?? maskT);
    g.uniform1f(mapP.u("uCast"), now.style === "cast" ? 1 : 0);
    g.uniform2f(mapP.u("uFreeze"), now.riverIce, now.walkIce);
    // the whole map under its sheets, whichever came first
    for (const [name, p] of [...pics].sort(([a], [b]) => Number(b === "whole") - Number(a === "whole"))) {
      if (name === "masses" || name === "far" || name === "woods" || name.startsWith("ground_") || (name !== "whole" && !at.detail)) continue;
      if (p.x > at.ox + w / at.zoom || p.y > at.oy + h / at.zoom || p.x + p.km < at.ox || p.y + p.km < at.oy) continue;
      bind(mapP, "uBase", 0, p.t);
      // the ground at map detail: the sheet's own where it is there, else the whole square's
      const near = pics.get(`ground_${name}`) ?? mass;
      bind(mapP, "uMass", 10, near?.t ?? sightT);
      g.uniform3f(mapP.u("uMassAt"), near?.x ?? 0, near?.y ?? 0, 1 / (near?.km ?? km));
      g.uniform4f(mapP.u("uBox"), p.x, p.y, p.km, p.km);
      const [a, b] = [tints.get(p.day), tints.get(shown)];
      g.uniform1f(mapP.u("uPlants"), planted && a && b && a !== b ? 1 : 0);
      if (a && b) {
        bind(mapP, "uTintPic", 6, a);
        bind(mapP, "uTintNow", 7, b);
      }
      bind(mapP, "uKind", 8, kindT);
      // the picture smoothed over about 25 m, to tell its lines from its ground
      g.uniform1f(mapP.u("uLod"), Math.log2((0.025 * p.px) / p.km));
      g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
    }
  };
  const ask = () => {
    if (!asked) asked = requestAnimationFrame(draw);
  };
  const bytes = (t: WebGLTexture, n: number, v: Uint8Array) => {
    g.activeTexture(g.TEXTURE0);
    g.bindTexture(g.TEXTURE_2D, t);
    g.texImage2D(g.TEXTURE_2D, 0, g.R8, n, n, 0, g.RED, g.UNSIGNED_BYTE, v);
  };

  return {
    canvas,
    ground(n, side, heights, veg, water) {
      cells = n;
      km = side;
      top = heights.reduce((a, b) => Math.max(a, b), 0);
      traced = "";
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
      ask();
    },
    day(n, snow, ice) {
      bytes(snowT, n, snow);
      bytes(iceT, n, ice);
      ask();
    },
    plants(kind, late) {
      const n = Math.round(Math.sqrt(kind.length));
      const v = new Uint8Array(2 * n * n);
      for (let k = 0; k < n * n; k++) v.set([kind[k], late[k]], 2 * k);
      g.activeTexture(g.TEXTURE0);
      g.bindTexture(g.TEXTURE_2D, kindT);
      g.texImage2D(g.TEXTURE_2D, 0, g.RG8UI, n, n, 0, g.RG_INTEGER, g.UNSIGNED_BYTE, v);
      planted = true;
      ask();
    },
    tint(day, v) {
      const t = tints.get(day) ?? texture(false);
      g.activeTexture(g.TEXTURE0);
      g.bindTexture(g.TEXTURE_2D, t);
      g.texImage2D(g.TEXTURE_2D, 0, g.RGBA16I, LATES, v.length / 4 / LATES, 0, g.RGBA_INTEGER, g.SHORT, v);
      tints.set(day, t);
      // only the days in use are kept
      const used = new Set([day, shown, ...[...pics.values()].map((p) => p.day)]);
      for (const [d, old] of tints) {
        if (tints.size <= 24) break;
        if (used.has(d)) continue;
        g.deleteTexture(old);
        tints.delete(d);
      }
      ask();
    },
    has: (day) => tints.has(day),
    season(day) {
      shown = day;
      ask();
    },
    picture(name, im, x, y, side, day) {
      const old = pics.get(name);
      const t = old?.t ?? texture(true);
      g.activeTexture(g.TEXTURE0);
      g.bindTexture(g.TEXTURE_2D, t);
      g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, g.RGBA, g.UNSIGNED_BYTE, im);
      g.generateMipmap(g.TEXTURE_2D);
      g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MIN_FILTER, g.LINEAR_MIPMAP_LINEAR);
      pics.set(name, { t, px: im.width, x, y, km: side, day });
      im.close();
      ask();
    },
    drop(name) {
      const p = pics.get(name);
      if (p) g.deleteTexture(p.t);
      pics.delete(name);
      ask();
    },
    sight(n, seen, cover, detail, symbols, just) {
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
      g.activeTexture(g.TEXTURE0);
      g.bindTexture(g.TEXTURE_2D, sightT);
      g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, n, n, 0, g.RGBA, g.UNSIGNED_BYTE, v);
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
    dispose() {
      if (asked) cancelAnimationFrame(asked);
      g.getExtension("WEBGL_lose_context")?.loseContext();
    },
  };
}
