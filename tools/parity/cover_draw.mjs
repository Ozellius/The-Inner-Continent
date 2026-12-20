// Draws the 20 m cover the way the Biome Atlas prototype draws its sheets (palette `C`, the
// cover layers of the climate sheet, `forest`, `treeDots`, `marsh` and the tussocks), for review:
// pale cover tints with slow, soft tone patches (toned halfway between the first Atlas drawing and the 2c-3 tone-down, the user's default), forest tints by density with a drawn edge, tree
// symbols by form (broadleaf rings, conifer triangles, tropical dots), scattered trees, shrubs,
// tussocks ("v"), marsh marks, scree dots, gentle shading and brown contours. Symbols sit on
// grids fixed to world positions, so neighbouring pictures agree.

const C = {
  paper: [242, 238, 227], meadow: [226, 237, 201], steppe: [233, 226, 192], steppeDark: [228, 219, 179], steppeLight: [238, 233, 206],
  tundra: [227, 230, 218], sand: [243, 228, 190], salt: [236, 234, 226], marsh: [220, 230, 210], bog: [230, 228, 204], heath: [210, 216, 182], scrub: [214, 226, 178],
  forest: [202, 224, 176], forestDense: [183, 213, 155], forestOpen: [221, 235, 201], forestEdge: [153, 186, 135],
  rain: [166, 204, 139], rainDeep: [155, 196, 127], rock: [232, 225, 214], water: [169, 208, 224], waterLine: [79, 143, 192],
  tree: [96, 138, 81], tropic: [82, 125, 72], shrub: [137, 151, 101], savTree: [122, 138, 85], tussock: [157, 146, 105], marshSym: [133, 160, 119],
  scree: [133, 126, 116], gravel: [229, 225, 214], gravelDot: [140, 140, 136], fan: [236, 230, 210], fanDot: [176, 164, 138], contour: [196, 154, 112], contourJg: [168, 124, 82], contourIdx: [165, 118, 74],
  ice: [234, 244, 248], iceLine: [127, 176, 210], crev: [110, 160, 200], moraine: [228, 222, 208], moraineDot: [138, 106, 74], polyLine: [158, 170, 150],
  rockC: [154, 148, 140], rockCi: [119, 113, 106], cliff: [58, 46, 38], hatch: [58, 52, 48], hatchLime: [90, 62, 42], hatchHi: [107, 74, 50], rockHi: [233, 219, 200],
  slip: [201, 162, 106], duneBody: [214, 176, 118], duneCrest: [138, 90, 46], barchan: [244, 226, 180], barchanLine: [201, 174, 124],
};
// cliffs (Atlas `cliffs`): slope (km/km) where a wall counts as a cliff band, and where contours stop
const CLIFF = 1.68, CLIFF_V = 2.0;
// rock hatching slopes, absolute so tiles stay seamless: the Atlas uses sheet quantiles (s50, s85 = q88 >= 0.55, s95 = q96 >= 0.8,
// cliffs above 1.05 s95, no contours above q98.5); these are those quantiles measured on 20 m mountain windows (T14, T20, 5 Dec)
const S50 = 0.7, S85 = 1.3, S95 = 1.6;
const G_ROCK = 1, G_SCREE = 2, G_GRAVEL = 4, G_FAN = 22, G_ICE = 14, G_ICEFALL = 15, G_MORAINE = 16, G_POLY = 21, G_MARSH = 5, G_SAND = 6, G_WATER = 13, G_BEACH = 18, G_BOG = 20, G_SALT = 10, G_BAD = 9, G_LAP = 23, G_LAVA = 8, G_ASH = 11, G_SNOW = 7;
const V_GRASS = 1, V_STEPPE = 2, V_TUNDRA = 3, V_SCRUB = 4, V_FOREST = 5, V_RAIN = 6, V_REEDS = 7, V_HEATH = 8, V_KRUMM = 9, V_SWAMP = 10, V_MANG = 11, G_MUD = 24;
const F_CONIFER = 1, F_TROPICAL = 2, F_THORN = 3;

function hash(i, j, s) {
  let h = (Math.imul(i | 0, 374761393) + Math.imul(j | 0, 668265263) + Math.imul(s | 0, 2246822519)) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
function vnoise(x, y, s) {
  const i = Math.floor(x), j = Math.floor(y), fx = x - i, fy = y - j, u = fx * fx * (3 - 2 * fx), v = fy * fy * (3 - 2 * fy);
  const a = hash(i, j, s), b = hash(i + 1, j, s), c = hash(i, j + 1, s), d = hash(i + 1, j + 1, s);
  return (a * (1 - u) + b * u) * (1 - v) + (c * (1 - u) + d * u) * v;
}
function fbm(x, y, s, oct = 3) { let t = 0, a = 0.5, f = 1, n = 0; for (let o = 0; o < oct; o++) { t += a * vnoise(x * f, y * f, s + o * 17); n += a; a *= 0.5; f *= 2; } return t / n; }
const mix = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);

// Scale (ready for the baked zoom levels, TS7): `mpp` metres per pixel, 5 by default (the Atlas
// scale). `symbols`: "screen" (default) keeps symbols at their Atlas size in pixels and spaces
// them by the same pixel steps, so a smaller scale shows fewer, generalised symbols; "ground"
// keeps them fixed to the ground (they grow and shrink with the zoom). `contour` and `index`:
// contour interval and index interval, km (20 m and 100 m by default).
//
// cover: { N, x0, y0 (km, the window's corner in the world), E, W (water), G, V, VD, T (trees), F (form) }; rivers: lines [x, y, w, dry]
// Returns { rgb, PX }: the picture and its side in pixels.
export function drawCover(cv, rivers, count, opts = {}) {
  const { N, E, W, G, V, VD, T, F } = cv; // A (optional): high-mountain strength, 0-255
  const mPx = opts.mpp || 5, symbols = opts.symbols || "screen", ci = opts.contour || 0.02, ii = opts.index || 0.1;
  const PX = Math.round(count * 1000 / mPx);
  // symbol size factor (Atlas pixels to picture pixels) and symbol spacing factor (Atlas metres to metres)
  const sc = symbols === "ground" ? 5 / mPx : 1, stepK = symbols === "ground" ? 1 : mPx / 5;
  const scale = PX / N, kmPx = count / PX;
  // geothermal fields (slice 3): the field's cells are patchy, so they are blurred into one
  // ground (as the approved mock-up, 19 Dec) and cut with a noise for a ragged edge; GM holds
  // each pixel's field ground (1 wet ground with mats, 2 travertine, 3 sinter crust, 4 sulphur,
  // 5 acid); no trees or shrubs on it
  let GM = null;
  if (cv.GEO && cv.GEO.some((t) => t)) {
    const R = 2, F = new Float32Array(N * N), TT = new Uint8Array(N * N);
    for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) {
      let s2 = 0, n2 = 0, t = 0;
      for (let b = -R; b <= R; b++) for (let a = -R; a <= R; a++) {
        const ii = i + a, jj = j + b; if (ii < 0 || jj < 0 || ii >= N || jj >= N) continue;
        const w = 1 - Math.hypot(a, b) / (R + 1); if (w <= 0) continue;
        const g = cv.GEO[jj * N + ii]; s2 += w * (g ? 1 : 0); n2 += w; if (g) t = Math.max(t, g);
      }
      F[j * N + i] = s2 / n2; TT[j * N + i] = t;
    }
    GM = new Uint8Array(PX * PX);
    for (let py = 0; py < PX; py++) for (let px = 0; px < PX; px++) {
      const fx = px / scale - 0.5, fy = py / scale - 0.5, i = Math.max(0, Math.min(N - 2, Math.floor(fx))), j = Math.max(0, Math.min(N - 2, Math.floor(fy)));
      const tx = Math.max(0, Math.min(1, fx - i)), ty = Math.max(0, Math.min(1, fy - j));
      const f = (F[j * N + i] * (1 - tx) + F[j * N + i + 1] * tx) * (1 - ty) + (F[(j + 1) * N + i] * (1 - tx) + F[(j + 1) * N + i + 1] * tx) * ty;
      if (f < 0.12) continue;
      const wx = cv.x0 + px * kmPx, wy = cv.y0 + py * kmPx;
      if (f > 0.32 + 0.3 * (fbm(wx / 0.06, wy / 0.06, 3550, 3) - 0.5)) GM[py * PX + px] = TT[Math.round(fy) * N + Math.round(fx)] || TT[j * N + i] || 1;
    }
    for (let k = 0; k < N * N; k++) if (F[k] > 0.3) { T[k] = 0; V[k] = 0; VD[k] = 0; if (cv.SHRUB) cv.SHRUB[k] = 0; }
  }
  const rgb = new Uint8Array(PX * PX * 3);
  // nothing is drawn from a cell's square (user, 6 Dec, TRANSMISSION 262): each pixel's cell is
  // chosen once on a smooth interpolation of the cells around it (K, below); cell0 is the raw
  // square, used only to build it
  const cell0 = (px, py) => Math.min(N - 1, Math.max(0, Math.floor(py / scale))) * N + Math.min(N - 1, Math.max(0, Math.floor(px / scale)));
  let K = null;
  const cellAt = (px, py) => K ? K[Math.min(PX - 1, Math.max(0, Math.round(py))) * PX + Math.min(PX - 1, Math.max(0, Math.round(px)))] : cell0(px, py);
  // heights per pixel: a cubic B-spline through the cells (smooth slopes, so the shading and the
  // contours show no cell facets)
  const at = (i, j) => E[Math.min(N - 1, Math.max(0, j)) * N + Math.min(N - 1, Math.max(0, i))];
  const bsW = (t) => { const a = 1 - t; return [a * a * a / 6, (3 * t * t * t - 6 * t * t + 4) / 6, (-3 * t * t * t + 3 * t * t + 3 * t + 1) / 6, t * t * t / 6]; };
  const H = new Float32Array(PX * PX);
  for (let py = 0; py < PX; py++) {
    const fy = py / scale - 0.5, j = Math.floor(fy), wy = bsW(fy - j);
    for (let px = 0; px < PX; px++) {
      const fx = px / scale - 0.5, i = Math.floor(fx), wx = bsW(fx - i);
      let v = 0;
      for (let b = 0; b < 4; b++) for (let a = 0; a < 4; a++) v += wy[b] * wx[a] * at(i - 1 + a, j - 1 + b);
      H[py * PX + px] = v;
    }
  }
  const hp = (x, y) => H[Math.min(PX - 1, Math.max(0, Math.round(y))) * PX + Math.min(PX - 1, Math.max(0, Math.round(x)))]; // rounded: symbols sit at fractional pixels
  const isWater = (k) => W[k] === 3 || W[k] === 4 || W[k] === 2 || W[k] === 7; // 7: tarns, thaw lakes (2c-4a)
  const isIce0 = (k) => G[k] === G_ICE || G[k] === G_ICEFALL;
  // a debris band on the ice (medial moraine): rubble cells with ice on both sides
  const medial = new Uint8Array(N * N);
  for (let k = 0; k < N * N; k++) {
    if (G[k] !== G_MORAINE) continue;
    const i = k % N, j = (k / N) | 0;
    const ice = (a, b) => a >= 0 && b >= 0 && a < N && b < N && isIce0(b * N + a);
    for (const [dx, dy] of [[1, 0], [0, 1], [1, 1], [1, -1]]) {
      if ((ice(i + dx, j + dy) || ice(i + 2 * dx, j + 2 * dy)) && (ice(i - dx, j - dy) || ice(i - 2 * dx, j - 2 * dy))) { medial[k] = 1; break; }
    }
  }
  // a rubble-covered glacier tongue (D3, rub 254): blue dots of ice show between the stones
  const tongue = (k) => G[k] === G_MORAINE && cv.RUB && cv.RUB[k] === 254;
  // a patch density, 0 to 1, smooth over about 120 m (value noise on the world): the blocks and
  // dots come thick in some places and sparse in others (user, 13 Dec)
  const patch = (wx, wy, s) => {
    const st = 0.12, fx = wx / st, fy = wy / st, i = Math.floor(fx), j = Math.floor(fy), tx = fx - i, ty = fy - j;
    const v = (a, b) => hash(a, b, s), sm = (t) => t * t * (3 - 2 * t);
    const a = v(i, j) + (v(i + 1, j) - v(i, j)) * sm(tx), b = v(i, j + 1) + (v(i + 1, j + 1) - v(i, j + 1)) * sm(tx);
    return a + (b - a) * sm(ty);
  };
  for (let k = 0; k < N * N; k++) if (tongue(k)) medial[k] = 0;
  const isIce = (k) => isIce0(k) || medial[k] === 1;
  const swampT = (k0) => V[landOf[k0]] === V_SWAMP && F[landOf[k0]] === F_TROPICAL && wetPart(k0) !== 3;
  // wetlands (2c-4h, Atlas ~4063): kind x 4 + part (1 marsh, 2 seasonal flat, 3 tree island)
  const WET = cv.WET;
  const wetPart = (k0) => WET ? WET[landOf[k0]] & 3 : 0, wetKind = (k0) => WET ? WET[landOf[k0]] >> 2 : 0;
  const isForest = (k0) => { const v = V[landOf[k0]]; return (v === V_FOREST || v === V_RAIN || v === V_KRUMM || v === V_SWAMP) && wetPart(k0) !== 3; };
  // stream and seasonal bed cells take the cover of the dry land beside them
  const landOf = new Int32Array(N * N);
  for (let k = 0; k < N * N; k++) {
    landOf[k] = k;
    if (W[k] !== 1 && W[k] !== 2 && W[k] !== 5 && W[k] !== 6) continue; // streams, rivers, seasonal beds, oxbows: drawn as lines
    if (W[k] === 5 && G[k] === G_SAND) continue; // a sand river's bed shows its sand (2c-4f)
    const i = k % N, j = (k / N) | 0;
    search: for (let r = 1; r <= 4; r++) for (let dj = -r; dj <= r; dj++) for (let di = -r; di <= r; di++) {
      const a = i + di, b = j + dj;
      if (a < 0 || b < 0 || a >= N || b >= N || W[b * N + a] !== 0) continue;
      landOf[k] = b * N + a; break search;
    }
  }
  // badlands (2c-4b, Atlas ~3984): colour sets [clay, bed 1, bed 2, rill ink] (pink, red, grey,
  // cream, ochre), the set of each cell from the detail pass
  const hx = (s) => [1, 3, 5].map((i) => parseInt(s.slice(i, i + 2), 16));
  const BADP = [null, ["#EFD2BE", "#F4E6D6", "#E7B898", "#B9705A"], ["#E6BFA4", "#D49A7C", "#EFD9C4", "#A35E48"], ["#E4DDD2", "#D3C2AE", "#EAD3C6", "#8F8274"], ["#EEE5D2", "#DCCAA9", "#F5EFE3", "#9A8B74"], ["#EAD7B4", "#DDB98A", "#F1E6CF", "#9C7A52"], null, ["#E6DED0", "#D3C2AE", "#EFE8DA", "#8F8274"]].map((p) => p && p.map(hx));
  const badPal = (k) => BADP[(cv.BAD && cv.BAD[k]) || 4] || BADP[4];
  // the colour set read at a point shifted by a two-scale noise (up to about 50 m): where two
  // sets meet, their patches scatter into each other instead of joining along the cell grid
  // (unblended patches, as a printed map: user, 11 Dec)
  const badPalAt = (k, wx, wy) => {
    const jx = 0.04 * (fbm(wx / 0.12, wy / 0.12, 186, 3) - 0.5) * 2 + 0.012 * (fbm(wx / 0.03, wy / 0.03, 188, 2) - 0.5) * 2;
    const jy = 0.04 * (fbm(wx / 0.12, wy / 0.12, 187, 3) - 0.5) * 2 + 0.012 * (fbm(wx / 0.03, wy / 0.03, 189, 2) - 0.5) * 2;
    const i = Math.floor((wx + jx - cv.x0) / count * N), j = Math.floor((wy + jy - cv.y0) / count * N);
    if (i < 0 || j < 0 || i >= N || j >= N) return badPal(k);
    const k2 = landOf[j * N + i];
    return G[k2] === G_BAD ? badPal(k2) : badPal(k);
  };
  // the tilted-bed coordinate read bilinearly, where all four cells around hold one
  const badU = (px, py) => {
    if (!cv.BU) return null;
    const fx = px / scale - 0.5, fy = py / scale - 0.5, i = Math.max(0, Math.min(N - 2, Math.floor(fx))), j = Math.max(0, Math.min(N - 2, Math.floor(fy))), tx = Math.min(1, Math.max(0, fx - i)), ty = Math.min(1, Math.max(0, fy - j));
    const a = cv.BU[j * N + i], b = cv.BU[j * N + i + 1], c2 = cv.BU[(j + 1) * N + i], d = cv.BU[(j + 1) * N + i + 1];
    if (a < -1e5 || b < -1e5 || c2 < -1e5 || d < -1e5 || Math.abs(a - d) > 3 || Math.abs(b - c2) > 3) return null;
    return (a * (1 - tx) + b * tx) * (1 - ty) + (c2 * (1 - tx) + d * tx) * ty;
  };
  // geothermal ground (mock-up approved 19 Dec): wet ground with orange mats, travertine, sinter
  // crust, sulphur-stained or rust (acid) bare ground; contour lines show through it
  const GEOC = [null, [222, 205, 160], [238, 226, 200], [240, 236, 224], [226, 214, 140], [205, 150, 95]];
  const geoAt = (wx, wy) => {
    if (!GM) return 0;
    const px = Math.round((wx - cv.x0) / kmPx), py = Math.round((wy - cv.y0) / kmPx);
    return px >= 0 && py >= 0 && px < PX && py < PX ? GM[py * PX + px] : 0;
  };
  function base(k0, wx, wy) {
    const gt = geoAt(wx, wy);
    if (gt) return GEOC[gt];
    const k = landOf[k0], g = G[k], v = V[k], d = VD[k] / 255;
    // wetlands (Atlas fills): tree islands #BCD3A2 (bog #C9D7B0), seasonal flats #EDF0EA, marsh
    // #D6E5CC (bog #E6E4CC, by the sea #DCE6D2)
    const wp = wetPart(k0), wk = wetKind(k0);
    if (wp === 3) return wk === 2 ? [201, 215, 176] : [188, 211, 162];
    if (wp === 2 && wk === 7) return C.steppeLight; // a seasonal lake's dry floor, seen between its stripes
    if (wp === 2) return [237, 240, 234];
    if (wp === 1) return wk === 2 ? [230, 228, 204] : wk === 1 ? [220, 230, 210] : [214, 229, 204];
    if (v === V_SWAMP && F[k] === F_TROPICAL) return C.rain; // tropical swamp forest: closed canopy (2c-4g)
    if (v === V_FOREST || v === V_KRUMM || v === V_SWAMP) {
      const dd = v === V_KRUMM ? Math.min(d, 0.3) : d;
      return dd > 0.64 ? C.forestDense : dd < 0.34 ? C.forestOpen : C.forest;
    }
    if (v === V_MANG) return [169, 203, 166]; // mangrove (Atlas #A9CBA6)
    if (g === 0 && v === 0) return [227, 215, 190]; // trampled ground by a waterhole (2c-4f, Atlas #E3D7BE)
    if (g === G_MUD) return [220, 213, 195]; // tidal mud (Atlas C.mud #DCD5C3)
    if (v === V_RAIN) return fbm(wx / 0.4, wy / 0.4, 18) > 0.55 ? C.rainDeep : C.rain;
    // wooded savanna (2c-4f, Atlas woodedSavanna #DFE2B2): the thorn-tree patches
    if (F[k] === F_THORN && T[k] > 38 && (v === V_STEPPE || v === V_GRASS || v === V_SCRUB)) return [223, 226, 178];
    if (v === V_STEPPE) { if (fbm(wx / 0.45, wy / 0.45, 110) > 0.56) return C.steppeDark; if (fbm(wx / 0.35, wy / 0.35, 111) < 0.4) return C.steppeLight; return C.steppe; }
    if (v === V_SCRUB) return C.scrub;
    if (v === V_TUNDRA) return C.tundra;
    if (v === V_HEATH) return C.bog;
    if (v === V_REEDS || g === G_MARSH) return C.marsh;
    if (g === G_BOG) return C.bog;
    if (v === V_GRASS) return C.meadow;
    if (g === G_SALT) return C.salt; // salt pan floor (as drawn on the Atlas render)
    if (g === G_BAD) return badPalAt(k, wx, wy)[0]; // bare badland clay, in its colour set (Atlas pals)
    if (g === G_SAND || g === G_BEACH) return C.sand;
    if (g === G_SNOW) return [246, 249, 251]; // late snow in tundra gullies (review D7)
    if (g === G_LAP) return C.rock; // karst pavement: bare limestone (Atlas rock fill)
    if (g === G_LAVA) return [201, 193, 186]; // fresh lava (Atlas #C9C1BA)
    if (g === G_ASH) return [214, 211, 203]; // lahar floors and ash flats (Atlas #D6D3CB)
    if (g === G_SCREE && cv.RUB && cv.RUB[k]) return [228, 220, 206]; // a scree cone (Atlas fan patch)
    if (g === G_ROCK || g === G_SCREE) return cv.A && cv.A[k] > 64 ? C.rockHi : C.rock; // high-mountain rock is warmer (Atlas hiMtn)
    if (g === G_GRAVEL) return C.gravel;
    if (g === G_FAN) return C.fan;
    if (g === G_ICE || g === G_ICEFALL) return C.ice;
    if (g === G_MORAINE) return medial[k] ? C.ice : C.moraine;
    return C.paper;
  }
  // forest stands and seasons (2c-5): `cv.season` (season.mjs), `cv.STAND` and `cv.TEMP` (cells).
  // The delay of a place, days: its warmth, its facing, and a noise (no forest turns at once)
  const ssn = cv.season && cv.STAND && cv.TEMP ? cv.season : null;
  const delayAt = (k, wx, wy) => {
    const j = (k / N) | 0, a = Math.max(0, j - 1), b = Math.min(N - 1, j + 1), i = k % N;
    const north = Math.max(-1, Math.min(1, (E[b * N + i] - E[a * N + i]) / ((b - a) * 0.02) / 0.3));
    return ssn.delay(cv.TEMP[k] / 4 - 30, north) + ssn.rule.days_place * (fbm(wx / 0.25, wy / 0.25, 171, 3) - 0.5);
  };
  // forest ground takes its stand's mix, read at five frayed points about 35 m apart so stands
  // meet in a short noisy gradient; temperate and cold meadows follow the grass calendar,
  // tundra, heath and scrub their shrubs'
  function seasonal(c, k, px, py, wx, wy) {
    if (!ssn) return c;
    const d = [0, 0, 0];
    if (isForest(k) && V[k] !== V_MANG) {
      let n = 0;
      for (let t = 0; t < 5; t++) {
        const r = t ? scale * 1.7 : 0, an = t * Math.PI / 2 + 0.5;
        const f = (s) => (vnoise(px / (scale * 1.4), py / (scale * 1.4), s) - 0.5) * 2 * scale;
        const k2 = landOf[cell0(px + r * Math.cos(an) + f(172), py + r * Math.sin(an) + f(173))];
        if (!cv.STAND[k2] || !isForest(k2)) continue;
        const u = ssn.under(cv.STAND[k2], delayAt(k2, wx, wy));
        for (let q = 0; q < 3; q++) d[q] += u[q];
        n++;
      }
      if (!n) return c;
      return c.map((v, q) => Math.max(0, Math.min(255, v + d[q] / n)));
    }
    if (V[k] === V_GRASS && cv.TEMP[k] / 4 - 30 < ssn.rule.grass_warmth_max) {
      const g = ssn.grass(delayAt(k, wx, wy));
      return c.map((v, q) => Math.max(0, Math.min(255, v + ssn.rule.share_grass * g[q])));
    }
    // tundra, heath and scrub take their shrubs' mix the same way, over their grass
    if (cv.SHRUB && cv.SHRUB[k]) {
      let n = 0;
      for (let t = 0; t < 5; t++) {
        const r = t ? scale * 1.7 : 0, an = t * Math.PI / 2 + 0.5;
        const f = (s) => (vnoise(px / (scale * 1.4), py / (scale * 1.4), s) - 0.5) * 2 * scale;
        const k2 = landOf[cell0(px + r * Math.cos(an) + f(176), py + r * Math.sin(an) + f(177))];
        if (!cv.SHRUB[k2]) continue;
        const late = delayAt(k2, wx, wy), u = ssn.scrub(cv.SHRUB[k2], late);
        const g = V[k2] !== V_SCRUB && cv.TEMP[k2] / 4 - 30 < ssn.rule.grass_warmth_max ? ssn.grass(late) : [0, 0, 0];
        for (let q = 0; q < 3; q++) { const b = c[q] + g[q] * ssn.rule.share_tussock; d[q] += b + (u[0][q] - b) * u[1]; }
        n++;
      }
      if (n) return c.map((v, q) => Math.max(0, Math.min(255, d[q] / n)));
    }
    return c;
  }
  // dunes (2c-4b, Atlas duneLayers): the slip mask and dune height read smoothly between cells
  const cellBil = (px, py, f) => {
    const fx = px / scale - 0.5, fy = py / scale - 0.5, i = Math.floor(fx), j = Math.floor(fy), tx = fx - i, ty = fy - j;
    const v = (a, b) => f(Math.min(N - 1, Math.max(0, b)) * N + Math.min(N - 1, Math.max(0, a)));
    return (v(i, j) * (1 - tx) + v(i + 1, j) * tx) * (1 - ty) + (v(i, j + 1) * (1 - tx) + v(i + 1, j + 1) * tx) * ty;
  };
  const DU = cv.DU, SL = cv.SL;
  // the slip mask blurred by one cell, as the Atlas does (blurF(slip, 1))
  const SLB = DU ? new Float32Array(N * N) : null;
  if (DU) for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) { let t = 0, c = 0; for (let dj = -1; dj <= 1; dj++) for (let di = -1; di <= 1; di++) { const a = i + di, b = j + dj; if (a < 0 || b < 0 || a >= N || b >= N) continue; t += SL[b * N + a] & 1; c++; } SLB[j * N + i] = t / c; }
  const slipAt = DU ? (px, py) => cellBil(px, py, (k) => SLB[k]) : null;
  const duneAt = DU ? (px, py) => cellBil(px, py, (k) => DU[k]) : null;
  const barchAt = DU ? (px, py) => cellBil(px, py, (k) => (SL[k] >> 1) === 6 ? DU[k] : 0) : null;
  // the smooth cell choice: around each pixel (moved by a small noise, so borders are not too
  // regular), the 4 x 4 cells are weighed by a Catmull-Rom spline (it passes through the cells,
  // so a lone cell keeps a round patch); water wins where its weight reaches one half, otherwise
  // the heaviest kind of ground. Kinds: water, ice, then ground and cover.
  const kind = (k) => isWater(k) ? -1 : isIce(k) ? -2 : G[landOf[k]] * 64 + V[landOf[k]];
  const crW = (t) => [(-t * t * t + 2 * t * t - t) / 2, (3 * t * t * t - 5 * t * t + 2) / 2, (-3 * t * t * t + 4 * t * t + t) / 2, (t * t * t - t * t) / 2];
  const fray = (px, py, s) => (vnoise(px / (scale * 0.8), py / (scale * 0.8), s) - 0.5) * scale * 0.6;
  // the share of ice around each cell (about 40 m)
  let IS = null;
  {
    let any = false;
    for (let k = 0; k < N * N && !any; k++) any = isIce(k);
    if (any) {
      IS = new Float32Array(N * N);
      for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) {
        let s = 0, w = 0;
        for (let dj = -2; dj <= 2; dj++) for (let di = -2; di <= 2; di++) {
          const a = i + di, b = j + dj, g = Math.exp(-(di * di + dj * dj) / 2.5);
          if (a < 0 || b < 0 || a >= N || b >= N) continue;
          w += g; if (isIce(b * N + a)) s += g;
        }
        IS[j * N + i] = s / w;
      }
    }
  }
  const iceShare = (px, py) => cellBil(px, py, (k) => IS[k]);
  K = new Int32Array(PX * PX);
  const WV = new Float32Array(PX * PX); // the water weight, 0 to 1
  {
    const ks = new Int32Array(16), kw = new Float64Array(16), kc = new Int32Array(16), kb = new Float64Array(16);
    for (let py = 0; py < PX; py++) for (let px = 0; px < PX; px++) {
      const sx = px + fray(px, py, 3), sy = py + fray(px, py, 4);
      const fx = sx / scale - 0.5, fy = sy / scale - 0.5, i = Math.floor(fx), j = Math.floor(fy), wx4 = crW(fx - i), wy4 = crW(fy - j);
      let nk = 0, wat = 0, bw = -1e9, bk = -1;
      for (let b = 0; b < 4; b++) for (let a = 0; a < 4; a++) {
        // wide river cells take the ground beside them: the river line draws them at their width
        const c0r = Math.min(N - 1, Math.max(0, j - 1 + b)) * N + Math.min(N - 1, Math.max(0, i - 1 + a)), c0 = W[c0r] === 2 ? landOf[c0r] : c0r, w = wy4[b] * wx4[a], kd = kind(c0);
        if (kd === -1) { wat += w; if (w > bw) { bw = w; bk = c0; } }
        let t = 0; while (t < nk && ks[t] !== kd) t++;
        if (t === nk) { ks[t] = kd; kw[t] = 0; kb[t] = -1e9; nk++; }
        kw[t] += w; if (w > kb[t]) { kb[t] = w; kc[t] = c0; }
      }
      const q = py * PX + px;
      WV[q] = wat;
      if (wat >= 0.5 && bk >= 0) { K[q] = bk; continue; }
      // ice: its border follows the share of ice around, frayed at 12 to 90 m so rock and ice
      // fingers interlock like an Alpine glacier's edge (user, 13 Dec, after a topo map, Proposed)
      let isv = IS ? iceShare(px, py) : 0;
      if (isv > 0.02 && isv < 0.98) {
        const gx = (cv.x0 + px * kmPx) * 1000, gy = (cv.y0 + py * kmPx) * 1000;
        isv += 1.1 * (fbm(gx / 80, gy / 80, 2911, 4) - 0.5) + 0.5 * (vnoise(gx / 14, gy / 14, 2912) - 0.5);
      }
      let best = -1, bv = -1e9;
      for (let t = 0; t < nk; t++) if (ks[t] !== -1 && (!IS || ks[t] !== -2 || isv >= 0.5) && kw[t] + (ks[t] === -2 ? 10 : 0) > bv) { bv = kw[t] + (ks[t] === -2 ? 10 : 0); best = t; }
      K[q] = best >= 0 ? kc[best] : cell0(px, py);
    }
  }
  // badland edges blended (user, 6 Dec): the share of bare clay around each cell (about 80 m),
  // the mean clay colour there and the mean colour of the other ground, so the clay fades into
  // its surroundings instead of stopping at a line
  let BF = null, BC = null, BO = null;
  if (cv.BAD) {
    const R = 4, isB = (k) => !isWater(k) && !isIce(k) && G[landOf[k]] === G_BAD;
    BF = new Float32Array(N * N); BC = new Float32Array(N * N * 3); BO = new Float32Array(N * N * 3);
    let any = false;
    for (let k = 0; k < N * N; k++) if (isB(k)) { any = true; break; }
    if (!any) BF = null;
    else for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) {
      let nb = 0, nt = 0, no = 0; const cs = [0, 0, 0], os = [0, 0, 0];
      for (let dj = -R; dj <= R; dj++) for (let di = -R; di <= R; di++) {
        const a = i + di, b = j + dj; if (a < 0 || b < 0 || a >= N || b >= N) continue;
        const w = 1 - Math.hypot(di, dj) / (R + 1); if (w <= 0) continue;
        const k = b * N + a; if (isWater(k) || isIce(k)) continue;
        nt += w;
        if (isB(k)) { nb += w; const p = badPal(landOf[k])[0]; for (let c = 0; c < 3; c++) cs[c] += w * p[c]; }
        else { no += w; const p = base(k, cv.x0 + (a + 0.5) / N * count, cv.y0 + (b + 0.5) / N * count); for (let c = 0; c < 3; c++) os[c] += w * p[c]; }
      }
      const k = j * N + i;
      BF[k] = nt > 0 ? nb / nt : 0;
      for (let c = 0; c < 3; c++) { BC[k * 3 + c] = nb > 0 ? cs[c] / nb : 0; BO[k * 3 + c] = no > 0 ? os[c] / no : 0; }
    }
  }
  // signed distance to the shore, px (positive in the water), from the water weight's slope
  const SD = new Float32Array(PX * PX);
  for (let py = 0; py < PX; py++) for (let px = 0; px < PX; px++) {
    const q = py * PX + px, a = WV[q], gx = (WV[py * PX + Math.min(PX - 1, px + 1)] - WV[py * PX + Math.max(0, px - 1)]) / 2, gy = (WV[Math.min(PX - 1, py + 1) * PX + px] - WV[Math.max(0, py - 1) * PX + px]) / 2;
    SD[q] = Math.max(-9, Math.min(9, (a - 0.5) / Math.max(1e-4, Math.hypot(gx, gy))));
  }
  for (let py = 0; py < PX; py++) for (let px = 0; px < PX; px++) {
    const k = K[py * PX + px], kk = k, h = hp(px, py), wx = cv.x0 + px * kmPx, wy = cv.y0 + py * kmPx;
    let c;
    if (isWater(k)) {
      // the water, with a thin darker line along its shore (OSM), smoothed over a pixel
      const d = SD[py * PX + px];
      c = W[k] === 2 ? C.waterLine : mix(C.water, C.waterLine, Math.max(0, Math.min(1, 1.6 - d)) * 0.95);
    } else {
      c = base(k, wx, wy);
      c = seasonal(c, k, px, py, wx, wy);
      // rock borders blended (user, 5 Dec): a second sample, frayed wider by a two-scale noise,
      // half mixed in where rock meets another ground, so the frontier reads as a noisy blend
      // (late snow keeps a crisp edge, like the ice, review D7)
      if (!isForest(k) && G[landOf[k]] !== G_SNOW) {
        const f2 = (s3) => ((vnoise(px / (scale * 1.6), py / (scale * 1.6), s3) - 0.5) * 2.2 + (vnoise(px / (scale * 0.45), py / (scale * 0.45), s3 + 1) - 0.5) * 0.8) * scale;
        const k2 = cellAt(px + f2(31), py + f2(33)), g1 = G[landOf[k]], g2 = G[landOf[k2]];
        const rk = (g) => g === G_ROCK || g === G_SCREE;
        if (k2 !== k && !isWater(k2) && !isForest(k2) && !isIce(k2) && rk(g1) !== rk(g2)) c = mix(c, base(k2, wx, wy), 0.5);
        // open covers blended (user, 6 Dec): four more samples about 40 m around, each frayed by
        // its own noise, averaged in, so grass, steppe, scrub, tundra and bare ground meet in a
        // short noisy gradient instead of at a line
        else if (G[landOf[k]] !== G_BAD) {
          const acc = [c[0], c[1], c[2]]; let nw = 1;
          for (let t4 = 0; t4 < 4; t4++) {
            const an = t4 * Math.PI / 2 + 0.6, r4 = scale * (1.2 + 0.8 * vnoise(px / (scale * 0.9), py / (scale * 0.9), 40 + t4));
            const k3 = cellAt(px + Math.cos(an) * r4 + f2(41 + t4) * 0.5, py + Math.sin(an) * r4 + f2(45 + t4) * 0.5);
            if (k3 === k || isWater(k3) || isForest(k3) || isIce(k3) || G[landOf[k3]] === G_BAD || G[landOf[k3]] === G_ROCK || G[landOf[k3]] === G_SNOW) continue;
            const b3 = base(k3, wx, wy); acc[0] += b3[0]; acc[1] += b3[1]; acc[2] += b3[2]; nw++;
          }
          if (nw > 1) c = mix(c, acc.map((v) => v / nw), 0.6);
        }
      }
      // badland beds: coloured bands following the levels across the bare slopes, or along the
      // dipping beds where they are tilted (Atlas badBeds)
      if (G[landOf[k]] === G_BAD) {
        const pal = badPalAt(landOf[k], wx, wy), hm = h * 1000;
        const slp = Math.hypot(hp(px + 1, py) - hp(px - 1, py), hp(px, py + 1) - hp(px, py - 1)) / (2 * kmPx);
        let cls = 0;
        const u = badU(px, py);
        if (u !== null) {
          const m = Math.floor(u), f = u - m, cr = hash(m + 300, 0, 152), cl = cr < 0.3 ? 1 : cr < 0.55 ? 2 : 0;
          if (cl) {
            const w0 = (0.12 + 0.3 * hash(m + 300, 0, 153)) * (0.4 + 0.9 * fbm(wx / 0.4, wy / 0.4, 154 + m, 2));
            if (Math.min(f - 0.03, w0 - f) > 0 && fbm(wx / 0.45, wy / 0.45, 156 + m, 2) > 0.35) cls = cl;
          }
        } else {
          // the beds thin out as the slope eases (from about 0.25 down to 0.1, the limit frayed
          // by a noise), so they taper off instead of stopping along one slope value
          const sk = Math.min(1, Math.max(0, (slp - 0.1 - 0.08 * (fbm(wx / 0.3, wy / 0.3, 190, 2) - 0.5) * 2) / 0.15));
          if (sk > 0) for (const bi of [1, 2]) {
            let v = (hm + 9 * (fbm(wx / 0.225, wy / 0.225, 151, 2) - 0.5)) / 13; v -= Math.floor(v);
            const lo = bi === 1 ? 0.1 : 0.55, hi = lo + (0.1 + 0.22 * fbm(wx / 0.35, wy / 0.35, 153 + bi, 2)) * sk;
            if (Math.min(v - lo, hi - v) > 0 && fbm(wx / 0.275, wy / 0.275, 155 + bi, 2) > 0.42 + 0.12 * (1 - sk)) cls = bi;
          }
        }
        if (cls) c = mix(c, pal[cls], 0.85);
      }
      // the clay share read smoothly, frayed by a two-scale noise so the edge interfingers: the
      // clay pales into the ground beside it, and the ground beside takes a tint of the clay
      if (BF) {
        const fb0 = cellBil(px, py, (q) => BF[q]);
        if (fb0 > 0.01 && fb0 < 0.99) {
          const fb = Math.min(1, Math.max(0, fb0 + 0.22 * (fbm(wx / 0.18, wy / 0.18, 157, 2) - 0.5) + 0.12 * (vnoise(px / (scale * 0.7), py / (scale * 0.7), 158) - 0.5)));
          const ss = (a, b, t) => { const u = Math.min(1, Math.max(0, (t - a) / (b - a))); return u * u * (3 - 2 * u); };
          if (G[landOf[k]] === G_BAD) {
            const o = [0, 1, 2].map((ci3) => cellBil(px, py, (q) => BO[q * 3 + ci3] || c[ci3]));
            c = mix(c, o, 0.7 * (1 - ss(0.3, 0.8, fb)));
          } else if (!isForest(k)) {
            const cl = [0, 1, 2].map((ci3) => cellBil(px, py, (q) => BC[q * 3 + ci3] || c[ci3]));
            c = mix(c, cl, 0.6 * ss(0.04, 0.55, fb));
          }
        }
      }
      // dunes: barchan bodies outlined; slip faces in darker sand
      let crest = false;
      if (DU && DU[kk] > 0) {
        // dark dunes on pale ground (G2 review, 15 Dec, Atlas): the sand darkens with the dune's
        // height, so low dunes the 20 m contours miss still show
        { const u = Math.min(1, Math.max(0, (duneAt(px, py) - 0.5) / 13.5)); c = mix(c, C.duneBody, 0.6 * u * u * (3 - 2 * u)); }
        const bh = barchAt(px, py);
        if (bh > 1.5) c = [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([dx, dy]) => barchAt(px + dx, py + dy) <= 1.5) ? C.barchanLine : C.barchan;
        const sv = slipAt(px, py);
        if (sv > 0.45) c = mix(c, C.slip, 0.5);
        const sIn = sv > 0.45; crest = duneAt(px, py) > 1.5 && (sIn !== (slipAt(px + 1, py) > 0.45) || sIn !== (slipAt(px, py + 1) > 0.45));
      }
      // forest edge line
      if (isForest(k) && [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([dx, dy]) => { const k2 = cellAt(px + dx, py + dy); return !isForest(k2) && !isWater(k2); })) c = C.forestEdge;
      // seasonal flats (Atlas): blue hatching every 16 m, a dashed shore #8FB2CC
      // seasonal lakes (OSM intermittent water; user, 15 Dec): lake-blue stripes, no shore line
      if (WET && wetPart(k) === 2 && wetKind(k) === 7) {
        const per = 5 * sc, fr = (((wy / kmPx) % per) + per) % per;
        if (fr < 0.6 * per) c = C.water.slice();
      } else if (WET && wetPart(k) === 2) {
        if ([[1, 0], [-1, 0], [0, 1], [0, -1]].some(([dx, dy]) => { const k2 = cellAt(px + dx, py + dy); return wetPart(k2) !== 2 && !isWater(k2); })) { if ((px + py) % 5 < 3) c = [143, 178, 204]; }
        else { const fr = ((wy / 0.016) % 1 + 1) % 1; if (Math.min(fr, 1 - fr) * 0.016 < 0.4 * kmPx) c = mix(c, [169, 196, 216], 0.9); }
      }
      // no line round the glacier (user, 13 Dec, after a topo map of an Alpine glacier): the ice's
      // white and its blue contours meet the rock and its contours directly
      const ice = isIce(k);
      // gentle shading (light from the north-west)
      const gx = (hp(px + 1, py) - hp(px - 1, py)) / (2 * kmPx), gy = (hp(px, py + 1) - hp(px, py - 1)) / (2 * kmPx), L = [-0.5, -0.5, 0.7071];
      const dot = (-gx * L[0] - gy * L[1] + L[2]) / Math.sqrt(gx * gx + gy * gy + 1);
      // the ice keeps light but shows its relief: a convex tongue stands above its edges
      c = c.map((v) => v * (ice ? Math.max(0.8, Math.min(1.08, 1 + 0.35 * (dot / L[2] - 1))) : Math.max(0.72, Math.min(1.12, 1 + 0.45 * (dot / L[2] - 1)))));
      // contours: 20 m thin, 100 m index; blue on ice, grey on bare rock (Atlas rockC, rockCi);
      // none on near-vertical walls, where they would merge into a blot (Atlas: above s98.5)
      const band = (v, s) => Math.floor(v / s), r = hp(px + 1, py), b = hp(px, py + 1);
      const rk = G[landOf[k]] === G_ROCK, wallV = Math.hypot(gx, gy) > CLIFF_V;
      // low rainforest country (2c-4g, Atlas jgK): 5 m contours, index 20 m, in a warmer brown
      const fine = cv.FINE && cv.FINE[k] === 1, ci2 = fine ? 0.005 : ci, ii2 = fine ? 0.02 : ii;
      if (wallV && !ice) { /* no contour */ }
      else if (band(h, ii2) !== band(r, ii2) || band(h, ii2) !== band(b, ii2)) c = mix(c, ice ? C.iceLine : rk ? C.rockCi : fine ? C.contourJg : C.contourIdx, ice ? 0.75 : 0.9);
      else if (band(h, ci2) !== band(r, ci2) || band(h, ci2) !== band(b, ci2)) c = mix(c, ice ? C.iceLine : rk ? C.rockC : fine ? C.contourJg : C.contour, ice ? 0.45 : fine ? 0.75 : 0.6);
      if (crest) c = mix(c, C.duneCrest, 0.85);
      // the land side of a shore takes part of the shore line (anti-aliasing)
      const d = SD[py * PX + px];
      if (d > -1 && WV[py * PX + px] > 0.05) c = mix(c, C.waterLine, Math.max(0, Math.min(1, 1 + d)) * 0.9);
    }
    const q = (py * PX + px) * 3;
    rgb[q] = Math.min(255, c[0]); rgb[q + 1] = Math.min(255, c[1]); rgb[q + 2] = Math.min(255, c[2]);
  }
  // drawing helpers (picture pixels)
  const put = (x, y, col, a = 1) => { const X = Math.round(x), Y = Math.round(y); if (X < 0 || Y < 0 || X >= PX || Y >= PX) return; const q = (Y * PX + X) * 3; for (let t = 0; t < 3; t++) rgb[q + t] = rgb[q + t] + (col[t] - rgb[q + t]) * a; };
  const line = (ax, ay, bx, by, col, a = 1) => { const n = Math.max(1, Math.ceil(Math.hypot(bx - ax, by - ay) * 1.5)); for (let s = 0; s <= n; s++) put(ax + (bx - ax) * s / n, ay + (by - ay) * s / n, col, a); };
  const disc = (x, y, r, col, a0 = 1) => { for (let dy = -Math.ceil(r); dy <= Math.ceil(r); dy++) for (let dx = -Math.ceil(r); dx <= Math.ceil(r); dx++) { const d = Math.hypot(dx + (x - Math.round(x)), dy + (y - Math.round(y))); if (d <= r + 0.3) put(Math.round(x) + dx, Math.round(y) + dy, col, (d <= r - 0.3 ? 1 : 0.6) * a0); } };
  const ring = (x, y, r, col, a0 = 0.9) => { for (let a = 0; a < 16; a++) put(x + r * Math.cos(a / 16 * 6.283), y + r * Math.sin(a / 16 * 6.283), col, a0); };
  const tri = (x, y, s, col, a = 1) => { for (let t = 0; t <= 1; t += 0.2) line(x - 1.7 * s * t, y - 2.2 * s + 3.5 * s * t, x + 1.7 * s * t, y - 2.2 * s + 3.5 * s * t, col, a); };
  // symbols on a grid fixed to the world: step in m, seed; fn(k, r, wx, wy) decides and draws
  function grid(stepM, seed, fn) {
    const st = stepM * stepK / 1000, i0 = Math.floor(cv.x0 / st) - 1, j0 = Math.floor(cv.y0 / st) - 1, i1 = Math.ceil((cv.x0 + count) / st) + 1, j1 = Math.ceil((cv.y0 + count) / st) + 1;
    for (let j = j0; j < j1; j++) for (let i = i0; i < i1; i++) {
      const wx = (i + 0.5 + (hash(i, j, seed) - 0.5) * 0.9) * st, wy = (j + 0.5 + (hash(i, j, seed + 1) - 0.5) * 0.9) * st;
      const px = (wx - cv.x0) / kmPx, py = (wy - cv.y0) / kmPx;
      if (px < 0 || py < 0 || px >= PX || py >= PX) continue;
      const k = cellAt(px, py);
      if (isWater(k) || W[k] === 1) continue;
      fn(k, hash(i, j, seed + 2), px, py, wx, wy);
    }
  }
  const treeSym = (px, py, form, scattered, k) => {
    // each tree is of one species of its stand, coloured by that species' calendar, with its
    // own few days of difference
    let col = null;
    if (ssn && k !== undefined && form !== F_THORN && cv.STAND[k]) {
      const wi = Math.round((cv.x0 + px * kmPx) * 1e4), wj = Math.round((cv.y0 + py * kmPx) * 1e4);
      const t = ssn.pick(cv.STAND[k], hash(wi, wj, 174));
      if (t) { form = t.form; col = ssn.symbol(t, delayAt(k, cv.x0 + px * kmPx, cv.y0 + py * kmPx) + ssn.rule.days_plant * (hash(wi, wj, 175) - 0.5)); }
    }
    if (form === F_CONIFER) tri(px, py, sc * (scattered ? 0.8 : 1), col || C.tree, 0.88);
    else if (form === F_TROPICAL) disc(px, py, sc * 1.0, col || C.tropic, 0.88);
    else if (form === F_THORN) {
      // a flat-topped thorn tree (Atlas acacia: fill #8A9A55, edge #5E6B37): a wide, low crown
      const w = 2.3 * sc, h = 1.05 * sc;
      for (let dy = -Math.ceil(h) - 1; dy <= Math.ceil(h) + 1; dy++) for (let dx = -Math.ceil(w) - 1; dx <= Math.ceil(w) + 1; dx++) {
        const q = Math.hypot(dx / w, dy / h);
        if (q <= 1.15) put(px + dx, py + dy, q > 0.8 ? [94, 107, 55] : [138, 154, 85], 0.9);
      }
    }
    else if (scattered) disc(px, py, sc * 1.1, col || C.savTree, 0.9);
    else { if (col) disc(px, py, sc * 0.8, col, 0.45); ring(px, py, sc * 1.25, col || C.tree, 0.8); }
  };
  // forest trees: density sets how many of the 25 m squares hold a symbol
  grid(25, 21, (k, r, px, py) => { if (!isForest(k)) return; const d = swampT(k) ? Math.max(0.75, VD[k] / 255) : VD[k] / 255; if (r > 0.045 + 0.5 * Math.pow(d, 1.6) + 0.125) return; treeSym(px, py, V[k] === V_KRUMM ? F_CONIFER : F[k], false, k); });
  // mangrove (2c-4e part 2, Atlas mangrove sheet): a crown over two arched stilt roots, on
  // three of four 40 m squares; mudflats dotted
  {
    const MG = [63, 110, 74], u = sc * 0.5;
    const q = (ax, ay, cx, cy, bx, by) => { let px0 = ax, py0 = ay; for (let t = 1; t <= 6; t++) { const s = t / 6, a = (1 - s) * (1 - s), b = 2 * s * (1 - s), c = s * s; const x = a * ax + b * cx + c * bx, y = a * ay + b * cy + c * by; line(px0, py0, x, y, MG, 0.85); px0 = x; py0 = y; } };
    grid(40, 795, (k, r, px, py) => {
      if (V[landOf[k]] !== V_MANG || r > 0.75) return;
      const x = px - 2.2 * u, y = py + 1.6 * u;
      q(x, y, x + u, y - 2.6 * u, x + 2.2 * u, y - 1.6 * u);
      q(x + 2.2 * u, y - 1.6 * u, x + 3.4 * u, y - 2.6 * u, x + 4.4 * u, y);
    });
    grid(20, 796, (k, r, px, py) => { if (G[landOf[k]] === G_MUD && V[landOf[k]] !== V_MANG && r < 0.3) disc(px, py, 0.45 * sc, [168, 156, 130], 0.8); });
    // the fringing reef: a dashed line of coral (Atlas #C98F7A)
    if (cv.CO) for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) {
      if (cv.CO[j * N + i] !== 3 || hash(i + Math.round(cv.x0 * 50), j + Math.round(cv.y0 * 50), 797) > 0.45) continue;
      disc((i + 0.5) * scale, (j + 0.5) * scale, 0.75 * sc, [201, 143, 122], 0.9);
    }
  }
  // scattered trees (lone trees, savanna, gallery)
  grid(25, 31, (k, r, px, py) => { if (isForest(k) || r > 0.875 * T[k] / 255) return; treeSym(px, py, F[k], true, k); });
  // termite mounds on the open savanna (Atlas: brown dots on a 65 m grid, about 1 in 8)
  grid(65, 708, (k, r, px, py) => { if (F[k] !== F_THORN || T[k] > 38 || isWater(k) || r > 0.12) return; disc(px, py, 0.8 * sc, [176, 138, 90], 0.95); });
  // a shrub of the place's stand, in its colour of the day
  const bushAt = (k, px, py) => {
    if (!ssn || !cv.SHRUB || !cv.SHRUB[k]) return null;
    const wx = cv.x0 + px * kmPx, wy = cv.y0 + py * kmPx, wi = Math.round(wx * 1e4), wj = Math.round(wy * 1e4);
    const t = ssn.pick(cv.SHRUB[k], hash(wi, wj, 178), true);
    return t && ssn.bush(t, delayAt(k, wx, wy) + ssn.rule.days_plant * (hash(wi, wj, 179) - 0.5), hash(wi, wj, 180));
  };
  // shrubs on scrub
  grid(20, 41, (k, r, px, py) => { if (V[k] !== V_SCRUB) return; const d = VD[k] / 255; if (r < 0.035 + 0.35 * Math.pow(d, 1.5)) disc(px, py, sc * 0.85, bushAt(k, px, py) || C.shrub, 0.9); });
  // tussocks: small "v" marks on steppe, tundra and heath, denser where the cover is denser
  grid(30, 51, (k, r, px, py) => { const v = V[k]; if (v !== V_STEPPE && v !== V_TUNDRA && v !== V_HEATH) return; if (r > 0.125 + 0.475 * VD[k] / 255) return; const s = 1.3 * sc, bush = r * 97 % 1 < 0.5 ? bushAt(k, px, py) : null, col = bush || C.tussock; line(px - s, py - s * 0.8, px, py + s * 0.1, col); line(px, py + s * 0.1, px + s, py - s * 0.8, col); });
  // marsh marks: a base line with three stalks
  // tropical swamp forest on the creek floors between rainforest domes (2c-4g, Atlas JSW): short
  // blue dashes (20 m) in aligned rows 18 m apart, one every 30 m, every other row shifted by
  // half a step, a few metres of jitter, 85% kept; light, over the canopy (user, 7 Dec)
  {
    const yS = 0.018, xS = 0.03, rj0 = Math.floor(cv.y0 / yS) - 1, rj1 = Math.ceil((cv.y0 + count) / yS) + 1;
    for (let row = rj0; row < rj1; row++) {
      const wy = row * yS, off = (((row % 2) + 2) % 2) * xS / 2;
      for (let i = Math.floor(cv.x0 / xS) - 1; i < Math.ceil((cv.x0 + count) / xS) + 1; i++) {
        if (hash(row, i, 199) >= 0.85) continue;
        const wx = i * xS + off + (hash(row, i, 198) - 0.5) * 0.0075, px = (wx - cv.x0) / kmPx, py = (wy - cv.y0) / kmPx;
        if (px < 0 || py < 0 || px >= PX || py >= PX) continue;
        const k = cellAt(px, py);
        if (isWater(k) || !swampT(k)) continue;
        line(px - 0.01 / kmPx, py, px + 0.01 / kmPx, py, [79, 134, 192], 0.6);
      }
    }
  }
  // wetlands (Atlas ~4068): tree dots #4F7A40 on the islands (23 m grid, 70% kept); short blue
  // dashes #5E93C4 over the marsh (16 m long, rows 22 m apart, one every 35 m, every other row
  // shifted half a step, 5 m of jitter, 80% kept)
  if (WET) {
    grid(23, 167, (k, r, px, py) => { if (wetPart(k) !== 3 || r > 0.7) return; disc(px, py, 1.2 * sc, [79, 122, 64], 0.9); });
    const yS = 0.022, xS = 0.035, rj0 = Math.floor(cv.y0 / yS) - 1, rj1 = Math.ceil((cv.y0 + count) / yS) + 1;
    for (let row = rj0; row < rj1; row++) {
      const wy = row * yS, off = (((row % 2) + 2) % 2) * xS / 2;
      for (let i = Math.floor(cv.x0 / xS) - 1; i < Math.ceil((cv.x0 + count) / xS) + 1; i++) {
        if (hash(row, i, 169) >= 0.8) continue;
        const wx = i * xS + off + (hash(row, i, 168) - 0.5) * 0.01, px = (wx - cv.x0) / kmPx, py = (wy - cv.y0) / kmPx;
        if (px < 0 || py < 0 || px >= PX || py >= PX) continue;
        const k = cellAt(px, py);
        if (isWater(k) || wetPart(k) !== 1) continue;
        line(px - 0.008 / kmPx, py, px + 0.008 / kmPx, py, [94, 147, 196], 1);
      }
    }
  }
  grid(45, 61, (k, r, px, py) => { const g = G[k], v = V[k]; if (!(g === G_MARSH || g === G_BOG || v === V_REEDS) || swampT(k) || wetPart(k) !== 0) return; if (r > 0.45) return; const s = sc; line(px - 3 * s, py, px + 3 * s, py, C.marshSym); line(px - 1.5 * s, py - 2.4 * s, px - 1.5 * s, py, C.marshSym); line(px + 1.5 * s, py - 2.4 * s, px + 1.5 * s, py, C.marshSym); line(px, py - 3.2 * s, px, py, C.marshSym); });
  // karst pavement (Atlas lapiaz): short joints along the strike, 55% kept; spaced about 9 px
  // apart and a little longer (G1 review, 15 Dec: every 5 px they made a dense hatch close up)
  grid(45, 91, (k, r, px, py) => {
    if (G[k] !== G_LAP || r > 0.55) return;
    const a = (cv.STR ? cv.STR[k] : Math.PI / 2) + (r / 0.55 - 0.5) * 0.25, h = 2.4 * sc;
    line(px - Math.cos(a) * h, py - Math.sin(a) * h, px + Math.cos(a) * h, py + Math.sin(a) * h, [142, 133, 119], 0.75);
  });
  // rough lava: dense dark dots (Atlas lavaRough, 3 px grid, half kept); volcanic sand: sparse
  // grey dots (Atlas laharGravel)
  grid(15, 93, (k, r, px, py) => { if (G[k] === G_LAVA && r < 0.5) disc(px, py, 0.5 * sc, [90, 82, 76], 0.9); });
  grid(25, 95, (k, r, px, py) => { if (G[k] === G_ASH && r < 0.3) disc(px, py, 0.6 * sc, [142, 138, 128], 0.85); });
  // scree dots
  grid(17.5, 71, (k, r, px, py) => { if (G[k] === G_SCREE && r < 0.45) put(px, py, C.scree); });
  grid(11, 72, (k, r, px, py) => { if (G[k] === G_SCREE && cv.RUB && cv.RUB[k] && r < 0.55) disc(px, py, (0.4 + 0.5 * r) * sc, [140, 130, 116], 0.75); });
  // gravel beds: fine grey dots; fans: tan gravel stipple, coarse and fine (2c-3; C5 review, 12 Dec:
  // the sparse dots did not read)
  grid(12, 81, (k, r, px, py) => { if (G[k] === G_GRAVEL && r < 0.5) put(px, py, C.gravelDot, 0.8); });
  grid(12, 83, (k, r, px, py) => { if (G[k] === G_FAN && r < 0.5) disc(px, py, (0.35 + 0.35 * r) * sc, C.fanDot, 0.85); });
  // cold features (2c-4a): moraine rubble stipple, crevasses on icefalls, ice-wedge polygon net
  grid(9, 85, (k, r, px, py, wx, wy) => { if (G[k] === G_MORAINE && r < (cv.RUB && !medial[k] ? 0.1 + 0.6 * cv.RUB[k] / 255 : 0.55)) put(px, py, C.moraineDot, 0.85); });
  // ice blocks (user, 13 Dec: Atlas style): small broken polygons of ice, outlined in blue, on
  // icefalls (seracs) and in the windows of ice through a rubble-covered tongue
  // a serac block: an angular broken slab, longer across the flow (ux, uy: down the flow),
  // three to five corners of uneven reach (user, 13 Dec: not round)
  const block = (px, py, r, h, ux = 1, uy = 0) => {
    const n = 3 + Math.floor(h * 3) % 3, el = 1.3 + 1.2 * hash(Math.round(h * 1e4), 3, 625), tw = (hash(Math.round(h * 1e4), 4, 626) - 0.5) * 0.9;
    const ca = Math.cos(tw), sa = Math.sin(tw), ax = -uy * ca - ux * sa, ay = ux * ca - uy * sa; // across the flow, turned a little
    let qx = 0, qy = 0, fx = 0, fy = 0;
    for (let t = 0; t <= n; t++) {
      const a = (t % n) / n * 6.283 + h * 2.1 + (hash(t % n, Math.round(h * 1e4), 627) - 0.5) * 1.1;
      const rr = r * (0.55 + 0.7 * hash(t % n, Math.round(h * 1e4), 616));
      const c = Math.cos(a) * rr * el, d = Math.sin(a) * rr;
      const x = px + ax * c + ux * d, y = py + ay * c + uy * d;
      if (t === 0) { fx = x; fy = y; }
      if (t > 0) line(qx, qy, t === n ? fx : x, t === n ? fy : y, [94, 143, 180], 0.85);
      qx = x; qy = y;
    }
  };
  // seracs: on icefalls, thick; on the glacier itself, in patches where the ice steepens (user,
  // 13 Dec: seracs on the glaciers themselves); density and size vary from place to place
  grid(14, 87, (k, r, px, py, wx, wy) => {
    const fall = G[k] === G_ICEFALL;
    if (!fall && G[k] !== G_ICE) return;
    const d = patch(wx, wy, 621);
    let want = fall ? 0.25 + 0.6 * d : 0;
    if (!fall) {
      const gx = (hp(px + 2, py) - hp(px - 2, py)) / (4 * kmPx), gy = (hp(px, py + 2) - hp(px, py - 2)) / (4 * kmPx), s = Math.hypot(gx, gy);
      want = Math.max(0, Math.min(1, (s - 0.18) / 0.3)) * Math.max(0, (d - 0.45) / 0.55) * 0.5;
    }
    // the flow, down the ice surface; the ice breaks in bands across it (rows of seracs
    // between crevasses, 25 to 45 m apart, wavering), with gaps
    const gx = (hp(px + 3, py) - hp(px - 3, py)), gy = (hp(px, py + 3) - hp(px, py - 3)), gl = Math.hypot(gx, gy) || 1, ux = -gx / gl, uy = -gy / gl;
    const along = (wx * ux + wy * uy) * 1000, band = 0.5 + 0.5 * Math.sin(along / (25 + 20 * patch(wx, wy, 628)) * 6.283 + 9 * patch(wx, wy, 629));
    want *= 0.15 + 1.1 * band * band;
    if (r > want) return;
    const z = hash(Math.round(wx * 300), Math.round(wy * 300), 617);
    block(px, py, (0.5 + 2.2 * z * z * z + 0.7 * patch(wx, wy, 622)) * sc, r * 1.9 + z, ux, uy);
  });
  // the rubble: short broken lines among the dots, and blue dots of ice showing between the
  // stones, thick in some places and few in others
  grid(15, 93, (k, r, px, py, wx, wy) => { if (!tongue(k) || r > 0.3) return; const a = r * 21, l = (1.2 + 1.2 * hash(Math.round(wx * 300), Math.round(wy * 300), 619)) * sc; line(px - l * Math.cos(a), py - l * Math.sin(a), px + l * Math.cos(a), py + l * Math.sin(a), C.moraineDot, 0.7); });
  grid(8, 97, (k, r, px, py, wx, wy) => { if (!tongue(k) || r > 0.05 + 0.4 * patch(wx, wy, 623) ** 2) return; disc(px, py, (0.4 + 0.4 * hash(Math.round(wx * 300), Math.round(wy * 300), 624)) * sc, C.crev, 0.9); });
  // crevasses (Atlas glacier sheet): short curved blue strokes across the flow where the ice
  // steepens, one chance per ~40 m square, none on flat firn
  grid(40, 89, (k, r, px, py, wx, wy) => {
    if (G[k] !== G_ICE) return;
    const gx = (hp(px + 2, py) - hp(px - 2, py)) / (4 * kmPx), gy = (hp(px, py + 2) - hp(px, py - 2)) / (4 * kmPx), s = Math.hypot(gx, gy);
    if (s < 0.25 || r > (s - 0.25) / 0.5 * 0.7) return;
    const i = Math.round(wx * 25), j = Math.round(wy * 25), l = (3 + 4 * hash(i, j, 90)) * sc, ux = gx / s, uy = gy / s;
    // a bow across the flow, its middle pushed up the slope (as the Atlas draws it)
    let qx = px - uy * l, qy = py + ux * l;
    for (let t = 1; t <= 6; t++) { const f = t / 6 * 2 - 1, bx = px + uy * l * f + ux * 1.5 * sc * (1 - f * f), by = py - ux * l * f + uy * 1.5 * sc * (1 - f * f); line(qx, qy, bx, by, C.crev, 0.7); qx = bx; qy = by; }
  });
  {
    // polygons: cracks where the two nearest seeds of a jittered 40 m grid are nearly as close
    const st = 0.04, hj = (i, j, s) => { const v = Math.sin(i * 127.1 + j * 311.7 + s * 74.7) * 43758.5453; return v - Math.floor(v); };
    for (let py = 0; py < PX; py++) for (let px = 0; px < PX; px++) {
      const k = cellAt(px, py); if (G[k] !== G_POLY) continue;
      const wx = cv.x0 + px * kmPx, wy = cv.y0 + py * kmPx, i0 = Math.floor(wx / st), j0 = Math.floor(wy / st);
      let d1 = 1e9, d2 = 1e9;
      for (let dj = -1; dj <= 1; dj++) for (let di = -1; di <= 1; di++) { const i = i0 + di, j = j0 + dj, sx = (i + 0.15 + 0.7 * hj(i, j, 1)) * st, sy = (j + 0.15 + 0.7 * hj(i, j, 2)) * st, d = Math.hypot(wx - sx, wy - sy); if (d < d1) { d2 = d1; d1 = d; } else if (d < d2) d2 = d; }
      if (d2 - d1 < 1.2 * kmPx) put(px, py, C.polyLine, 0.35);
    }
  }
  // landforms (2c-2, prototype landformLayers): a crest line with teeth (a dike's, a rock
  // ridge's and a ring's on both sides, a hogback's down its scarp, pointing out of the rock), tor stacks outlined, boulders as
  // small dark blocks
  if (cv.lf) {
    const LC = [106, 98, 90], toPx = (p) => [p[0] / kmPx, p[1] / kmPx];
    for (const [kind, side, pts] of cv.lf.crests) {
      let acc = 0;
      // cliff marks only on rock (user, 5 Dec): a crest crossing sand or soil, or buried under a
      // dune, is not drawn there, and neither are its teeth
      const onRock = (x, y) => [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]].some(([dx, dy]) => { const g = G[landOf[cellAt(x + dx * scale, y + dy * scale)]]; return g === G_ROCK || g === G_SCREE; });
      for (let i = 1; i < pts.length; i++) {
        const [ax, ay] = toPx(pts[i - 1]), [bx, by] = toPx(pts[i]);
        if (!onRock((ax + bx) / 2, (ay + by) / 2)) { acc = 0; continue; }
        line(ax, ay, bx, by, LC, 0.85);
        acc += Math.hypot(bx - ax, by - ay);
        if (i < 2 || i > pts.length - 3 || acc < (5 + 3 * hash(i, kind, 572)) * sc) continue;
        acc = 0;
        const [px, py] = toPx(pts[i - 2]), [qx, qy] = toPx(pts[i + 2]), l = Math.hypot(qx - px, qy - py) || 1, nx = -(qy - py) / l, ny = (qx - px) / l, tl = (1.8 + 1.2 * hash(i, kind, 571)) * sc;
        for (const sg of kind === 1 ? [-side] : [1, -1]) line(bx + nx * sg * 0.6 * sc, by + ny * sg * 0.6 * sc, bx + nx * sg * (0.6 * sc + tl), by + ny * sg * (0.6 * sc + tl), LC, 0.85);
      }
    }
    for (const [x, y, r] of cv.lf.stacks) {
      const [cx, cy] = toPx([x, y]), rr = Math.max(1.8 * sc, r * 0.7 / kmPx);
      disc(cx, cy, rr, [216, 210, 200]);
      ring(cx, cy, rr, [63, 58, 53]);
    }
    for (const [x, y, s] of cv.lf.boulders) {
      const [cx, cy] = toPx([x, y]), r = Math.max(0.9, (0.6 + s / 4) * sc);
      tri(cx, cy + r * 0.6, r / 2.2, [74, 67, 60]);
    }
    // boulder ground (glacial till, geology model): erratic blocks strewn about
    grid(28, 590, (k, r, px, py) => {
      if (isWater(k) || isForest(k) || G[landOf[k]] !== 3 || r > 0.3) return;
      tri(px, py, (0.35 + 0.35 * r) * sc, [74, 67, 60]);
    });
  }
  // earth pinnacles (fairy chimneys, F4; user's map, 12 Dec): small upright spires, light on the
  // left and dark on the right, scattered over their bare pocket
  if (cv.BAD) grid(26, 3370, (k, r, px, py) => {
    if (isWater(k) || isIce(k) || cv.BAD[landOf[k]] !== 7 || r > 0.5) return;
    const h = (3.4 + 5 * r) * sc, w = (1.1 + 0.9 * r) * sc, INK = [112, 98, 84];
    for (let t = 0; t <= 1; t += 0.25) line(px + w * t * 0.8, py, px, py - h * (1 - t), [150, 138, 122], 0.5);
    line(px - w, py, px, py - h, INK, 0.7);
    line(px + w, py, px, py - h, INK, 0.95);
  });
  // rock drawn the survey way (final Atlas detail sheet, biomes.html 4084-4086, design "rock
  // hatching"): short strokes down the fall line, denser and longer where the rock is steeper,
  // a few cross-ticks; warm brown on high-mountain rock at middle slopes, near-black on every
  // steep face; then the cliff line with its teeth on top
  {
    const S = new Float32Array(PX * PX);
    for (let py = 0; py < PX; py++) for (let px = 0; px < PX; px++) S[py * PX + px] = Math.hypot((hp(px + 1, py) - hp(px - 1, py)) / (2 * kmPx), (hp(px, py + 1) - hp(px, py - 1)) / (2 * kmPx));
    const sp0 = (x, y) => S[Math.min(PX - 1, Math.max(0, Math.round(y))) * PX + Math.min(PX - 1, Math.max(0, Math.round(x)))];
    const faceRef = { f: null }; // the cliff faces, once known: the rock hatching leaves them to the cliff marks
    const hatch = (stepM, seed, fn, col, a0) => grid(stepM, seed, (k, r, px, py, wx, wy) => {
      if (isIce(k) || (faceRef.f && faceRef.f(px, py))) return;
      const m = fn(k, sp0(px, py));
      const i = Math.round(wx * 1000 / 3), j = Math.round(wy * 1000 / 3);
      if (m <= 0 || r > 0.6 * Math.min(1, m) * (G[landOf[k]] === G_SCREE ? 0.5 : 1)) return;
      const cc = typeof col === "function" ? col(k) : col;
      const gx = hp(px + 1, py) - hp(px - 1, py), gy = hp(px, py + 1) - hp(px, py - 1), gl = Math.hypot(gx, gy); if (gl < 1e-9) return;
      const ux = -gx / gl, uy = -gy / gl, L = (0.8 + 3.4 * Math.min(1, m) * Math.pow(hash(i, j, seed + 4), 0.8) + hash(i, j, seed + 7) * 1.4) * sc, wob = (hash(i, j, seed + 5) - 0.5) * 0.5;
      const vx = ux * Math.cos(wob) - uy * Math.sin(wob), vy = ux * Math.sin(wob) + uy * Math.cos(wob);
      line(px, py, px + vx * L, py + vy * L, cc, a0);
      if (hash(i, j, seed + 6) < 0.25 * m) { const cx = px + vx * L * 0.5 - vy * 1.4 * sc, cy = py + vy * L * 0.5 + vx * 1.4 * sc; line(cx, cy, cx + vy * 2.6 * sc, cy - vx * 2.6 * sc, cc, a0); }
    });
    const rockAt = (k) => { const g = G[landOf[k]]; return g === G_ROCK || g === G_SCREE; };
    // ink by rock (design "rock hatching", W2): near-black on crystalline and volcanic rock,
    // brown on limestone and soft rock (Atlas limestone sheets, #5A3E2A)
    const ink = (k) => cv.R && (cv.R[k] === 1 || cv.R[k] === 2) ? C.hatchLime : C.hatch;
    // cliffs, drawn the IGN way (user, 5 Dec, IGN 1:25 000 screenshots): the whole rock face,
    // as wide as it is, read on a smooth (cubic B-spline) height field so its borders follow the
    // relief; a light rock tint drawn from the ground around it; tapered strokes down the fall
    // line, darker on spurs and lighter in gullies, a few short strokes along ledges; a thin line
    // along its top. Contours keep showing through it.
    const bs = (t) => { const a = 1 - t; return [a * a * a / 6, (3 * t * t * t - 6 * t * t + 4) / 6, (-3 * t * t * t + 3 * t * t + 3 * t + 1) / 6, t * t * t / 6]; };
    const Hs = H; // the same smooth heights as the shading
    const hs = (x, y) => Hs[Math.min(PX - 1, Math.max(0, Math.round(y))) * PX + Math.min(PX - 1, Math.max(0, Math.round(x)))];
    const grad = (x, y) => [(hs(x + 1, y) - hs(x - 1, y)) / (2 * kmPx), (hs(x, y + 1) - hs(x, y - 1)) / (2 * kmPx)];
    // the face: steep bare rock, or a cap's cliff (mesas: the core marks the cells; a 30 m cliff
    // over a 20 m cell stays under the slope threshold, so a lower one applies near them)
    const capNear = (px, py) => {
      if (!cv.CL) return null;
      for (const [dx, dy] of [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]]) { const k2 = cellAt(px + dx * scale, py + dy * scale); if (cv.CL[k2]) return cv.CAP[k2]; }
      return null;
    };
    const raw = new Float32Array(PX * PX);
    for (let py = 1; py < PX - 1; py++) for (let px = 1; px < PX - 1; px++) {
      const k = cellAt(px, py); if (isWater(k) || isIce(k)) continue; // (the rock runs down to the streams: their line is drawn over it)
      const [gx, gy] = grad(px, py), sl = Math.hypot(gx, gy);
      const g0 = G[landOf[k]], rocky = g0 === G_ROCK || g0 === G_SCREE;
      const cap = capNear(px, py);
      // W31 (user, 5 Dec): cliffs more present, wider in high mountains; a little stricter
      // again (user, 10 Dec: scree takes the rest): faces from 49° on high-mountain rock, 50°
      // on other rock
      const alp = cv.A && cv.A[k] > 64;
      // where faces stand (review E2, the user's mountain maps of 13 Dec, Proposed): sooner on
      // convex ground (crests, spurs, rims, the lips of valley sides), later in hollows; and
      // broken down the fall line into ribs between couloirs of scree
      let fk = 1;
      if (rocky && sl >= 0.8) {
        const r = 60 / mPx, h0 = hs(px, py);
        let m = 0; for (let t = 0; t < 8; t++) m += hs(px + Math.cos(t * Math.PI / 4) * r, py + Math.sin(t * Math.PI / 4) * r);
        const cvx = (h0 - m / 8) * 1000, cf = Math.max(-1, Math.min(1, cvx / 5));
        const ux = gx / sl, uy = gy / sl, wx = (cv.x0 + px * kmPx), wy = (cv.y0 + py * kmPx);
        const rib = fbm((-wx * uy + wy * ux) / 0.05, (wx * ux + wy * uy) / 0.2, 2951, 2);
        fk = (1 - 0.3 * cf) * (0.7 + 0.7 * rib);
      }
      if ((rocky && sl >= (alp ? 1.15 : 1.2) * fk) || (cap !== null && sl >= 0.55 && hs(px, py) <= cap + 0.0015)) raw[py * PX + px] = 1;
    }
    // soft borders: the mask blurred over ~10 m, kept above one half
    const rad = Math.max(1, Math.round(5 / mPx));
    const blur = (src) => { const t = new Float32Array(PX * PX), o = new Float32Array(PX * PX);
      for (let y = 0; y < PX; y++) { let acc = 0; for (let x = -rad; x <= rad; x++) acc += src[y * PX + Math.min(PX - 1, Math.max(0, x))]; for (let x = 0; x < PX; x++) { t[y * PX + x] = acc / (2 * rad + 1); acc += src[y * PX + Math.min(PX - 1, x + rad + 1)] - src[y * PX + Math.max(0, x - rad)]; } }
      for (let x = 0; x < PX; x++) { let acc = 0; for (let y = -rad; y <= rad; y++) acc += t[Math.min(PX - 1, Math.max(0, y)) * PX + x]; for (let y = 0; y < PX; y++) { o[y * PX + x] = acc / (2 * rad + 1); acc += t[Math.min(PX - 1, y + rad + 1) * PX + x] - t[Math.max(0, y - rad) * PX + x]; } }
      return o; };
    const sm = blur(blur(raw));
    const face = new Uint8Array(PX * PX);
    for (let q = 0; q < PX * PX; q++) face[q] = sm[q] >= 0.5 ? 1 : 0;
    // drop specks: faces under ~40 m across
    { const lab = new Int32Array(PX * PX), minA = Math.pow(40 / mPx, 2) * 0.5; let nl = 0; const keep = [0];
      for (let q0 = 0; q0 < PX * PX; q0++) { if (!face[q0] || lab[q0]) continue; const st = [q0]; let cnt = 0; lab[q0] = ++nl;
        while (st.length) { const q = st.pop(); cnt++; const x = q % PX, y = (q / PX) | 0; for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) { const a = x + dx, b = y + dy; if (a < 0 || b < 0 || a >= PX || b >= PX) continue; const q2 = b * PX + a; if (face[q2] && !lab[q2]) { lab[q2] = nl; st.push(q2); } } }
        keep.push(cnt >= minA ? 1 : 0); }
      for (let q = 0; q < PX * PX; q++) face[q] = face[q] && keep[lab[q]] ? 1 : 0; }
    const inFace = (x, y) => { const X = Math.round(x), Y = Math.round(y); return X >= 0 && Y >= 0 && X < PX && Y < PX && face[Y * PX + X] === 1; };
    faceRef.f = inFace;
    hatch(13, 91, (k, sl) => (G[landOf[k]] === G_ROCK && cv.A && cv.A[k] > 64 && sl <= S85) ? 0.15 + 0.5 * Math.min(1, Math.max(0, (sl - S50) / (S85 - S50))) : 0, C.hatchHi, 0.4);
    hatch(14, 95, (k, sl) => rockAt(k) ? (sl - S85) / (S95 - S85) * 0.9 : 0, ink, 0.45);
    // stones (user, 5 Dec): small clusters on gentle rock, dotted lines down the fall line on
    // scree; sizes vary, kept faint
    grid(18, 117, (k, r, px, py, wx, wy) => {
      if (!rockAt(k) || isIce(k) || inFace(px, py)) return;
      const i = Math.round(wx * 1000 / 3), j = Math.round(wy * 1000 / 3), hh = (s3) => hash(i, j, s3);
      const gx = hp(px + 1, py) - hp(px - 1, py), gy = hp(px, py + 1) - hp(px, py - 1), gl = Math.hypot(gx, gy), sl = sp0(px, py);
      const col = [112, 104, 96];
      if (G[landOf[k]] === G_SCREE && gl > 1e-9) {
        if (r > 0.3) return;
        const ux = -gx / gl, uy = -gy / gl, n = 3 + Math.floor(hh(1) * 3), gap = (1.4 + hh(2)) * sc;
        for (let t = 0; t < n; t++) { const w = (hh(10 + t) - 0.5) * 0.8 * sc; disc(px + ux * gap * t - uy * w, py + uy * gap * t + ux * w, (0.3 + 0.4 * hh(20 + t)) * sc, col, 0.45); }
      } else if (sl < S85) {
        if (r > 0.22) return;
        const n = 2 + Math.floor(hh(1) * 3);
        for (let t = 0; t < n; t++) { const a = hh(10 + t) * 6.283, d = hh(20 + t) * 2.2 * sc; disc(px + Math.cos(a) * d, py + Math.sin(a) * d, (0.3 + 0.45 * hh(30 + t)) * sc, col, 0.4); }
      }
    });
    // the marks: no tint on the face, only lines in a rock ink matched to the ground (warm on
    // soft rock and limestone). Two styles to compare (CLIFF_STYLE): "cross", main lines down
    // the face each crossed by a short tick perpendicular to itself, density by face width;
    // "rock", rock seen from above: the edges of a noise stretched down the fall line (ribs and
    // masses), steered by the slope direction read at fixed anchors.
    const style = (typeof process !== "undefined" && process.env.CLIFF_STYLE) || "rock";
    // the rock's personality (user, 6 Dec: rock types clearly identifiable, cliff inks latched
    // to the terrain again): the ink follows the Atlas sheets, near-black on granite (granite
    // cirques #26221E), brown on limestone (karst massif #5A3E2A), warm red-brown on soft beds
    // (badlands and mesas #6E4A2C), dark slate on volcanic rock, cool grey in the high mountains
    const ROCKS = [
      { ink: [38, 34, 30] },  // 0 crystalline: big rounded blocks
      { ink: [90, 62, 42] },  // 1 limestone: ledges stacked along the contours
      { ink: [110, 74, 44] }, // 2 soft beds: bedding crossed by gully flutes
      { ink: [52, 50, 60] },  // 3 volcanic: fine columns down the face
      { ink: [46, 50, 56] },  // 4 schist and gneiss (E5 review): foliation along the strike
    ];
    const lithOf = (k) => (cv.R ? Math.min(4, cv.R[k]) : 0);
    const hiOf = (k) => cv.A && cv.A[k] > 64;
    // high mountains: the same inks, cooler (granite keeps the high-mountain grey)
    const HI = [[56, 52, 50], [78, 62, 50], [92, 70, 52], [52, 50, 60], [54, 58, 64]];
    const inkOf = (k) => (hiOf(k) ? HI[lithOf(k)] : ROCKS[lithOf(k)].ink);
    const seg = (ax, ay, bx, by, col, a0, clip) => { const n = Math.max(2, Math.ceil(Math.hypot(bx - ax, by - ay) * 1.5)); for (let s2 = 0; s2 <= n; s2++) { const x = ax + (bx - ax) * s2 / n, y = ay + (by - ay) * s2 / n; if (!clip || inFace(x, y)) put(x, y, col, a0); } };
    const reach = (x, y, vx, vy) => { let t = 0; while (t < 200 / mPx && inFace(x + vx * (t + 1), y + vy * (t + 1))) t++; return t; };
    if (style === "cross") grid(25, 97, (k, r, px, py, wx, wy) => {
      if (!inFace(px, py)) return;
      const [gx, gy] = grad(px, py), sl = Math.hypot(gx, gy); if (sl < 1e-6) return;
      const ux = -gx / sl, uy = -gy / sl, tx = -uy, ty = ux;
      const up = reach(px, py, -ux, -uy), dn = reach(px, py, ux, uy), wpx = up + dn + 1, wid = wpx * mPx;
      if (r > Math.min(0.6, 0.08 + wid / 120)) return;
      const i = Math.round(wx * 1000 / 7), j = Math.round(wy * 1000 / 7), hsh = (s3) => hash(i, j, s3);
      const ink = inkOf(k), a0 = 0.8;
      // the main line: a random part of the face, at least ~9 m so it always reads as the line
      const L = Math.max(9 / mPx * sc, (0.4 + 0.55 * hsh(98)) * wpx);
      const t0 = wpx >= L ? -up + hsh(99) * (wpx - L) : (dn - up) / 2 - L / 2;
      const ax = px + ux * t0, ay = py + uy * t0;
      seg(ax, ay, ax + ux * L, ay + uy * L, ink, a0, false);
      // its tick: short, perpendicular to the main line, at a random point, off-centre
      const c = 0.25 + 0.5 * hsh(100), cx = ax + ux * L * c, cy = ay + uy * L * c;
      const cl = L * (0.25 + 0.2 * hsh(101)), off = (hsh(102) - 0.5) * 0.7;
      seg(cx - tx * cl * (0.5 + off), cy - ty * cl * (0.5 + off), cx + tx * cl * (0.5 - off), cy + ty * cl * (0.5 - off), ink, a0, false);
    });
    if (style === "rock") {
      const vh = (x, y, s3) => { const i = Math.floor(x), j = Math.floor(y), u = x - i, v = y - j, su = u * u * (3 - 2 * u), sv = v * v * (3 - 2 * v);
        const a = hash(i, j, s3), b = hash(i + 1, j, s3), c = hash(i, j + 1, s3), d = hash(i + 1, j + 1, s3); return a + (b - a) * su + (c - a) * sv + (a - b - c + d) * su * sv; };
      const fbm2 = (x, y, s3) => 0.55 * vh(x, y, s3) + 0.3 * vh(2.03 * x, 2.03 * y, s3 + 7) + 0.15 * vh(4.1 * x, 4.1 * y, s3 + 13);
      const A = 0.04; // anchors every 40 m (km)
      const theta = new Map();
      const thAt = (ia, ja) => { const key = ia * 100003 + ja; let t = theta.get(key); if (t === undefined) { const px = ((ia * A) - cv.x0) / kmPx, py = ((ja * A) - cv.y0) / kmPx; const [gx, gy] = grad(Math.min(PX - 2, Math.max(1, px)), Math.min(PX - 2, Math.max(1, py))); t = Math.atan2(-gy, -gx); theta.set(key, t); } return t; };
      // the face's size at each point (user, 5 Dec): its span down the fall line (m: wider faces,
      // over several cells, get bigger rocks) and its drop from top to bottom (m: higher faces get
      // more rock edges). Both read along the fall line, then averaged over ~25 m of face so the
      // rock pattern changes smoothly.
      const SP = new Float32Array(PX * PX), DH = new Float32Array(PX * PX), FM = new Float32Array(PX * PX);
      for (let py = 1; py < PX - 1; py++) for (let px = 1; px < PX - 1; px++) {
        const q = py * PX + px; if (!face[q]) continue;
        const [gx, gy] = grad(px, py), sl = Math.hypot(gx, gy); if (sl < 1e-6) continue;
        const ux = -gx / sl, uy = -gy / sl, up = reach(px, py, -ux, -uy), dn = reach(px, py, ux, uy);
        SP[q] = (up + dn + 1) * mPx;
        DH[q] = Math.max(0, hs(px - ux * up, py - uy * up) - hs(px + ux * dn, py + uy * dn)) * 1000;
        FM[q] = 1;
      }
      const boxR = (src, r) => { const t = new Float32Array(PX * PX), o = new Float32Array(PX * PX);
        for (let y = 0; y < PX; y++) { let acc = 0; for (let x = -r; x <= r; x++) acc += src[y * PX + Math.min(PX - 1, Math.max(0, x))]; for (let x = 0; x < PX; x++) { t[y * PX + x] = acc; acc += src[y * PX + Math.min(PX - 1, x + r + 1)] - src[y * PX + Math.max(0, x - r)]; } }
        for (let x = 0; x < PX; x++) { let acc = 0; for (let y = -r; y <= r; y++) acc += t[Math.min(PX - 1, Math.max(0, y)) * PX + x]; for (let y = 0; y < PX; y++) { o[y * PX + x] = acc; acc += t[Math.min(PX - 1, y + r + 1) * PX + x] - t[Math.max(0, y - r) * PX + x]; } }
        return o; };
      const rr = Math.max(1, Math.round(12 / mPx)), bm = boxR(FM, rr), bs = boxR(SP, rr), bd = boxR(DH, rr);
      const NZ = new Float32Array(PX * PX).fill(-1), NL = new Float32Array(PX * PX);
      for (let py = 0; py < PX; py++) for (let px = 0; px < PX; px++) {
        if (!face[py * PX + px]) continue;
        const qq = py * PX + px, span = bm[qq] > 0 ? bs[qq] / bm[qq] : 20, drop = bm[qq] > 0 ? bd[qq] / bm[qq] : 20;
        // rock size: x0.7 for a one-cell face (20 m), x1.0 at 40 m, up to x2.5 from ~140 m
        const f = Math.min(2.5, Math.max(0.7, 0.4 + 0.015 * span));
        // rock edges: ~3 levels on a 10 m drop, 7 at 50 m, 12 from 100 m
        NL[qq] = Math.min(12, Math.max(3, 2 + drop / 10));
        const wx = cv.x0 + px * kmPx, wy = cv.y0 + py * kmPx, fa = wx / A, fb = wy / A, ia = Math.floor(fa), ja = Math.floor(fb), ta = fa - ia, tb = fb - ja;
        // high-mountain granite keeps its ribs (validated 5 Dec); other rocks their own look
        const kc = cellAt(px, py), lith = lithOf(kc), hiK = hiOf(kc) && lith === 0;
        // granite masses read with fewer edges, limestone ledges with more
        if (!hiK) NL[qq] *= [0.5, 1.2, 0.75, 1.0, 0.9][lith];
        let v = 0;
        for (const [di, dj, w] of [[0, 0, (1 - ta) * (1 - tb)], [1, 0, ta * (1 - tb)], [0, 1, (1 - ta) * tb], [1, 1, ta * tb]]) {
          const th = thAt(ia + di, ja + dj), dx = (wx - (ia + di) * A) * 1000, dy = (wy - (ja + dj) * A) * 1000; // m
          const u = dx * Math.cos(th) + dy * Math.sin(th), q = -dx * Math.sin(th) + dy * Math.cos(th);
          const oa = (ia + di) * 3.1, ob = (ja + dj) * 1.7;
          let r;
          if (hiK) {
            // high mountains: ribs long down the fall line (~30 m), narrow across (~7 m)
            r = 0.75 * fbm2(u / (30 * f) + oa, q / (7 * f) + ob, 1201) + 0.25 * fbm2(dx / (9 * f), dy / (9 * f), 1203);
          } else if (lith === 0) {
            // granite: big rounded blocks, a little longer down the face
            r = 0.7 * fbm2(u / (34 * f) + oa, q / (26 * f) + ob, 1211) + 0.3 * fbm2(dx / (16 * f), dy / (16 * f), 1213);
          } else if (lith === 1) {
            // limestone: ledges along the contours, short down the face, long across it
            r = 0.8 * fbm2(u / (6 * f) + oa, q / (40 * f) + ob, 1221) + 0.2 * fbm2(dx / (10 * f), dy / (10 * f), 1223);
          } else if (lith === 2) {
            // soft beds: bedding along the contours crossed by fine flutes down the face
            r = 0.7 * fbm2(u / (6 * f) + oa, q / (34 * f) + ob, 1231) + 0.3 * fbm2(u / (26 * f) + oa, q / (6 * f) + ob, 1233);
          } else if (lith === 4) {
            // schist and gneiss: thin foliation bands along the strike, whatever the face's
            // direction, broken into slabs (design: foliated dark schist, fine hatching)
            const st = cv.STR ? cv.STR[kc] : th, fu = dx * Math.cos(st) + dy * Math.sin(st), fq = -dx * Math.sin(st) + dy * Math.cos(st);
            r = 0.8 * fbm2(fu / (45 * f) + oa, fq / (3.5 * f) + ob, 1251) + 0.2 * fbm2(dx / (12 * f), dy / (12 * f), 1253);
          } else {
            // volcanic: narrow columns down the face
            r = 0.85 * fbm2(u / (25 * f) + oa, q / (3.5 * f) + ob, 1241) + 0.15 * fbm2(dx / (8 * f), dy / (8 * f), 1243);
          }
          v += w * r;
        }
        NZ[py * PX + px] = v;
      }
      // the edges of the rock masses: where the noise crosses its levels; darker on the side
      // facing away from the light (north-west light, as the hill shading)
      for (let py = 1; py < PX - 1; py++) for (let px = 1; px < PX - 1; px++) {
        const q = py * PX + px, v = NZ[q]; if (v < 0) continue;
        const lev = (x) => Math.floor(x * NL[q]);
        const r1 = NZ[q + 1], d1 = NZ[q + PX];
        if ((r1 >= 0 && lev(r1) !== lev(v)) || (d1 >= 0 && lev(d1) !== lev(v))) {
          const k = cellAt(px, py), gxn = (r1 >= 0 ? r1 : v) - v, gyn = (d1 >= 0 ? d1 : v) - v;
          const shade = gxn + gyn > 0 ? 0.9 : 0.55;
          put(px, py, inkOf(k), shade);
        }
      }
    }
    // talus below the faces (W31): scree dots on the ground just downslope of a face, sparser
    // further down (never on water, ice or forest)
    grid(9, 103, (k, r, px, py) => {
      if (inFace(px, py) || isIce(k) || isForest(k)) return;
      const [gx, gy] = grad(px, py), sl = Math.hypot(gx, gy); if (sl < 0.2) return;
      const ux = gx / sl, uy = gy / sl; // upslope
      let hit = -1;
      for (let t = 1; t < 50 / mPx; t++) if (inFace(px + ux * t, py + uy * t)) { hit = t * mPx; break; }
      if (hit < 0 || r > 0.75 * (1 - hit / 50)) return;
      disc(px, py, 0.6 * sc, [120, 112, 102], 0.75);
    });
    // the top line: face border pixels whose ground just upslope is outside the face
    for (let py = 2; py < PX - 2; py++) for (let px = 2; px < PX - 2; px++) {
      const q = py * PX + px; if (!face[q]) continue;
      if (face[q - 1] && face[q + 1] && face[q - PX] && face[q + PX]) continue;
      const [gx, gy] = grad(px, py), sl = Math.hypot(gx, gy) || 1;
      if (inFace(px + gx / sl * 1.2, py + gy / sl * 1.2)) continue;
      put(px, py, inkOf(cellAt(px, py)), 0.8);
    }
  }
  // rivers as smooth lines (OSM, user 6 Dec): each segment a capsule whose radius follows the
  // width between its ends, covered by distance (anti-aliased, round joins and ends); seasonal
  // streams dashed by true length with round dash ends. Rivers and lakes are one water (user,
  // 6 Dec): the same fill and border colours, in a strict order (land, lakes with their shore
  // line, river borders, river fills, seasonal dashes), so a river's fill runs over the shore
  // line where it enters a lake and the two waters merge; a stream too thin for a fill is drawn
  // in the border colour
  const DRYC = [127, 167, 196], RBW = 1.3; // river border width, px (as the lakes' shore line)
  const covP = new Float32Array(PX * PX), covF = new Float32Array(PX * PX), covS = new Float32Array(PX * PX);
  const capsule = (cov, ax, ay, bx, by, ra, rb) => {
    const r = Math.max(ra, rb), x0 = Math.max(0, Math.floor(Math.min(ax, bx) - r - 1)), x1 = Math.min(PX - 1, Math.ceil(Math.max(ax, bx) + r + 1));
    const y0 = Math.max(0, Math.floor(Math.min(ay, by) - r - 1)), y1 = Math.min(PX - 1, Math.ceil(Math.max(ay, by) + r + 1));
    const dx = bx - ax, dy = by - ay, l2 = dx * dx + dy * dy;
    for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) {
      const t = l2 > 0 ? Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / l2)) : 0;
      const d = Math.hypot(x - (ax + dx * t), y - (ay + dy * t)), rr = ra + (rb - ra) * t, v = Math.max(0, Math.min(1, rr + 0.5 - d));
      const q = y * PX + x; if (v > cov[q]) cov[q] = v;
    }
  };
  const rad = (w) => Math.max(0.6 * sc, w / mPx / 2);
  // badland rills (Atlas: rill ink of the colour set, 0.55 px at 75%): fine lines, under the streams
  if (cv.RILLS) {
    const covR = new Float32Array(PX * PX);
    for (const l of cv.RILLS) {
      for (let s = 1; s < l.length; s++) {
        const [x1, y1, x2, y2] = [l[s - 1][0] / kmPx, l[s - 1][1] / kmPx, l[s][0] / kmPx, l[s][1] / kmPx];
        if (x1 < -5 && x2 < -5 || y1 < -5 && y2 < -5 || x1 > PX + 5 && x2 > PX + 5 || y1 > PX + 5 && y2 > PX + 5) continue;
        capsule(covR, x1, y1, x2, y2, 0.35 * sc, 0.35 * sc);
      }
    }
    for (let q = 0; q < PX * PX; q++) {
      if (!covR[q] || isWater(K[q])) continue;
      const ink = badPal(landOf[K[q]])[3], o = q * 3;
      for (let t = 0; t < 3; t++) rgb[o + t] = rgb[o + t] + (ink[t] - rgb[o + t]) * covR[q] * 0.75;
    }
  }
  // the routed streams follow 20 m cell centres in 45-degree legs: round the corners (Chaikin,
  // ends kept so junctions stay joined), then let the line wander a few metres across its cell
  // by noise read at the world position, so a line meets itself across window edges; the wander
  // fades to nothing within 30 m of each end (user, 6 Dec)
  const lerp = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + ((b[2] ?? a[2]) - a[2]) * t, a[3]];
  const smoothLine = (rv) => {
    let l = rv;
    for (let it = 0; it < 3 && l.length > 2; it++) {
      const o = [l[0]];
      for (let s = 0; s < l.length - 1; s++) { o.push(lerp(l[s], l[s + 1], 0.25), lerp(l[s], l[s + 1], 0.75)); }
      o.push(l[l.length - 1]); l = o;
    }
    // resample to ~4 m so the wander has room on long straight legs
    const r = [l[0]];
    for (let s = 1; s < l.length; s++) {
      const a = l[s - 1], b = l[s], n = Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / 0.004);
      for (let t = 1; t <= n; t++) r.push(lerp(a, b, t / n));
    }
    const cum = [0];
    for (let s = 1; s < r.length; s++) cum.push(cum[s - 1] + Math.hypot(r[s][0] - r[s - 1][0], r[s][1] - r[s - 1][1]));
    const L = cum[cum.length - 1];
    return r.map((p, s) => {
      const fade = Math.min(1, Math.min(cum[s], L - cum[s]) / 0.03);
      if (fade <= 0) return p;
      const a = r[Math.max(0, s - 1)], b = r[Math.min(r.length - 1, s + 1)], dl = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
      const wx = cv.x0 + p[0], wy = cv.y0 + p[1], d = (fbm(wx / 0.06, wy / 0.06, 1301) - 0.5) * 2 * 0.0045 * fade;
      return [p[0] - (b[1] - a[1]) / dl * d, p[1] + (b[0] - a[0]) / dl * d, p[2], p[3]];
    });
  };
  for (const rv0 of rivers) {
    const rv = smoothLine(rv0);
    let run = 0;
    for (let s = 1; s < rv.length; s++) {
      const [ax, ay, aw, dry] = rv[s - 1], [bx, by, bw] = rv[s];
      const [x1, y1, x2, y2] = [ax / kmPx, ay / kmPx, bx / kmPx, by / kmPx]; // river lines are in km from the window's corner
      const seg = Math.hypot(x2 - x1, y2 - y1);
      if (x1 < -20 && x2 < -20 || y1 < -20 && y2 < -20 || x1 > PX + 20 && x2 > PX + 20 || y1 > PX + 20 && y2 > PX + 20) { run += seg; continue; }
      if (!dry) {
        const ra = rad(aw), rb = rad(bw ?? aw);
        capsule(covP, x1, y1, x2, y2, ra, rb);
        if (Math.max(ra, rb) > RBW + 0.3) capsule(covF, x1, y1, x2, y2, Math.max(0, ra - RBW), Math.max(0, rb - RBW));
        run += seg;
        continue;
      }
      // dashes: on for `on` px, off for `off` px, along the line's whole length
      const wash = aw >= 6, on = (wash ? 6 : 3) * sc, off = (wash ? 3 : 2) * sc, per = on + off, r = wash ? 1.0 * sc : 0.6 * sc;
      let t = 0;
      while (t < seg) {
        const ph = (run + t) % per;
        if (ph < on) {
          const e = Math.min(seg, t + (on - ph)), u0 = t / seg, u1 = e / seg;
          if (e - t > 0.3) capsule(covS, x1 + (x2 - x1) * u0, y1 + (y2 - y1) * u0, x1 + (x2 - x1) * u1, y1 + (y2 - y1) * u1, r * 0.8, r * 0.8);
          t = e;
        } else t += per - ph;
      }
      run += seg;
    }
  }
  const paint = (cov, col, inLakes) => {
    for (let q = 0; q < PX * PX; q++) {
      if (!cov[q] || (!inLakes && isWater(K[q]) && SD[q] > 1.5)) continue;
      const o = q * 3;
      for (let t = 0; t < 3; t++) rgb[o + t] = rgb[o + t] + (col[t] - rgb[o + t]) * cov[q];
    }
  };
  paint(covP, C.waterLine, false); // river borders (none inside a lake: its fill shows there)
  paint(covF, C.water, true); // river fills, over the lake shore line at a mouth
  paint(covS, DRYC, false); // seasonal streams
  // dolines (2c-4c, Atlas ~4087): a small ellipse outline (0.7 × 0.5 of the radius); where a
  // stream sinks, a blue funnel and a dark dot (swallow hole)
  if (cv.DOL) {
    const DC = [140, 123, 99], SWC = [63, 134, 194], SWD = [31, 79, 128];
    for (const [dx, dy, r, sw] of cv.DOL) {
      const cx = dx / kmPx, cy = dy / kmPx, rx = Math.max(1.5 * sc, r * 0.7 / kmPx), ry = Math.max(1.1 * sc, r * 0.5 / kmPx);
      if (cx < -rx || cy < -ry || cx > PX + rx || cy > PX + ry) continue;
      if (sw === 2) {
        // the swallow hole of a blind valley: the funnel alone, a little larger (Atlas cave zone)
        const rr = 3.4 * sc;
        for (const o of [0, 0.7]) { line(cx - rr + o, cy - rr, cx + o, cy + rr * 0.6, SWC, 1); line(cx + o, cy + rr * 0.6, cx + rr + o, cy - rr, SWC, 1); }
        disc(cx, cy + 2 * sc, 1.3 * sc, SWD);
        continue;
      }
      const nseg = Math.max(16, Math.ceil(rx * 2));
      for (let a = 0; a < nseg; a++) {
        const t0 = a / nseg * 6.2832, t1 = (a + 1) / nseg * 6.2832;
        line(cx + rx * Math.cos(t0), cy + ry * Math.sin(t0), cx + rx * Math.cos(t1), cy + ry * Math.sin(t1), DC, 0.9);
      }
      if (sw) {
        const rr = 2.6 * sc;
        line(cx - rr, cy - rr, cx, cy + rr * 0.6, SWC, 1); line(cx, cy + rr * 0.6, cx + rr, cy - rr, SWC, 1);
        disc(cx, cy + 1.6 * sc, 1.1 * sc, SWD);
      }
    }
  }
  // beaver dams (slice 5, GC7): a short dark brown bar across the stream, at the pond's foot
  for (const seg of cv.DAML || []) {
    const w = Math.max(1.2, 4 / mPx); // a dam about 4 m thick
    for (let i = 0; i + 1 < seg.length; i++) for (let o = -w / 2; o <= w / 2; o += 0.5) {
      const [ax, ay] = seg[i], [bx, by] = seg[i + 1], d = Math.hypot(bx - ax, by - ay) || 1, nx = -(by - ay) / d * o * kmPx, ny = (bx - ax) / d * o * kmPx;
      line((ax + nx) / kmPx, (ay + ny) / kmPx, (bx + nx) / kmPx, (by + ny) / kmPx, [112, 78, 48], 0.95);
    }
  }
  // special places (slice 5): a rock span over the stream, a second outlet stream, a crack, a
  // fall into a hole, an arch, the oldest trees
  if (cv.SPL) {
    const P = ([x, y]) => [x / kmPx, y / kmPx];
    for (const [kind, seg] of cv.SPL.lines) {
      for (let i = 0; i + 1 < seg.length; i++) {
        const [ax, ay] = P(seg[i]), [bx, by] = P(seg[i + 1]);
        if (kind === "lake with two outlets") { const w = Math.max(1, 1.2 * sc); for (let o = -w / 2; o <= w / 2; o += 0.5) line(ax + o, ay, bx + o, by, [94, 147, 196], 0.95); }
        // an open fissure, in the map's rock convention: two thin brown edges with short ticks
        // pointing into the crack (the cleft sign)
        else if (kind === "open fissure") {
          const d = Math.hypot(bx - ax, by - ay) || 1, ux = (bx - ax) / d, uy = (by - ay) / d, nx = -uy, ny = ux, hw = Math.max(1.2, 1.4 * sc), RB = [120, 80, 45];
          for (const sgn of [-1, 1]) line(ax + nx * hw * sgn, ay + ny * hw * sgn, bx + nx * hw * sgn, by + ny * hw * sgn, RB, 0.85);
          const step = Math.max(2.5, 3 * sc);
          for (let t = (i % 2) * step / 2; t < d; t += step) for (const sgn of [-1, 1]) { const cx = ax + ux * t, cy = ay + uy * t; line(cx + nx * (hw + 1.6 * sc) * sgn, cy + ny * (hw + 1.6 * sc) * sgn, cx + nx * hw * sgn, cy + ny * hw * sgn, RB, 0.7); }
        }
        else if (kind === "natural bridge") { const d = Math.hypot(bx - ax, by - ay) || 1, nx = -(by - ay) / d, ny = (bx - ax) / d, w = Math.max(1.5, 4 / mPx); for (const s2 of [-1, 1]) line(ax + nx * w * s2, ay + ny * w * s2, bx + nx * w * s2, by + ny * w * s2, [60, 50, 45], 1); for (let o = -w + 0.5; o < w; o += 0.5) line(ax + nx * o, ay + ny * o, bx + nx * o, by + ny * o, [175, 165, 150], 0.9); }
      }
    }
    for (const [kind, x, y] of cv.SPL.marks) {
      const px = x / kmPx, py = y / kmPx, R = Math.max(4, 6 * sc);
      if (px < -20 || py < -20 || px > PX + 20 || py > PX + 20) continue;
      if (kind === "arch") { for (let a = 0; a < 16; a++) { const t0 = Math.PI + a / 16 * Math.PI, t1 = Math.PI + (a + 1) / 16 * Math.PI; for (const w of [0, 1]) line(px + (R - w) * Math.cos(t0), py + (R - w) * Math.sin(t0), px + (R - w) * Math.cos(t1), py + (R - w) * Math.sin(t1), [50, 40, 35], 1); } line(px - R - 1, py, px - R + 2, py, [50, 40, 35]); line(px + R - 2, py, px + R + 1, py, [50, 40, 35]); }
      // a swallow hole: a soft grey-brown opening, with the map's sink sign (the blue funnel of
      // the dolines where a stream sinks) just over it, pointing down into it
      else if (kind === "hole") {
        const r0 = Math.max(2, 2.4 * sc);
        for (let dy = -r0 - 1; dy <= r0 + 1; dy++) for (let dx = -r0 - 1; dx <= r0 + 1; dx++) { const d = Math.hypot(dx, dy * 1.3); if (d <= r0) put(px + dx, py + dy, d > r0 - 1 ? [110, 96, 80] : [128, 116, 102], 0.8); }
        const rr = 2.6 * sc, fy = py - r0 - 1.0 * sc - rr * 0.6; // over the hole, pointing down into it
        line(px - rr, fy - rr * 0.8, px, fy + rr * 0.6, [63, 134, 194], 1); line(px, fy + rr * 0.6, px + rr, fy - rr * 0.8, [63, 134, 194], 1);
      }
      // a sinkhole: a brown ring with ticks pointing in (the depression sign)
      else if (kind === "doline") { const r0 = Math.max(4, 5 * sc); for (let a = 0; a < 40; a++) { const t = a / 40 * 2 * Math.PI; put(px + r0 * Math.cos(t), py + r0 * Math.sin(t), [120, 80, 45]); } for (let a = 0; a < 8; a++) { const t = a / 8 * 2 * Math.PI; line(px + r0 * Math.cos(t), py + r0 * Math.sin(t), px + (r0 - 2.5) * Math.cos(t), py + (r0 - 2.5) * Math.sin(t), [120, 80, 45]); } }
      // a pillar or stack: a dark rock dot lit from the north-west, its shadow to the south-east
      else if (kind === "pillar") { const r0 = Math.max(2.5, 3 * sc); for (let dy = -r0 - 3; dy <= r0 + 3; dy++) for (let dx = -r0 - 3; dx <= r0 + 3; dx++) { const d = Math.hypot(dx - 2, dy - 2); if (d <= r0) put(px + dx, py + dy, [40, 40, 40], 0.35); } for (let dy = -r0; dy <= r0; dy++) for (let dx = -r0; dx <= r0; dx++) { const d = Math.hypot(dx, dy); if (d <= r0) put(px + dx, py + dy, d < r0 * 0.5 && dx + dy < 0 ? [150, 140, 130] : [70, 62, 55], 1); } }
      // the oldest trees: a crown at its size (the giant 50 m across, the survivor about 25 m
      // and twisted), lobed, lit from the north-west, its shadow to the south-east
      else if (kind === "tree giant" || kind === "tree survivor") {
        const giant = kind === "tree giant", Rm = giant ? 25 : 15, R0 = Math.max(3, Rm / mPx), lobes = giant ? 7 : 3;
        const ph = (x * 997 + y * 131) % 6.283, rad = (t) => R0 * (giant ? 0.86 + 0.1 * Math.sin(lobes * t + ph) + 0.05 * Math.sin(13 * t + 2 * ph) : 0.85 + 0.15 * Math.sin(lobes * t + ph) + 0.08 * Math.sin(7 * t + ph));
        const base = giant ? [58, 108, 50] : [92, 104, 62], dark = giant ? [26, 56, 26] : [48, 56, 32], lite = giant ? [120, 170, 90] : [150, 155, 100];
        const ext = Math.ceil(R0 * 1.5);
        for (let dy = -ext; dy <= ext; dy++) for (let dx = -ext; dx <= ext; dx++) {
          const sx = dx - R0 * 0.3, sy = dy - R0 * 0.3, ts = Math.atan2(sy, sx);
          if (Math.hypot(sx, sy) <= rad(ts)) put(px + dx, py + dy, [30, 40, 30], 0.3);
        }
        // a pale halo, so the crown reads on rock hatching and dense symbols
        for (let dy = -ext; dy <= ext; dy++) for (let dx = -ext; dx <= ext; dx++) {
          const t = Math.atan2(dy, dx), d = Math.hypot(dx, dy), rr = rad(t);
          if (d > rr && d <= rr + 1.8) put(px + dx, py + dy, [248, 246, 236], 0.9);
        }
        for (let dy = -ext; dy <= ext; dy++) for (let dx = -ext; dx <= ext; dx++) {
          const t = Math.atan2(dy, dx), d = Math.hypot(dx, dy), rr = rad(t);
          if (d > rr) continue;
          const l = Math.max(0, Math.min(1, 0.5 - (dx + dy) / (2.8 * R0) + 0.15 * Math.sin(lobes * t + ph) * (d / rr)));
          const col = d > rr - 1.2 ? dark : l > 0.5 ? mix(base, lite, (l - 0.5) * 1.6) : mix(dark, base, l * 2);
          put(px + dx, py + dy, col, 1);
        }
      }
    }
  }
  // geothermal fields: stipple on crust and sulphur, orange mats round hot water, travertine
  // rims, then the warm stream (orange cooling to blue) and the elements
  if (GM) {
    const at = (px, py) => { const X = Math.round(px), Y = Math.round(py); return X >= 0 && Y >= 0 && X < PX && Y < PX ? GM[Y * PX + X] : 0; };
    const fine = Math.max(1, Math.round(2 / mPx));
    for (let py = 0; py < PX; py += fine) for (let px = 0; px < PX; px += fine) {
      const t = at(px, py); if (!t) continue;
      const wx = cv.x0 + px * kmPx, wy = cv.y0 + py * kmPx, hh = hash(Math.floor(wx * 500), Math.floor(wy * 500), 3551);
      if ((t === 3 && hh < 0.025) || (t >= 4 && hh < 0.07)) put(px, py, t >= 4 ? [200, 170, 30] : [150, 140, 120]);
      // the field's rim: orange mats round warm and hot water (not on crust or acid ground)
      if ((t === 1 || t === 2) && hh < 0.6) { const r = Math.max(1, 3 / mPx); if (!at(px + r, py) || !at(px - r, py) || !at(px, py + r) || !at(px, py - r)) put(px, py, [214, 140, 60], 0.9); }
      // travertine: small rimstone arcs
      if (t === 2 && hh > 0.9985) { const R = 6 * sc; for (let a = 0; a < 8; a++) { const t0 = 0.35 + a / 8 * 2.4, t1 = 0.35 + (a + 1) / 8 * 2.4; line(px + R * Math.cos(t0), py + R * 0.66 * Math.sin(t0), px + R * Math.cos(t1), py + R * 0.66 * Math.sin(t1), [185, 140, 90], 0.9); } }
    }
    for (const seg of cv.GEOL || []) {
      for (let i = 0; i + 1 < seg.length; i++) {
        // (orange to amber, then fading out over the river's blue: a straight blend would pass
        // through purple)
        const t = i / Math.max(1, seg.length - 2), col = mix([222, 96, 40], [236, 160, 60], Math.min(1, t * 1.5)), al = Math.min(1, 2.5 * (1 - t));
        const w = Math.max(1, 1.6 * sc);
        for (let o = -w / 2; o <= w / 2; o += 0.5) line(seg[i][0] / kmPx + o, seg[i][1] / kmPx, seg[i + 1][0] / kmPx + o, seg[i + 1][1] / kmPx, col, al);
      }
    }
    for (const [kind, x, y, cls] of cv.GEOM || []) {
      const px = x / kmPx, py = y / kmPx;
      if (px < -20 || py < -20 || px > PX + 20 || py > PX + 20) continue;
      const u = sc;
      if (kind === "pool") { const r = 3.4 * u; for (let dy = -r; dy <= r; dy += 0.5) for (let dx = -r; dx <= r; dx += 0.5) { const q = (dx / r) ** 2 + (dy / (0.8 * r)) ** 2; if (q <= 1) put(px + dx, py + dy, q > 0.7 ? [20, 80, 130] : cls >= 2 ? [64, 190, 205] : [110, 170, 215]); } }
      else if (kind === "geyser") { disc(px, py, 2.2 * u, [40, 120, 200]); for (let a = 0; a < 8; a++) { const an = a * Math.PI / 4; line(px + 3.2 * u * Math.cos(an), py + 3.2 * u * Math.sin(an), px + 5.2 * u * Math.cos(an), py + 5.2 * u * Math.sin(an), [10, 40, 90], 1); } }
      else if (kind === "mud pot") { disc(px, py, 1.6 * u, [60, 45, 35]); disc(px, py, 1.1 * u, [120, 100, 85]); }
      else if (kind === "fumarole") { const S = [70, 70, 70]; disc(px, py, 1.6 * u, S); for (const o of [-0.4, 0, 0.4]) { line(px + o, py - 1.6 * u, px + 1.5 * u + o, py - 3.6 * u, S); line(px + 1.5 * u + o, py - 3.6 * u, px - 0.6 * u + o, py - 5.6 * u, S); line(px - 0.6 * u + o, py - 5.6 * u, px + 1.4 * u + o, py - 7.6 * u, S); } }
      else if (kind === "gas hollow") { const R = 4.5 * u; for (let a = 0; a < 12; a++) { const t0 = a * Math.PI / 6; line(px + R * Math.cos(t0), py + R * Math.sin(t0), px + R * Math.cos(t0 + 0.26), py + R * Math.sin(t0 + 0.26), [140, 40, 150], 1); } }
    }
  }
  // resurgences (user, 15 Dec): where a stream comes out of the hill, a blue ring at the slope's
  // foot with a short spout down the stream
  if (cv.SPRINGS) {
    for (const [sx, sy, dx2, dy2] of cv.SPRINGS) {
      const px = sx / kmPx, py = sy / kmPx, qx = dx2 / kmPx, qy = dy2 / kmPx;
      if (px < -10 || py < -10 || px > PX + 10 || py > PX + 10) continue;
      const dl = Math.hypot(qx - px, qy - py) || 1, ux = (qx - px) / dl, uy = (qy - py) / dl, r = 4 * sc;
      for (let a = 0; a < 24; a++) { const t0 = a / 24 * 2 * Math.PI, t1 = (a + 1) / 24 * 2 * Math.PI; line(px + r * Math.cos(t0), py + r * Math.sin(t0), px + r * Math.cos(t1), py + r * Math.sin(t1), [31, 95, 153], 1.1); }
      disc(px, py, 1.6 * sc, [63, 134, 194]);
      line(px + ux * r, py + uy * r, px + ux * (r + 5 * sc), py + uy * (r + 5 * sc), [31, 95, 153], 1.4);
    }
  }
  // waterfalls (Atlas ~663 to ~672): bars across the stream at the lip (free fall two, tiered
  // one per tier, cascade three short ones), a plunge pool below a fall that does not end in
  // water (a dashed rock pool below a dry fall), and the height in metres beside the lip
  if (cv.FALLS) {
    const FB = [31, 95, 153], FD = [122, 106, 88], LB = [42, 99, 160], LD = [106, 90, 72], POOL = [63, 134, 194];
    // a 3 × 5 bitmap font for the digits and "m"
    const GL = { 0: "111101101101111", 1: "010110010010111", 2: "111001111100111", 3: "111001111001111", 4: "101101111001001", 5: "111100111001111", 6: "111100111101111", 7: "111001001001001", 8: "111101111101111", 9: "111101111001111", m: "000000111111101" };
    const text = (s, x, y, col) => {
      const u = Math.max(1, Math.round(1.3 * sc));
      const glyph = (c, ox, halo) => { const g = GL[c]; for (let r = 0; r < 5; r++) for (let q = 0; q < 3; q++) if (g[r * 3 + q] === "1") for (let a = 0; a < u; a++) for (let b = 0; b < u; b++) { const X = ox + q * u + a, Y = y + r * u + b; if (halo) { for (let hy = -1; hy <= 1; hy++) for (let hx = -1; hx <= 1; hx++) put(X + hx, Y + hy, [250, 250, 245], 0.85); } else put(X, Y, col); } };
      for (const halo of [true, false]) { let ox = Math.round(x); for (const c of s) { if (c === " ") { ox += 2 * u; continue; } glyph(c, ox, halo); ox += 4 * u; } }
    };
    const placed = [];
    for (const [lx, ly, fx, fy, h, tiers, kind, w, lab] of cv.FALLS) {
      const px = lx / kmPx, py = ly / kmPx, qx = fx / kmPx, qy = fy / kmPx;
      if (px < -20 || py < -20 || px > PX + 20 || py > PX + 20) continue;
      const dx = qx - px, dy = qy - py, dl = Math.hypot(dx, dy) || 1, ux = dx / dl, uy = dy / dl, nx = -uy, ny = ux;
      const hl = Math.max(3.2 * sc, w / 1000 / kmPx / 2 + 2.4 * sc), dry = kind === 3;
      const offs = kind === 0 ? [0, 1.8 * sc] : kind === 2 ? [0, Math.min(dl, 6 * sc) / 2, Math.min(dl, 6 * sc)] : kind === 1 ? Array.from({ length: Math.min(tiers, 4) }, (_, t) => t * Math.max(dl, 3 * sc) / Math.min(tiers, 4)) : [0];
      const sw = kind === 2 ? 0.75 : 1;
      for (const o of offs) {
        const cx = px + ux * o, cy = py + uy * o, hh = kind === 2 ? hl * 0.75 : hl;
        for (const t of kind === 2 ? [0] : [-0.5, 0.5]) line(cx - nx * hh + ux * t, cy - ny * hh + uy * t, cx + nx * hh + ux * t, cy + ny * hh + uy * t, dry ? FD : FB, sw);
      }
      // the pool, unless the foot lies in a lake, the sea or a river
      const rr = Math.min(Math.max(1.1 * sc + h / (kmPx * 1000 * 14), 1.3 * sc), 3.5 * sc), ox = qx + ux * rr * 0.5, oy = qy + uy * rr * 0.5;
      const fi = Math.min(N - 1, Math.max(0, Math.floor(oy / scale))), fj = Math.min(N - 1, Math.max(0, Math.floor(ox / scale)));
      const wetFoot = isWater(W[fi * N + fj]);
      if (kind !== 2 && h >= 15 && !wetFoot) {
        const nseg = 20;
        for (let a = 0; a < nseg; a++) {
          if (dry && a % 2) continue;
          const t0 = a / nseg * 6.2832, t1 = (a + 1) / nseg * 6.2832;
          line(ox + rr * Math.cos(t0), oy + rr * 0.75 * Math.sin(t0), ox + rr * Math.cos(t1), oy + rr * 0.75 * Math.sin(t1), dry ? FD : POOL, 0.8);
        }
        if (!dry) disc(ox, oy, rr * 0.6, C.water, 0.7);
      }
      // labels give way to a taller fall's label close by (the list comes tallest first)
      const tx = px + nx * (hl + 3 * sc) + 1, ty = py + ny * (hl + 3 * sc) - 3 * sc;
      // the height shows only on hover in the game (user, 7 Dec); review renders show it with --labels
      if (opts.labels && lab && placed.every(([ax, ay]) => Math.hypot(ax - tx, ay - ty) > 40 * sc)) { placed.push([tx, ty]); text(`${Math.round(h)} m`, tx, ty, dry ? LD : LB); }
    }
  }
  return { rgb, PX };
}
