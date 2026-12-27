//! The ground pass of the map drawing: a faithful port of `drawCover` in
//! tools/parity/cover_draw.mjs (lines 49 to 493), from the cell grids to the picture's colours.
//! The symbols, rock and water lines follow in `marks.rs`. Grids the JavaScript keeps in
//! Float32Array are kept in f32 here, so the numbers read back are the same.

use super::input::Cover;
use super::js::{self, fbm, hash, mix, u8of, vnoise};
use super::season::Season;

pub(super) type Rgb = [f64; 3];

pub(super) mod c {
    use super::Rgb;
    pub const PAPER: Rgb = [242.0, 238.0, 227.0];
    pub const MEADOW: Rgb = [226.0, 237.0, 201.0];
    pub const STEPPE: Rgb = [233.0, 226.0, 192.0];
    pub const STEPPE_DARK: Rgb = [228.0, 219.0, 179.0];
    pub const STEPPE_LIGHT: Rgb = [238.0, 233.0, 206.0];
    pub const TUNDRA: Rgb = [227.0, 230.0, 218.0];
    pub const SAND: Rgb = [243.0, 228.0, 190.0];
    pub const SALT: Rgb = [236.0, 234.0, 226.0];
    pub const MARSH: Rgb = [220.0, 230.0, 210.0];
    pub const BOG: Rgb = [230.0, 228.0, 204.0];
    pub const SCRUB: Rgb = [214.0, 226.0, 178.0];
    pub const FOREST: Rgb = [202.0, 224.0, 176.0];
    pub const FOREST_DENSE: Rgb = [183.0, 213.0, 155.0];
    pub const FOREST_OPEN: Rgb = [221.0, 235.0, 201.0];
    pub const FOREST_EDGE: Rgb = [153.0, 186.0, 135.0];
    pub const RAIN: Rgb = [166.0, 204.0, 139.0];
    pub const RAIN_DEEP: Rgb = [155.0, 196.0, 127.0];
    pub const ROCK: Rgb = [232.0, 225.0, 214.0];
    pub const WATER: Rgb = [169.0, 208.0, 224.0];
    pub const WATER_LINE: Rgb = [79.0, 143.0, 192.0];
    pub const TREE: Rgb = [96.0, 138.0, 81.0];
    pub const TROPIC: Rgb = [82.0, 125.0, 72.0];
    pub const SHRUB: Rgb = [137.0, 151.0, 101.0];
    pub const SAV_TREE: Rgb = [122.0, 138.0, 85.0];
    pub const TUSSOCK: Rgb = [157.0, 146.0, 105.0];
    pub const MARSH_SYM: Rgb = [133.0, 160.0, 119.0];
    pub const SCREE: Rgb = [133.0, 126.0, 116.0];
    pub const GRAVEL: Rgb = [229.0, 225.0, 214.0];
    pub const GRAVEL_DOT: Rgb = [140.0, 140.0, 136.0];
    pub const FAN: Rgb = [236.0, 230.0, 210.0];
    pub const FAN_DOT: Rgb = [176.0, 164.0, 138.0];
    pub const CONTOUR: Rgb = [196.0, 154.0, 112.0];
    pub const CONTOUR_JG: Rgb = [168.0, 124.0, 82.0];
    pub const CONTOUR_IDX: Rgb = [165.0, 118.0, 74.0];
    pub const ICE: Rgb = [234.0, 244.0, 248.0];
    pub const ICE_LINE: Rgb = [127.0, 176.0, 210.0];
    pub const CREV: Rgb = [110.0, 160.0, 200.0];
    pub const MORAINE: Rgb = [228.0, 222.0, 208.0];
    pub const MORAINE_DOT: Rgb = [138.0, 106.0, 74.0];
    pub const POLY_LINE: Rgb = [158.0, 170.0, 150.0];
    pub const ROCK_C: Rgb = [154.0, 148.0, 140.0];
    pub const ROCK_CI: Rgb = [119.0, 113.0, 106.0];
    pub const HATCH: Rgb = [58.0, 52.0, 48.0];
    pub const HATCH_LIME: Rgb = [90.0, 62.0, 42.0];
    pub const HATCH_HI: Rgb = [107.0, 74.0, 50.0];
    pub const ROCK_HI: Rgb = [233.0, 219.0, 200.0];
    pub const SLIP: Rgb = [201.0, 162.0, 106.0];
    pub const DUNE_BODY: Rgb = [214.0, 176.0, 118.0];
    pub const DUNE_CREST: Rgb = [138.0, 90.0, 46.0];
    pub const BARCHAN: Rgb = [244.0, 226.0, 180.0];
    pub const BARCHAN_LINE: Rgb = [201.0, 174.0, 124.0];
}

pub(super) const CLIFF_V: f64 = 2.0;
pub(super) const S50: f64 = 0.7;
pub(super) const S85: f64 = 1.3;
pub(super) const S95: f64 = 1.6;
pub(super) const G_ROCK: u8 = 1;
pub(super) const G_SCREE: u8 = 2;
pub(super) const G_GRAVEL: u8 = 4;
pub(super) const G_FAN: u8 = 22;
pub(super) const G_ICE: u8 = 14;
pub(super) const G_ICEFALL: u8 = 15;
pub(super) const G_MORAINE: u8 = 16;
pub(super) const G_POLY: u8 = 21;
pub(super) const G_MARSH: u8 = 5;
pub(super) const G_SAND: u8 = 6;
pub(super) const G_BEACH: u8 = 18;
pub(super) const G_BOG: u8 = 20;
pub(super) const G_SALT: u8 = 10;
pub(super) const G_BAD: u8 = 9;
pub(super) const G_LAP: u8 = 23;
pub(super) const G_LAVA: u8 = 8;
pub(super) const G_ASH: u8 = 11;
pub(super) const G_SNOW: u8 = 7;
pub(super) const G_MUD: u8 = 24;
pub(super) const V_GRASS: u8 = 1;
pub(super) const V_STEPPE: u8 = 2;
pub(super) const V_TUNDRA: u8 = 3;
pub(super) const V_SCRUB: u8 = 4;
pub(super) const V_FOREST: u8 = 5;
pub(super) const V_RAIN: u8 = 6;
pub(super) const V_REEDS: u8 = 7;
pub(super) const V_HEATH: u8 = 8;
pub(super) const V_KRUMM: u8 = 9;
pub(super) const V_SWAMP: u8 = 10;
pub(super) const V_MANG: u8 = 11;
pub(super) const F_CONIFER: u8 = 1;
pub(super) const F_TROPICAL: u8 = 2;
pub(super) const F_THORN: u8 = 3;

const PI: f64 = std::f64::consts::PI;

/// Side of a cell, m.
const CELL_M: f64 = 20.0;

/// Drawing options (`drawCover` opts).
#[derive(Clone, Debug)]
pub struct Opts {
    /// metres per pixel
    pub mpp: f64,
    /// symbols fixed to the ground (`--symbols=ground`), else at their Atlas size in pixels
    pub ground_symbols: bool,
    /// fall heights written beside the lips (review renders)
    pub labels: bool,
    /// one thread (to check that the threads change nothing)
    pub serial: bool,
    /// the JavaScript's ways, for the parity check: edge noises anchored to the square's corner
    /// (so squares drawn apart do not join) and its order-dependent season cache
    pub js: bool,
    /// the big paper map's simplified symbols (1:100,000 hiking map): contours every 50 m,
    /// no single trees or ground symbols, light cliffs, sparse marsh marks, small fall marks
    pub paper: bool,
    /// no relief shading: the game lights this map with its own sun (user, 23 Dec)
    pub unlit: bool,
    /// the contours; the game draws its own, over everything else (user, 24 Dec)
    pub contours: bool,
    /// the masses only, for ground seen from afar: no single trees, stones or marks, no contours
    pub masses: bool,
    /// only where the forests are, white on black, along the edges the map draws
    pub woods: bool,
    /// only where the cliffs are, white on black (`D::faces`)
    pub cliffs: bool,
    /// the live map (testmap::draw): the ground without the colours of a day, its plants nor its
    /// stones, which the client adds (`Drawn::season`, `plants`)
    pub live: bool,
    /// only the list of the plants and stones to draw (`plants`)
    pub plants: bool,
}

/// A plant's symbol for the client: place in the square (0 to 65535 on its side, east then
/// south), row of its colour (`tint::leaves`), its delay's place in the row, form, and a draw of
/// its own (size, whether it flowers). A stone has its size (a hundredth of a symbol's) in place
/// of the delay.
pub const PLANT_BYTES: usize = 8;
pub(super) type Grown = Vec<u8>;
/// Forms of the symbols, as the client draws them (client/src/skymap.ts).
pub(super) const S_BROADLEAF: u8 = 0;
pub(super) const S_CONIFER: u8 = 1;
pub(super) const S_TROPICAL: u8 = 2;
pub(super) const S_THORN: u8 = 3;
pub(super) const S_LONE: u8 = 4;
pub(super) const S_SHRUB: u8 = 5;
pub(super) const S_TUSSOCK: u8 = 6;
pub(super) const S_STONE: u8 = 7;

/// The picture being drawn.
pub(super) struct Pic {
    pub px: usize,
    pub rgb: Vec<u8>,
    /// how much of each pixel the symbols hide (0 to 255), when asked for
    pub over: Option<Vec<u8>>,
}

impl Pic {
    /// A symbol lies over the ground of pixel `q`, `a` thick (0 to 1).
    #[inline]
    pub fn hide(&mut self, q: usize, a: f64) {
        if let Some(o) = &mut self.over {
            let left = (255.0 - f64::from(o[q])) * (1.0 - a.clamp(0.0, 1.0));
            o[q] = u8of(255.0 - left);
        }
    }
    #[inline]
    pub fn put(&mut self, x: f64, y: f64, col: Rgb, a: f64) {
        let (xr, yr) = (js::round(x), js::round(y));
        let n = self.px as f64;
        if xr < 0.0 || yr < 0.0 || xr >= n || yr >= n {
            return;
        }
        let q = (yr as usize * self.px + xr as usize) * 3;
        for t in 0..3 {
            let v = f64::from(self.rgb[q + t]);
            self.rgb[q + t] = u8of(v + (col[t] - v) * a);
        }
        self.hide(q / 3, a);
    }
    pub fn line(&mut self, ax: f64, ay: f64, bx: f64, by: f64, col: Rgb, a: f64) {
        let n = 1f64.max((js::hypot(bx - ax, by - ay) * 1.5).ceil());
        let mut s = 0.0;
        while s <= n {
            self.put(ax + (bx - ax) * s / n, ay + (by - ay) * s / n, col, a);
            s += 1.0;
        }
    }
    pub fn disc(&mut self, x: f64, y: f64, r: f64, col: Rgb, a0: f64) {
        let rc = r.ceil() as i64;
        let (xr, yr) = (js::round(x), js::round(y));
        for dy in -rc..=rc {
            for dx in -rc..=rc {
                let d = js::hypot(dx as f64 + (x - xr), dy as f64 + (y - yr));
                if d <= r + 0.3 {
                    self.put(
                        xr + dx as f64,
                        yr + dy as f64,
                        col,
                        (if d <= r - 0.3 { 1.0 } else { 0.6 }) * a0,
                    );
                }
            }
        }
    }
    pub fn ring(&mut self, x: f64, y: f64, r: f64, col: Rgb, a0: f64) {
        for a in 0..16 {
            let t = f64::from(a) / 16.0 * 6.283;
            self.put(x + r * js::cos(t), y + r * js::sin(t), col, a0);
        }
    }
    pub fn tri(&mut self, x: f64, y: f64, s: f64, col: Rgb, a: f64) {
        let mut t = 0.0;
        while t <= 1.0 {
            self.line(
                x - 1.7 * s * t,
                y - 2.2 * s + 3.5 * s * t,
                x + 1.7 * s * t,
                y - 2.2 * s + 3.5 * s * t,
                col,
                a,
            );
            t += 0.2;
        }
    }
}

/// Badland colour sets [clay, bed 1, bed 2, rill ink] by the cell's set (Atlas pals).
pub(super) fn badp(i: usize) -> Option<[Rgb; 4]> {
    let h = js::hex;
    match i {
        1 => Some([h("#EFD2BE"), h("#F4E6D6"), h("#E7B898"), h("#B9705A")]),
        2 => Some([h("#E6BFA4"), h("#D49A7C"), h("#EFD9C4"), h("#A35E48")]),
        3 => Some([h("#E4DDD2"), h("#D3C2AE"), h("#EAD3C6"), h("#8F8274")]),
        4 => Some([h("#EEE5D2"), h("#DCCAA9"), h("#F5EFE3"), h("#9A8B74")]),
        5 => Some([h("#EAD7B4"), h("#DDB98A"), h("#F1E6CF"), h("#9C7A52")]),
        7 => Some([h("#E6DED0"), h("#D3C2AE"), h("#EFE8DA"), h("#8F8274")]),
        _ => None,
    }
}

/// Everything the drawing reads, once built (the JavaScript's closures over `cv`).
pub(super) struct D<'a> {
    pub cv: &'a Cover,
    pub n: usize,
    pub px: usize,
    pub mpx: f64,
    pub count: f64,
    pub sc: f64,
    pub step_k: f64,
    pub scale: f64,
    pub km_px: f64,
    pub ssn: Option<&'a Season>,
    pub opts: Opts,
    pub gm: Option<Vec<u8>>,
    /// (cell numbers as u32: up to 4.29 billion cells, a 1,310 km world; i32 overflowed
    /// past 925 km)
    pub k: Vec<u32>,
    /// the density of the plants at each pixel, read smoothly between the cells of its kind
    /// (empty in the parity check and on the paper map: the cell's own)
    pub dens: Vec<u8>,
    pub h: Vec<f32>,
    pub land_of: Vec<u32>,
    pub medial: Vec<u8>,
    pub is: Option<Vec<f32>>,
    pub slb: Option<Vec<f32>>,
    pub wv: Vec<f32>,
    pub sd: Vec<f32>,
    pub bf: Option<Vec<f32>>,
    pub bc: Vec<f32>,
    pub bo: Vec<f32>,
    /// rows on all cores (off for the exact season cache, which depends on the order)
    pub par: bool,
    /// each cell's season delay before the place noise (empty without a calendar)
    pub dcell: Vec<f64>,
    /// cos and sin of the fixed angles of the seasonal (t·π/2 + 0.5) and ground (t·π/2 + 0.6)
    /// neighbour samples
    pub cs5: [(f64, f64); 5],
    pub cs4: [(f64, f64); 4],
    /// the square's corner in world pixels, for the edge noises (0 with `Opts::js`)
    pub ox: f64,
    pub oy: f64,
    /// the pixels from the points' corner to this square's corner (`Cover::sh`)
    pub pdx: f64,
    pub pdy: f64,
}

impl<'a> D<'a> {
    #[inline]
    pub fn cell0(&self, px: f64, py: f64) -> usize {
        let n1 = (self.n - 1) as f64;
        let j = (py / self.scale).floor().clamp(0.0, n1) as usize;
        let i = (px / self.scale).floor().clamp(0.0, n1) as usize;
        j * self.n + i
    }
    #[inline]
    pub fn cell_at(&self, px: f64, py: f64) -> usize {
        if self.k.is_empty() {
            return self.cell0(px, py);
        }
        let p1 = (self.px - 1) as f64;
        let y = js::round(py).clamp(0.0, p1) as usize;
        let x = js::round(px).clamp(0.0, p1) as usize;
        self.k[y * self.px + x] as usize
    }
    #[inline]
    pub fn hp(&self, x: f64, y: f64) -> f64 {
        let p1 = (self.px - 1) as f64;
        let yy = js::round(y).clamp(0.0, p1) as usize;
        let xx = js::round(x).clamp(0.0, p1) as usize;
        f64::from(self.h[yy * self.px + xx])
    }
    #[inline]
    pub fn is_water(&self, k: usize) -> bool {
        let w = self.cv.w[k];
        w == 3 || w == 4 || w == 2 || w == 7
    }
    #[inline]
    pub fn is_ice0(&self, k: usize) -> bool {
        let g = self.cv.g[k];
        g == G_ICE || g == G_ICEFALL
    }
    #[inline]
    pub fn is_ice(&self, k: usize) -> bool {
        self.is_ice0(k) || self.medial[k] == 1
    }
    #[inline]
    pub fn tongue(&self, k: usize) -> bool {
        self.cv.g[k] == G_MORAINE && self.cv.rub.as_ref().is_some_and(|r| r[k] == 254)
    }
    #[inline]
    pub fn lo(&self, k: usize) -> usize {
        self.land_of[k] as usize
    }
    #[inline]
    pub fn wet_part(&self, k0: usize) -> u8 {
        self.cv.wet.as_ref().map_or(0, |w| w[self.lo(k0)] & 3)
    }
    #[inline]
    pub fn wet_kind(&self, k0: usize) -> u8 {
        self.cv.wet.as_ref().map_or(0, |w| w[self.lo(k0)] >> 2)
    }
    #[inline]
    pub fn is_forest(&self, k0: usize) -> bool {
        let v = self.cv.v[self.lo(k0)];
        (v == V_FOREST || v == V_RAIN || v == V_KRUMM || v == V_SWAMP) && self.wet_part(k0) != 3
    }
    #[inline]
    pub fn swamp_t(&self, k0: usize) -> bool {
        let l = self.lo(k0);
        self.cv.v[l] == V_SWAMP && self.cv.f[l] == F_TROPICAL && self.wet_part(k0) != 3
    }
    /// a patch density, 0 to 1, smooth over about 120 m
    pub fn patch(&self, wx: f64, wy: f64, s: f64) -> f64 {
        let st = 0.12;
        let (fx, fy) = (wx / st, wy / st);
        let (i, j) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - i, fy - j);
        let v = |a: f64, b: f64| hash(a, b, s);
        let sm = |t: f64| t * t * (3.0 - 2.0 * t);
        let a = v(i, j) + (v(i + 1.0, j) - v(i, j)) * sm(tx);
        let b = v(i, j + 1.0) + (v(i + 1.0, j + 1.0) - v(i, j + 1.0)) * sm(tx);
        a + (b - a) * sm(ty)
    }
    pub fn bad_pal(&self, k: usize) -> [Rgb; 4] {
        let b = self.cv.bad.as_ref().map_or(0, |b| b[k]);
        let i = if b == 0 { 4 } else { b as usize };
        badp(i).or_else(|| badp(4)).unwrap_or([[0.0; 3]; 4])
    }
    /// World km from a pixel column (row): the JavaScript's way from the square's corner, or
    /// from the world pixel, the same in every square that holds it (so tiles join exactly).
    #[inline]
    pub fn wxp(&self, px: f64) -> f64 {
        if self.opts.js {
            self.cv.x0 + px * self.km_px
        } else {
            (px + self.ox) * self.km_px
        }
    }
    #[inline]
    pub fn wyp(&self, py: f64) -> f64 {
        if self.opts.js {
            self.cv.y0 + py * self.km_px
        } else {
            (py + self.oy) * self.km_px
        }
    }
    /// The pixel column (row) of a point of the cover (km from the points' corner): a whole
    /// number of pixels taken off, exact, so every tile puts it on the same pixel.
    #[inline]
    pub fn ptx(&self, x: f64) -> f64 {
        x / self.km_px - self.pdx
    }
    #[inline]
    pub fn pty(&self, y: f64) -> f64 {
        y / self.km_px - self.pdy
    }
    /// The pixel column (row) of a world km.
    #[inline]
    pub fn pxw(&self, wx: f64) -> f64 {
        if self.opts.js {
            (wx - self.cv.x0) / self.km_px
        } else {
            wx / self.km_px - self.ox
        }
    }
    #[inline]
    pub fn pyw(&self, wy: f64) -> f64 {
        if self.opts.js {
            (wy - self.cv.y0) / self.km_px
        } else {
            wy / self.km_px - self.oy
        }
    }
    pub fn bad_pal_at(&self, k: usize, wx: f64, wy: f64) -> [Rgb; 4] {
        let jx = 0.04 * (fbm(wx / 0.12, wy / 0.12, 186.0, 3) - 0.5) * 2.0
            + 0.012 * (fbm(wx / 0.03, wy / 0.03, 188.0, 2) - 0.5) * 2.0;
        let jy = 0.04 * (fbm(wx / 0.12, wy / 0.12, 187.0, 3) - 0.5) * 2.0
            + 0.012 * (fbm(wx / 0.03, wy / 0.03, 189.0, 2) - 0.5) * 2.0;
        let n = self.n as f64;
        let (i, j) = if self.opts.js {
            (
                ((wx + jx - self.cv.x0) / self.count * n).floor(),
                ((wy + jy - self.cv.y0) / self.count * n).floor(),
            )
        } else {
            (
                (self.pxw(wx + jx) / self.scale).floor(),
                (self.pyw(wy + jy) / self.scale).floor(),
            )
        };
        if i < 0.0 || j < 0.0 || i >= n || j >= n {
            return self.bad_pal(k);
        }
        let k2 = self.lo(j as usize * self.n + i as usize);
        if self.cv.g[k2] == G_BAD {
            self.bad_pal(k2)
        } else {
            self.bad_pal(k)
        }
    }
    pub fn bad_u(&self, px: f64, py: f64) -> Option<f64> {
        let bu = self.cv.bu.as_ref()?;
        let n = self.n;
        let n2 = (n - 2) as f64;
        let (fx, fy) = (px / self.scale - 0.5, py / self.scale - 0.5);
        let i = fx.floor().clamp(0.0, n2);
        let j = fy.floor().clamp(0.0, n2);
        let (tx, ty) = ((fx - i).clamp(0.0, 1.0), (fy - j).clamp(0.0, 1.0));
        let (i, j) = (i as usize, j as usize);
        let a = f64::from(bu[j * n + i]);
        let b = f64::from(bu[j * n + i + 1]);
        let c2 = f64::from(bu[(j + 1) * n + i]);
        let d = f64::from(bu[(j + 1) * n + i + 1]);
        if a < -1e5
            || b < -1e5
            || c2 < -1e5
            || d < -1e5
            || (a - d).abs() > 3.0
            || (b - c2).abs() > 3.0
        {
            return None;
        }
        Some((a * (1.0 - tx) + b * tx) * (1.0 - ty) + (c2 * (1.0 - tx) + d * tx) * ty)
    }
    pub fn geo_at(&self, wx: f64, wy: f64) -> u8 {
        let Some(gm) = &self.gm else { return 0 };
        let px = js::round(self.pxw(wx));
        let py = js::round(self.pyw(wy));
        let p = self.px as f64;
        if px >= 0.0 && py >= 0.0 && px < p && py < p {
            gm[py as usize * self.px + px as usize]
        } else {
            0
        }
    }
    /// The ground colour of a cell at a world point.
    pub fn base(&self, k0: usize, wx: f64, wy: f64) -> Rgb {
        self.base_of(k0, wx, wy, self.cv.vd[self.lo(k0)])
    }
    /// The same with the density of the plants there.
    fn base_of(&self, k0: usize, wx: f64, wy: f64, dens: u8) -> Rgb {
        const GEOC: [Rgb; 6] = [
            [0.0; 3],
            [222.0, 205.0, 160.0],
            [238.0, 226.0, 200.0],
            [240.0, 236.0, 224.0],
            [226.0, 214.0, 140.0],
            [205.0, 150.0, 95.0],
        ];
        let gt = self.geo_at(wx, wy);
        if gt != 0 {
            return GEOC[gt as usize];
        }
        let cv = self.cv;
        let k = self.lo(k0);
        let (g, v, d) = (cv.g[k], cv.v[k], f64::from(dens) / 255.0);
        let (wp, wk) = (self.wet_part(k0), self.wet_kind(k0));
        if wp == 3 {
            return if wk == 2 {
                [201.0, 215.0, 176.0]
            } else {
                [188.0, 211.0, 162.0]
            };
        }
        if wp == 2 && wk == 7 {
            return c::STEPPE_LIGHT;
        }
        if wp == 2 {
            return [237.0, 240.0, 234.0];
        }
        if wp == 1 {
            return if wk == 2 {
                [230.0, 228.0, 204.0]
            } else if wk == 1 {
                [220.0, 230.0, 210.0]
            } else {
                [214.0, 229.0, 204.0]
            };
        }
        if v == V_SWAMP && cv.f[k] == F_TROPICAL {
            return c::RAIN;
        }
        if v == V_FOREST || v == V_KRUMM || v == V_SWAMP {
            let dd = if v == V_KRUMM { d.min(0.3) } else { d };
            return if dd > 0.64 {
                c::FOREST_DENSE
            } else if dd < 0.34 {
                c::FOREST_OPEN
            } else {
                c::FOREST
            };
        }
        if v == V_MANG {
            return [169.0, 203.0, 166.0];
        }
        if g == 0 && v == 0 {
            return [227.0, 215.0, 190.0];
        }
        if g == G_MUD {
            return [220.0, 213.0, 195.0];
        }
        if v == V_RAIN {
            return if fbm(wx / 0.4, wy / 0.4, 18.0, 3) > 0.55 {
                c::RAIN_DEEP
            } else {
                c::RAIN
            };
        }
        if cv.f[k] == F_THORN && cv.t[k] > 38 && (v == V_STEPPE || v == V_GRASS || v == V_SCRUB) {
            return [223.0, 226.0, 178.0];
        }
        if v == V_STEPPE {
            if fbm(wx / 0.45, wy / 0.45, 110.0, 3) > 0.56 {
                return c::STEPPE_DARK;
            }
            if fbm(wx / 0.35, wy / 0.35, 111.0, 3) < 0.4 {
                return c::STEPPE_LIGHT;
            }
            return c::STEPPE;
        }
        if v == V_SCRUB {
            return c::SCRUB;
        }
        if v == V_TUNDRA {
            return c::TUNDRA;
        }
        if v == V_HEATH {
            return c::BOG;
        }
        if v == V_REEDS || g == G_MARSH {
            return c::MARSH;
        }
        if g == G_BOG {
            return c::BOG;
        }
        if v == V_GRASS {
            return c::MEADOW;
        }
        if g == G_SALT {
            return c::SALT;
        }
        if g == G_BAD {
            return self.bad_pal_at(k, wx, wy)[0];
        }
        if g == G_SAND || g == G_BEACH {
            return c::SAND;
        }
        if g == G_SNOW {
            return [246.0, 249.0, 251.0];
        }
        if g == G_LAP {
            return c::ROCK;
        }
        if g == G_LAVA {
            return [201.0, 193.0, 186.0];
        }
        if g == G_ASH {
            return [214.0, 211.0, 203.0];
        }
        if g == G_SCREE && cv.rub.as_ref().is_some_and(|r| r[k] != 0) {
            return [228.0, 220.0, 206.0];
        }
        if g == G_ROCK || g == G_SCREE {
            return if cv.a[k] > 64 { c::ROCK_HI } else { c::ROCK };
        }
        if g == G_GRAVEL {
            return c::GRAVEL;
        }
        if g == G_FAN {
            return c::FAN;
        }
        if g == G_ICE || g == G_ICEFALL {
            return c::ICE;
        }
        if g == G_MORAINE {
            return if self.medial[k] != 0 {
                c::ICE
            } else {
                c::MORAINE
            };
        }
        c::PAPER
    }
    /// The delay of a place, days: its warmth, its facing, and a noise.
    pub fn delay_at(&self, k: usize, wx: f64, wy: f64) -> f64 {
        if self.dcell.is_empty() {
            return 0.0;
        }
        self.dcell[k] + self.place(wx, wy)
    }
    /// The place part of the season delay.
    #[inline]
    pub fn place(&self, wx: f64, wy: f64) -> f64 {
        self.ssn.map_or(0.0, |ssn| {
            ssn.rule.days_place * (fbm(wx / 0.25, wy / 0.25, 171.0, 3) - 0.5)
        })
    }
    /// The cell whose plants colour a pixel, and how late they are (`tint::late`). The patches of a
    /// season have hard edges, frayed by a noise and never blended (user, 26 Dec): the cell is
    /// read a little beside the pixel, and the delay goes by steps.
    fn season_cell(&self, k: usize, px: f64, py: f64) -> (usize, u8) {
        let sc = self.scale;
        let f = |s: f64| {
            let at = |d: f64| ((px + self.ox) / (sc * d), (py + self.oy) / (sc * d));
            let ((ax, ay), (bx, by)) = (at(1.4), at(0.4));
            ((vnoise(ax, ay, s) - 0.5) * 2.0 + (vnoise(bx, by, s + 7.0) - 0.5) * 0.7) * sc
        };
        let k = self.lo(k);
        let k2 = self.lo(self.cell0(px + f(172.0), py + f(173.0)));
        let (ssn, cv) = (self.ssn.expect("a season"), self.cv);
        let of = |c: usize| super::tint::what(cv, ssn, c);
        // (the edges of the forests and the meadows are the map's own)
        let k2 = if of(k2).0 == of(k).0 { k2 } else { k };
        let (wx, wy) = (self.wxp(px), self.wyp(py));
        (k2, super::tint::late(self.delay_at(k2, wx, wy)))
    }

    /// What the client colours a pixel by (`Drawn::season`).
    fn season_of(&self, k: usize, px: f64, py: f64) -> [u8; 2] {
        let (Some(ssn), false) = (self.ssn, self.is_water(k) || self.is_ice(k)) else {
            return [0; 2];
        };
        if self.cv.stand.is_none() || self.cv.temp.is_none() {
            return [0; 2];
        }
        let (k2, late) = self.season_cell(k, px, py);
        let kind = super::tint::kind(ssn, super::tint::what(self.cv, ssn, k2));
        [kind, if kind == 0 { 0 } else { late }]
    }

    fn seasonal(&self, col: Rgb, k: usize, px: f64, py: f64, wx: f64, wy: f64) -> Rgb {
        let Some(ssn) = self.ssn else { return col };
        if self.opts.live {
            return col; // (the client's: `season_of`)
        }
        let cv = self.cv;
        let (Some(stand), Some(temp)) = (cv.stand.as_ref(), cv.temp.as_ref()) else {
            return col;
        };
        if !self.opts.js {
            // each patch in one tone, up to a hard edge (user, 26 Dec)
            let (k2, late) = self.season_cell(k, px, py);
            let what = super::tint::what(cv, ssn, k2);
            let (add, kept) = super::tint::tone(ssn, what, super::tint::days(late));
            return [0, 1, 2].map(|q| (col[q] * kept + add[q]).clamp(0.0, 255.0));
        }
        let mut d = [0.0; 3];
        let sc = self.scale;
        let f = |s: f64| {
            (vnoise((px + self.ox) / (sc * 1.4), (py + self.oy) / (sc * 1.4), s) - 0.5) * 2.0 * sc
        };
        let mut pl: Option<f64> = None;
        let mut delay = |k2: usize| self.dcell[k2] + *pl.get_or_insert_with(|| self.place(wx, wy));
        if self.is_forest(k) && cv.v[k] != V_MANG {
            let mut n = 0.0;
            for t in 0..5 {
                let r = if t != 0 { sc * 1.7 } else { 0.0 };
                let (ca, sa) = self.cs5[t];
                let k2 = self.lo(self.cell0(px + r * ca + f(172.0), py + r * sa + f(173.0)));
                if stand[k2] == 0 || !self.is_forest(k2) {
                    continue;
                }
                let u = ssn.under(stand[k2], delay(k2));
                for q in 0..3 {
                    d[q] += u[q];
                }
                n += 1.0;
            }
            if n == 0.0 {
                return col;
            }
            return [
                (col[0] + d[0] / n).clamp(0.0, 255.0),
                (col[1] + d[1] / n).clamp(0.0, 255.0),
                (col[2] + d[2] / n).clamp(0.0, 255.0),
            ];
        }
        if cv.v[k] == V_GRASS && f64::from(temp[k]) / 4.0 - 30.0 < ssn.rule.grass_warmth_max {
            let g = ssn.grass(delay(k));
            let s = ssn.rule.share_grass;
            return [
                (col[0] + s * g[0]).clamp(0.0, 255.0),
                (col[1] + s * g[1]).clamp(0.0, 255.0),
                (col[2] + s * g[2]).clamp(0.0, 255.0),
            ];
        }
        if let Some(shrub) = cv.shrub.as_ref().filter(|s| s[k] != 0) {
            let mut n = 0.0;
            for t in 0..5 {
                let r = if t != 0 { sc * 1.7 } else { 0.0 };
                let (ca, sa) = self.cs5[t];
                let k2 = self.lo(self.cell0(px + r * ca + f(176.0), py + r * sa + f(177.0)));
                if shrub[k2] == 0 {
                    continue;
                }
                let late = delay(k2);
                let u = ssn.scrub(shrub[k2], late);
                let g = if cv.v[k2] != V_SCRUB
                    && f64::from(temp[k2]) / 4.0 - 30.0 < ssn.rule.grass_warmth_max
                {
                    ssn.grass(late)
                } else {
                    [0.0; 3]
                };
                for q in 0..3 {
                    let b = col[q] + g[q] * ssn.rule.share_tussock;
                    d[q] += b + (u.0[q] - b) * u.1;
                }
                n += 1.0;
            }
            if n != 0.0 {
                return [
                    (d[0] / n).clamp(0.0, 255.0),
                    (d[1] / n).clamp(0.0, 255.0),
                    (d[2] / n).clamp(0.0, 255.0),
                ];
            }
        }
        col
    }
    /// A cell grid read smoothly between cells.
    #[inline]
    pub fn cell_bil(&self, px: f64, py: f64, f: impl Fn(usize) -> f64) -> f64 {
        let n = self.n;
        let n1 = (n - 1) as f64;
        let (fx, fy) = (px / self.scale - 0.5, py / self.scale - 0.5);
        let (i, j) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - i, fy - j);
        let v = |a: f64, b: f64| f(b.clamp(0.0, n1) as usize * n + a.clamp(0.0, n1) as usize);
        (v(i, j) * (1.0 - tx) + v(i + 1.0, j) * tx) * (1.0 - ty)
            + (v(i, j + 1.0) * (1.0 - tx) + v(i + 1.0, j + 1.0) * tx) * ty
    }
    pub fn slip_at(&self, px: f64, py: f64) -> f64 {
        let s = self.slb.as_ref().expect("dunes");
        self.cell_bil(px, py, |k| f64::from(s[k]))
    }
    pub fn dune_at(&self, px: f64, py: f64) -> f64 {
        let du = self.cv.du.as_ref().expect("dunes");
        self.cell_bil(px, py, |k| f64::from(du[k]))
    }
    pub fn barch_at(&self, px: f64, py: f64) -> f64 {
        let (du, sl) = (
            self.cv.du.as_ref().expect("dunes"),
            self.cv.sl.as_ref().expect("dunes"),
        );
        self.cell_bil(px, py, |k| {
            if (sl[k] >> 1) == 6 {
                f64::from(du[k])
            } else {
                0.0
            }
        })
    }
    #[inline]
    fn kind(&self, k: usize) -> i32 {
        // (a kind may still hold differences the ground colour shows: see `part`)
        if self.is_water(k) {
            -1
        } else if self.is_ice(k) {
            -2
        } else {
            let l = self.lo(k);
            i32::from(self.cv.g[l]) * 64 + i32::from(self.cv.v[l])
        }
    }
    /// What the ground colour tells apart inside a kind (`base`): the part of a wetland, thorn
    /// country, high rock, coarse rubble.
    #[inline]
    fn part(&self, k: usize) -> u32 {
        let cv = self.cv;
        let l = self.lo(k);
        let (g, v) = (cv.g[l], cv.v[l]);
        let wet = cv.wet.as_ref().map_or(0, |w| u32::from(w[l]));
        let thorn =
            cv.f[l] == F_THORN && cv.t[l] > 38 && (v == V_STEPPE || v == V_GRASS || v == V_SCRUB);
        let high = (g == G_ROCK || g == G_SCREE) && cv.a[l] > 64;
        let rubble = g == G_SCREE && cv.rub.as_ref().is_some_and(|r| r[l] != 0);
        let tropical = v == V_SWAMP && cv.f[l] == F_TROPICAL;
        wet | u32::from(thorn) << 8
            | u32::from(high) << 9
            | u32::from(rubble) << 10
            | u32::from(tropical) << 11
    }
}

/// Catmull-Rom weights.
#[inline]
fn cr_w(t: f64) -> [f64; 4] {
    [
        (-t * t * t + 2.0 * t * t - t) / 2.0,
        (3.0 * t * t * t - 5.0 * t * t + 2.0) / 2.0,
        (-3.0 * t * t * t + 4.0 * t * t + t) / 2.0,
        (t * t * t - t * t) / 2.0,
    ]
}

/// Cubic B-spline weights.
#[inline]
pub(super) fn bs_w(t: f64) -> [f64; 4] {
    let a = 1.0 - t;
    [
        a * a * a / 6.0,
        (3.0 * t * t * t - 6.0 * t * t + 4.0) / 6.0,
        (-3.0 * t * t * t + 3.0 * t * t + 3.0 * t + 1.0) / 6.0,
        t * t * t / 6.0,
    ]
}

/// Draws a square of `count` km whose cover is `cv`: the picture (RGB) and its side in pixels.
pub fn draw(cv: &mut Cover, count: f64, opts: &Opts, ssn: Option<&Season>) -> (Vec<u8>, usize) {
    let d = picture(cv, count, opts, ssn, false, false);
    (d.rgb, d.px)
}

/// The share of each cell that the map draws as a cliff, 0 to 255.
pub fn cliffs(cv: &Cover) -> Vec<u8> {
    /// Pixels of a cell's side.
    const SIDE: usize = 5;
    let n = cv.n;
    let o = Opts {
        mpp: CELL_M / SIDE as f64,
        ground_symbols: true,
        labels: false,
        serial: false,
        js: false,
        paper: false,
        unlit: true,
        contours: false,
        masses: false,
        woods: false,
        cliffs: true,
        live: false,
        plants: false,
    };
    let (rgb, px) = draw(&mut cv.crop(0, 0, n), n as f64 * CELL_M / 1000.0, &o, None);
    let mut count = vec![0usize; n * n];
    for (q, p) in rgb.as_chunks::<3>().0.iter().enumerate() {
        count[q / px / SIDE * n + q % px / SIDE] += usize::from(p[0] > 0);
    }
    let all = SIDE * SIDE;
    count.iter().map(|c| (c * 255 / all) as u8).collect()
}

/// A square drawn: the picture (RGB), how much of each pixel its symbols hide (0 to 255: trees,
/// stones, cliff marks, streams), so lines drawn later pass behind them, and its side in pixels.
pub struct Drawn {
    pub rgb: Vec<u8>,
    pub over: Vec<u8>,
    pub px: usize,
    /// the same ground as `Opts::masses` draws it (picture and hidden share), when asked for
    pub bare: Option<(Vec<u8>, Vec<u8>)>,
    /// with `Opts::live`: for each pixel the kind of its plants (`tint::kind`; 0 where the colour
    /// never changes) and how late they are (`tint::late`)
    pub season: Vec<[u8; 2]>,
    /// with `Opts::plants`: the symbols of the plants, `PLANT_BYTES` each
    pub plants: Vec<u8>,
}

/// The symbols of the plants and stones of a square, for the client to draw on any day.
pub fn plants(cv: &mut Cover, count: f64, mpp: f64, ssn: &Season) -> Vec<u8> {
    let o = Opts {
        mpp,
        ground_symbols: true,
        labels: false,
        serial: false,
        js: false,
        paper: false,
        unlit: true,
        contours: false,
        masses: false,
        woods: false,
        cliffs: false,
        live: true,
        plants: true,
    };
    picture(cv, count, &o, Some(ssn), false, false).plants
}

/// `draw`, with what its symbols hide; `bare`: the ground without its symbols too.
pub fn draw_over(
    cv: &mut Cover,
    count: f64,
    opts: &Opts,
    ssn: Option<&Season>,
    bare: bool,
) -> Drawn {
    picture(cv, count, opts, ssn, true, bare)
}

fn picture(
    cv: &mut Cover,
    count: f64,
    opts: &Opts,
    ssn: Option<&Season>,
    symbols: bool,
    bare: bool,
) -> Drawn {
    let n = cv.n;
    let mpx = opts.mpp;
    let px = js::round(count * 1000.0 / mpx) as usize;
    let (sc, step_k) = if opts.ground_symbols {
        (5.0 / mpx, 1.0)
    } else {
        (1.0, mpx / 5.0)
    };
    let scale = px as f64 / n as f64;
    // (outside the parity check, the exact pixel size: the same in every square)
    let km_px = if opts.js {
        count / px as f64
    } else {
        mpx / 1000.0
    };
    let (gox, goy) = (
        js::round(cv.x0 * 1000.0 / mpx),
        js::round(cv.y0 * 1000.0 / mpx),
    );
    let wxy = |x: f64, y: f64| {
        if opts.js {
            (cv.x0 + x * km_px, cv.y0 + y * km_px)
        } else {
            ((x + gox) * km_px, (y + goy) * km_px)
        }
    };
    let mut tk = super::Tick::new();
    let par = !opts.serial && !ssn.is_some_and(|s| s.exact);
    // geothermal fields: the field's cells blurred into one ground, cut by a noise
    let mut gm: Option<Vec<u8>> = None;
    if let Some(geo) = cv.geo.as_ref().filter(|g| g.iter().any(|&t| t != 0)) {
        let r = 2i64;
        let mut ff = vec![0f32; n * n];
        let mut tt = vec![0u8; n * n];
        for j in 0..n {
            for i in 0..n {
                let (mut s2, mut n2, mut t) = (0.0, 0.0, 0u8);
                for b in -r..=r {
                    for a in -r..=r {
                        let (ii, jj) = (i as i64 + a, j as i64 + b);
                        if ii < 0 || jj < 0 || ii >= n as i64 || jj >= n as i64 {
                            continue;
                        }
                        let w = 1.0 - js::hypot(a as f64, b as f64) / (r as f64 + 1.0);
                        if w <= 0.0 {
                            continue;
                        }
                        let g = geo[jj as usize * n + ii as usize];
                        s2 += w * if g != 0 { 1.0 } else { 0.0 };
                        n2 += w;
                        if g != 0 {
                            t = t.max(g);
                        }
                    }
                }
                ff[j * n + i] = (s2 / n2) as f32;
                tt[j * n + i] = t;
            }
        }
        let n2f = (n - 2) as f64;
        let g2 = super::rows(px, par, |py| {
            let mut row = vec![0u8; px];
            for pxx in 0..px {
                let (fx, fy) = (pxx as f64 / scale - 0.5, py as f64 / scale - 0.5);
                let i = fx.floor().clamp(0.0, n2f) as usize;
                let j = fy.floor().clamp(0.0, n2f) as usize;
                let tx = (fx - i as f64).clamp(0.0, 1.0);
                let ty = (fy - j as f64).clamp(0.0, 1.0);
                let f = |q: usize| f64::from(ff[q]);
                let v = (f(j * n + i) * (1.0 - tx) + f(j * n + i + 1) * tx) * (1.0 - ty)
                    + (f((j + 1) * n + i) * (1.0 - tx) + f((j + 1) * n + i + 1) * tx) * ty;
                if v < 0.12 {
                    continue;
                }
                let (wx, wy) = wxy(pxx as f64, py as f64);
                if v > 0.32 + 0.3 * (fbm(wx / 0.06, wy / 0.06, 3550.0, 3) - 0.5) {
                    let a = tt[js::round(fy) as usize * n + js::round(fx) as usize];
                    let b = tt[j * n + i];
                    row[pxx] = if a != 0 {
                        a
                    } else if b != 0 {
                        b
                    } else {
                        1
                    };
                }
            }
            row
        });
        for k in 0..n * n {
            if ff[k] > 0.3 {
                cv.t[k] = 0;
                cv.v[k] = 0;
                cv.vd[k] = 0;
                if let Some(s) = cv.shrub.as_mut() {
                    s[k] = 0;
                }
            }
        }
        gm = Some(g2);
    }
    tk.at("geothermal");
    let cv: &Cover = cv;
    // heights per pixel: a cubic B-spline through the cells
    let h = {
        let n1 = (n - 1) as i64;
        let at =
            |i: i64, j: i64| f64::from(cv.e[j.clamp(0, n1) as usize * n + i.clamp(0, n1) as usize]);
        super::rows(px, par, |py| {
            let fy = py as f64 / scale - 0.5;
            let j = fy.floor();
            let wy = bs_w(fy - j);
            let j = j as i64;
            (0..px)
                .map(|pxx| {
                    let fx = pxx as f64 / scale - 0.5;
                    let i = fx.floor();
                    let wx = bs_w(fx - i);
                    let i = i as i64;
                    let mut v = 0.0;
                    for b in 0..4 {
                        for a in 0..4 {
                            v += wy[b] * wx[a] * at(i - 1 + a as i64, j - 1 + b as i64);
                        }
                    }
                    v as f32
                })
                .collect()
        })
    };
    tk.at("heights");
    // medial moraines: rubble cells with ice on both sides
    let is_ice0 = |k: usize| cv.g[k] == G_ICE || cv.g[k] == G_ICEFALL;
    let mut medial = vec![0u8; n * n];
    for k in 0..n * n {
        if cv.g[k] != G_MORAINE {
            continue;
        }
        let (i, j) = ((k % n) as i64, (k / n) as i64);
        let ice = |a: i64, b: i64| {
            a >= 0 && b >= 0 && a < n as i64 && b < n as i64 && is_ice0(b as usize * n + a as usize)
        };
        for (dx, dy) in [(1, 0), (0, 1), (1, 1), (1, -1)] {
            if (ice(i + dx, j + dy) || ice(i + 2 * dx, j + 2 * dy))
                && (ice(i - dx, j - dy) || ice(i - 2 * dx, j - 2 * dy))
            {
                medial[k] = 1;
                break;
            }
        }
    }
    for (k, m) in medial.iter_mut().enumerate() {
        if cv.g[k] == G_MORAINE && cv.rub.as_ref().is_some_and(|r| r[k] == 254) {
            *m = 0;
        }
    }
    // stream and seasonal bed cells take the cover of the dry land beside them
    let mut land_of = vec![0u32; n * n];
    for k in 0..n * n {
        land_of[k] = k as u32;
        let w = cv.w[k];
        if w != 1 && w != 2 && w != 5 && w != 6 {
            continue;
        }
        if w == 5 && cv.g[k] == G_SAND {
            continue;
        }
        let (i, j) = ((k % n) as i64, (k / n) as i64);
        'search: for r in 1..=4i64 {
            for dj in -r..=r {
                for di in -r..=r {
                    let (a, b) = (i + di, j + dj);
                    if a < 0
                        || b < 0
                        || a >= n as i64
                        || b >= n as i64
                        || cv.w[b as usize * n + a as usize] != 0
                    {
                        continue;
                    }
                    land_of[k] = (b as usize * n + a as usize) as u32;
                    break 'search;
                }
            }
        }
    }
    tk.at("cells");
    let mut d = D {
        cv,
        n,
        px,
        mpx,
        count,
        sc,
        step_k,
        scale,
        km_px,
        ssn,
        opts: opts.clone(),
        gm,
        k: Vec::new(),
        dens: Vec::new(),
        h,
        land_of,
        medial,
        is: None,
        slb: None,
        wv: vec![0f32; px * px],
        sd: vec![0f32; px * px],
        bf: None,
        bc: Vec::new(),
        bo: Vec::new(),
        par,
        pdx: cv.sh.0 as f64 * scale,
        pdy: cv.sh.1 as f64 * scale,
        ox: if opts.js { 0.0 } else { gox },
        oy: if opts.js { 0.0 } else { goy },
        dcell: Vec::new(),
        cs5: std::array::from_fn(|t| {
            let an = t as f64 * PI / 2.0 + 0.5;
            (js::cos(an), js::sin(an))
        }),
        cs4: std::array::from_fn(|t| {
            let an = t as f64 * PI / 2.0 + 0.6;
            (js::cos(an), js::sin(an))
        }),
    };
    if let (Some(ssn), Some(temp)) = (ssn, cv.temp.as_ref()) {
        d.dcell = (0..n * n).map(|k| cv.delay_of(ssn, temp, k)).collect();
    }
    // dunes: the slip mask blurred by one cell
    if let (Some(_), Some(sl)) = (&cv.du, &cv.sl) {
        let mut slb = vec![0f32; n * n];
        for j in 0..n as i64 {
            for i in 0..n as i64 {
                let (mut t, mut c) = (0.0, 0.0);
                for dj in -1..=1 {
                    for di in -1..=1 {
                        let (a, b) = (i + di, j + dj);
                        if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                            continue;
                        }
                        t += f64::from(sl[b as usize * n + a as usize] & 1);
                        c += 1.0;
                    }
                }
                slb[j as usize * n + i as usize] = (t / c) as f32;
            }
        }
        d.slb = Some(slb);
    }
    // the share of ice around each cell (about 40 m)
    if (0..n * n).any(|k| d.is_ice(k)) {
        let mut is = vec![0f32; n * n];
        for j in 0..n as i64 {
            for i in 0..n as i64 {
                let (mut s, mut w) = (0.0, 0.0);
                for dj in -2..=2i64 {
                    for di in -2..=2i64 {
                        let (a, b) = (i + di, j + dj);
                        let g = js::exp(-((di * di + dj * dj) as f64) / 2.5);
                        if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                            continue;
                        }
                        w += g;
                        if d.is_ice(b as usize * n + a as usize) {
                            s += g;
                        }
                    }
                }
                is[j as usize * n + i as usize] = (s / w) as f32;
            }
        }
        d.is = Some(is);
    }
    tk.at("dunes, ice share");
    // the smooth cell choice
    {
        let (ox, oy) = (d.ox, d.oy);
        let fray = |x: f64, y: f64, s: f64| {
            (vnoise((x + ox) / (scale * 0.8), (y + oy) / (scale * 0.8), s) - 0.5) * scale * 0.6
        };
        // a slower bend, about 60 m long, for the edges between two kinds of land
        let bend = |x: f64, y: f64, s: f64| {
            (vnoise((x + ox) / (scale * 3.0), (y + oy) / (scale * 3.0), s) - 0.5) * scale * 1.3
        };
        let n1 = (n - 1) as i64;
        let d0 = &d;
        // (the parity check keeps the JavaScript's way; at 20 m a pixel nothing would show)
        let even = !opts.js && !opts.paper;
        let both = super::rows(px, par, |py| {
            let d = d0;
            // the 16 cells around: number, kind, smooth weight
            let mut near = [(0u32, 0i32, 0f64); 16];
            let (mut ks, mut kw, mut kc, mut kb) = ([0i32; 16], [0f64; 16], [0u32; 16], [0f64; 16]);
            let mut row = Vec::with_capacity(px);
            for pxx in 0..px {
                let (fpx, fpy) = (pxx as f64, py as f64);
                let (sx, sy) = (fpx + fray(fpx, fpy, 3.0), fpy + fray(fpx, fpy, 4.0));
                let (mut nk, mut wat, mut bw, mut bk) = (0usize, 0f64, -1e9, -1i64);
                // the shores first, then the land, read at a bent place away from the water
                for land in [false, true] {
                    if land && !even {
                        break;
                    }
                    let (mut x, mut y) = (sx, sy);
                    if land {
                        let away = (1.0 - 2.0 * wat).clamp(0.0, 1.0);
                        x += away * bend(fpx, fpy, 5.0);
                        y += away * bend(fpx, fpy, 6.0);
                    }
                    let (fx, fy) = (x / scale - 0.5, y / scale - 0.5);
                    let (i, j) = (fx.floor(), fy.floor());
                    let (wx4, wy4) = (cr_w(fx - i), cr_w(fy - j));
                    let (bx4, by4) = (bs_w(fx - i), bs_w(fy - j));
                    let (i, j) = (i as i64, j as i64);
                    for b in 0..4 {
                        for a in 0..4 {
                            let c0r = (j - 1 + b as i64).clamp(0, n1) as usize * n
                                + (i - 1 + a as i64).clamp(0, n1) as usize;
                            let c0 = if cv.w[c0r] == 2 {
                                d.land_of[c0r] as usize
                            } else {
                                c0r
                            };
                            let mut w = wy4[b] * wx4[a];
                            let kd = d.kind(c0);
                            if kd == -1 && !land {
                                wat += w;
                                if w > bw {
                                    bw = w;
                                    bk = c0 as i64;
                                }
                            }
                            if even {
                                if !land {
                                    continue;
                                }
                                let soft = by4[b] * bx4[a];
                                near[b * 4 + a] = (c0 as u32, kd, soft);
                                // half the rounder weights: corners turn, a patch of one cell
                                // stays
                                w = (w + soft) / 2.0;
                            }
                            let mut t = 0;
                            while t < nk && ks[t] != kd {
                                t += 1;
                            }
                            if t == nk {
                                ks[t] = kd;
                                kw[t] = 0.0;
                                kb[t] = -1e9;
                                nk += 1;
                            }
                            kw[t] += w;
                            if w > kb[t] {
                                kb[t] = w;
                                kc[t] = c0 as u32;
                            }
                        }
                    }
                    if wat >= 0.5 && bk >= 0 {
                        break;
                    }
                }
                if wat >= 0.5 && bk >= 0 {
                    row.push(((bk as u32, 0), wat as f32));
                    continue;
                }
                let mut isv = if let Some(is) = &d.is {
                    d.cell_bil(fpx, fpy, |k| f64::from(is[k]))
                } else {
                    0.0
                };
                if isv > 0.02 && isv < 0.98 {
                    let (gx, gy) = (d.wxp(fpx) * 1000.0, d.wyp(fpy) * 1000.0);
                    isv += 1.1 * (fbm(gx / 80.0, gy / 80.0, 2911.0, 4) - 0.5)
                        + 0.5 * (vnoise(gx / 14.0, gy / 14.0, 2912.0) - 0.5);
                }
                let (mut best, mut bv) = (-1i64, -1e9);
                for t in 0..nk {
                    let bonus = if ks[t] == -2 { 10.0 } else { 0.0 };
                    if ks[t] != -1
                        && (d.is.is_none() || ks[t] != -2 || isv >= 0.5)
                        && kw[t] + bonus > bv
                    {
                        bv = kw[t] + bonus;
                        best = t as i64;
                    }
                }
                let mut k = if best >= 0 {
                    kc[best as usize]
                } else {
                    d.cell0(fpx, fpy) as u32
                };
                let mut dens = cv.vd[d.lo(k as usize)];
                if even && best >= 0 && ks[best as usize] >= 0 {
                    // inside the kind: its strongest part, and the density between its cells,
                    // so neither follows the 20 m cells (user, 24 Dec)
                    let kd = ks[best as usize];
                    let (mut np, mut sum, mut all) = (0usize, 0.0, 0.0);
                    let mut parts = [(0u32, 0f64, 0f64, 0u32); 16];
                    for &(c0, kd0, w) in &near {
                        if kd0 != kd {
                            continue;
                        }
                        sum += w * f64::from(cv.vd[d.lo(c0 as usize)]);
                        all += w;
                        let p = d.part(c0 as usize);
                        let t = parts[..np].iter().position(|q| q.0 == p).unwrap_or(np);
                        if t == np {
                            parts[t] = (p, 0.0, -1.0, c0);
                            np += 1;
                        }
                        parts[t].1 += w;
                        if w > parts[t].2 {
                            (parts[t].2, parts[t].3) = (w, c0);
                        }
                    }
                    let mut top = parts[0];
                    for q in &parts[1..np] {
                        if q.1 > top.1 {
                            top = *q;
                        }
                    }
                    k = top.3;
                    if all > 0.0 {
                        dens = u8of(sum / all);
                    }
                }
                row.push(((k, dens), wat as f32));
            }
            row
        });
        let (cells, wv): (Vec<(u32, u8)>, Vec<f32>) = both.into_iter().unzip();
        d.wv = wv;
        if even {
            d.dens = cells.iter().map(|c| c.1).collect();
        }
        d.k = cells.into_iter().map(|c| c.0).collect();
    }
    tk.at("cell choice");
    // badland edges blended: the share of bare clay around each cell, its mean clay colour and
    // the mean colour of the other ground
    if let Some(_bad) = &cv.bad {
        let r = 4i64;
        let is_b = |d: &D, k: usize| !d.is_water(k) && !d.is_ice(k) && cv.g[d.lo(k)] == G_BAD;
        if (0..n * n).any(|k| is_b(&d, k)) && !opts.js {
            // the same sums, on all cores, only where clay is near (a cell more than r + 2 cells
            // from any clay keeps zeros: it has no clay share and its neighbours none either, so
            // nothing reads it), with each cell's own base colour worked out once
            let bmask: Vec<bool> = (0..n * n).map(|k| is_b(&d, k)).collect();
            let near = dilate(&bmask, n, 2 * r as usize + 2);
            let cell = dilate(&bmask, n, r as usize + 2);
            let base: Vec<Rgb> = super::rows(n, d.par, |b| {
                (0..n)
                    .map(|a| {
                        let k = b * n + a;
                        if near[k] && !bmask[k] && !d.is_water(k) && !d.is_ice(k) {
                            d.base(
                                k,
                                d.wxp((a as f64 + 0.5) * scale),
                                d.wyp((b as f64 + 0.5) * scale),
                            )
                        } else {
                            [0.0; 3]
                        }
                    })
                    .collect()
            });
            let rowsv: Vec<(f32, [f32; 3], [f32; 3])> = super::rows(n, d.par, |j| {
                let j = j as i64;
                (0..n as i64)
                    .map(|i| {
                        if !cell[j as usize * n + i as usize] {
                            return (0.0, [0.0; 3], [0.0; 3]);
                        }
                        let (mut nb, mut nt, mut no) = (0.0, 0.0, 0.0);
                        let (mut cs, mut os) = ([0.0; 3], [0.0; 3]);
                        for dj in -r..=r {
                            for di in -r..=r {
                                let (a, b) = (i + di, j + dj);
                                if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                                    continue;
                                }
                                let w = 1.0 - js::hypot(di as f64, dj as f64) / (r as f64 + 1.0);
                                if w <= 0.0 {
                                    continue;
                                }
                                let k = b as usize * n + a as usize;
                                if d.is_water(k) || d.is_ice(k) {
                                    continue;
                                }
                                nt += w;
                                if bmask[k] {
                                    nb += w;
                                    let p = d.bad_pal(d.lo(k))[0];
                                    for c in 0..3 {
                                        cs[c] += w * p[c];
                                    }
                                } else {
                                    no += w;
                                    let p = base[k];
                                    for c in 0..3 {
                                        os[c] += w * p[c];
                                    }
                                }
                            }
                        }
                        let f = if nt > 0.0 { (nb / nt) as f32 } else { 0.0 };
                        let c = [0, 1, 2].map(|c| if nb > 0.0 { (cs[c] / nb) as f32 } else { 0.0 });
                        let o = [0, 1, 2].map(|c| if no > 0.0 { (os[c] / no) as f32 } else { 0.0 });
                        (f, c, o)
                    })
                    .collect()
            });
            let mut bf = vec![0f32; n * n];
            let mut bc = vec![0f32; n * n * 3];
            let mut bo = vec![0f32; n * n * 3];
            for (k, (f, c, o)) in rowsv.into_iter().enumerate() {
                bf[k] = f;
                bc[k * 3..k * 3 + 3].copy_from_slice(&c);
                bo[k * 3..k * 3 + 3].copy_from_slice(&o);
            }
            d.bf = Some(bf);
            d.bc = bc;
            d.bo = bo;
        } else if (0..n * n).any(|k| is_b(&d, k)) {
            let mut bf = vec![0f32; n * n];
            let mut bc = vec![0f32; n * n * 3];
            let mut bo = vec![0f32; n * n * 3];
            for j in 0..n as i64 {
                for i in 0..n as i64 {
                    let (mut nb, mut nt, mut no) = (0.0, 0.0, 0.0);
                    let (mut cs, mut os) = ([0.0; 3], [0.0; 3]);
                    for dj in -r..=r {
                        for di in -r..=r {
                            let (a, b) = (i + di, j + dj);
                            if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                                continue;
                            }
                            let w = 1.0 - js::hypot(di as f64, dj as f64) / (r as f64 + 1.0);
                            if w <= 0.0 {
                                continue;
                            }
                            let k = b as usize * n + a as usize;
                            if d.is_water(k) || d.is_ice(k) {
                                continue;
                            }
                            nt += w;
                            if is_b(&d, k) {
                                nb += w;
                                let p = d.bad_pal(d.lo(k))[0];
                                for c in 0..3 {
                                    cs[c] += w * p[c];
                                }
                            } else {
                                no += w;
                                let p = if opts.js {
                                    d.base(
                                        k,
                                        cv.x0 + (a as f64 + 0.5) / n as f64 * count,
                                        cv.y0 + (b as f64 + 0.5) / n as f64 * count,
                                    )
                                } else {
                                    d.base(
                                        k,
                                        d.wxp((a as f64 + 0.5) * scale),
                                        d.wyp((b as f64 + 0.5) * scale),
                                    )
                                };
                                for c in 0..3 {
                                    os[c] += w * p[c];
                                }
                            }
                        }
                    }
                    let k = j as usize * n + i as usize;
                    bf[k] = if nt > 0.0 { (nb / nt) as f32 } else { 0.0 };
                    for c in 0..3 {
                        bc[k * 3 + c] = if nb > 0.0 { (cs[c] / nb) as f32 } else { 0.0 };
                        bo[k * 3 + c] = if no > 0.0 { (os[c] / no) as f32 } else { 0.0 };
                    }
                }
            }
            d.bf = Some(bf);
            d.bc = bc;
            d.bo = bo;
        }
    }
    tk.at("badland blend");
    // signed distance to the shore, px (positive in the water)
    for py in 0..px {
        for pxx in 0..px {
            let q = py * px + pxx;
            let a = f64::from(d.wv[q]);
            let gx = (f64::from(d.wv[py * px + (pxx + 1).min(px - 1)])
                - f64::from(d.wv[py * px + pxx.saturating_sub(1)]))
                / 2.0;
            let gy = (f64::from(d.wv[(py + 1).min(px - 1) * px + pxx])
                - f64::from(d.wv[py.saturating_sub(1) * px + pxx]))
                / 2.0;
            d.sd[q] = ((a - 0.5) / js::hypot(gx, gy).max(1e-4)).clamp(-9.0, 9.0) as f32;
        }
    }
    tk.at("shore distance");
    if opts.cliffs {
        let rgb = d.faces().iter().flat_map(|&f| [f * 255; 3]).collect();
        return Drawn {
            rgb,
            over: Vec::new(),
            px,
            bare: None,
            season: Vec::new(),
            plants: Vec::new(),
        };
    }
    if opts.plants {
        return Drawn {
            rgb: Vec::new(),
            over: Vec::new(),
            px,
            bare: None,
            season: Vec::new(),
            plants: d.grow(),
        };
    }
    let rgb = super::rows(px, par, |py| {
        let mut row = Vec::with_capacity(px * 3);
        for pxx in 0..px {
            let c = d.pixel(pxx as f64, py as f64);
            row.extend([
                u8of(c[0].min(255.0)),
                u8of(c[1].min(255.0)),
                u8of(c[2].min(255.0)),
            ]);
        }
        row
    });
    let over = symbols.then(|| vec![0; px * px]);
    let mut pic = Pic { px, rgb, over };
    let mut under = bare.then(|| Pic {
        px,
        rgb: pic.rgb.clone(),
        over: pic.over.clone(),
    });
    tk.at("ground pixels");
    if !opts.woods {
        d.marks(&mut pic);
        if let Some(u) = &mut under {
            d.opts.masses = true;
            d.marks(u);
        }
    }
    let over = pic.over.unwrap_or_default();
    // the plants of each pixel, for the client to colour (not under a stream nor a cliff mark)
    let season = if opts.live && !opts.woods {
        super::rows(px, par, |py| {
            (0..px)
                .map(|x| {
                    let q = py * px + x;
                    if over.get(q).is_some_and(|&o| o > 127) {
                        return [0; 2];
                    }
                    d.season_of(d.k[q] as usize, x as f64, py as f64)
                })
                .collect()
        })
    } else {
        Vec::new()
    };
    Drawn {
        rgb: pic.rgb,
        over,
        season,
        plants: Vec::new(),
        px,
        bare: under.map(|u| (u.rgb, u.over.unwrap_or_default())),
    }
}

impl D<'_> {
    /// One pixel's colour before the symbols (the JavaScript's main loop body).
    fn pixel(&self, px: f64, py: f64) -> Rgb {
        let cv = self.cv;
        let pn = self.px;
        let q0 = py as usize * pn + px as usize;
        let k = self.k[q0] as usize;
        if self.opts.woods {
            return if !self.is_water(k) && self.is_forest(k) {
                [255.0; 3]
            } else {
                [0.0; 3]
            };
        }
        let kk = k;
        let h = self.hp(px, py);
        let (wx, wy) = (self.wxp(px), self.wyp(py));
        let km_px = self.km_px;
        let scale = self.scale;
        if self.is_water(k) {
            let dd = f64::from(self.sd[q0]);
            return if cv.w[k] == 2 {
                c::WATER_LINE
            } else {
                mix(c::WATER, c::WATER_LINE, (1.6 - dd).clamp(0.0, 1.0) * 0.95)
            };
        }
        let dens = match self.dens.get(q0) {
            Some(&v) => v,
            None => cv.vd[self.lo(k)],
        };
        let mut col = self.base_of(k, wx, wy, dens);
        col = self.seasonal(col, k, px, py, wx, wy);
        let gk = cv.g[self.lo(k)];
        if !self.is_forest(k) && gk != G_SNOW {
            let f2 = |s3: f64| {
                ((vnoise(
                    (px + self.ox) / (scale * 1.6),
                    (py + self.oy) / (scale * 1.6),
                    s3,
                ) - 0.5)
                    * 2.2
                    + (vnoise(
                        (px + self.ox) / (scale * 0.45),
                        (py + self.oy) / (scale * 0.45),
                        s3 + 1.0,
                    ) - 0.5)
                        * 0.8)
                    * scale
            };
            let k2 = self.cell_at(px + f2(31.0), py + f2(33.0));
            let (g1, g2) = (gk, cv.g[self.lo(k2)]);
            let rk = |g: u8| g == G_ROCK || g == G_SCREE;
            if k2 != k
                && !self.is_water(k2)
                && !self.is_forest(k2)
                && !self.is_ice(k2)
                && rk(g1) != rk(g2)
            {
                col = mix(col, self.base(k2, wx, wy), 0.5);
            } else if gk != G_BAD {
                let mut acc = col;
                let mut nw = 1.0;
                for t4 in 0..4 {
                    let (ca, sa) = self.cs4[t4 as usize];
                    let r4 = scale
                        * (1.2
                            + 0.8
                                * vnoise(
                                    (px + self.ox) / (scale * 0.9),
                                    (py + self.oy) / (scale * 0.9),
                                    40.0 + f64::from(t4),
                                ));
                    let k3 = self.cell_at(
                        px + ca * r4 + f2(41.0 + f64::from(t4)) * 0.5,
                        py + sa * r4 + f2(45.0 + f64::from(t4)) * 0.5,
                    );
                    let g3 = cv.g[self.lo(k3)];
                    if k3 == k
                        || self.is_water(k3)
                        || self.is_forest(k3)
                        || self.is_ice(k3)
                        || g3 == G_BAD
                        || g3 == G_ROCK
                        || g3 == G_SNOW
                    {
                        continue;
                    }
                    let b3 = self.base(k3, wx, wy);
                    acc[0] += b3[0];
                    acc[1] += b3[1];
                    acc[2] += b3[2];
                    nw += 1.0;
                }
                if nw > 1.0 {
                    col = mix(col, [acc[0] / nw, acc[1] / nw, acc[2] / nw], 0.6);
                }
            }
        }
        // badland beds
        if gk == G_BAD {
            let pal = self.bad_pal_at(self.lo(k), wx, wy);
            let hm = h * 1000.0;
            let slp = js::hypot(
                self.hp(px + 1.0, py) - self.hp(px - 1.0, py),
                self.hp(px, py + 1.0) - self.hp(px, py - 1.0),
            ) / (2.0 * km_px);
            let mut cls = 0usize;
            if let Some(u) = self.bad_u(px, py) {
                let m = u.floor();
                let f = u - m;
                let cr = hash(m + 300.0, 0.0, 152.0);
                let cl = if cr < 0.3 {
                    1
                } else if cr < 0.55 {
                    2
                } else {
                    0
                };
                if cl != 0 {
                    let w0 = (0.12 + 0.3 * hash(m + 300.0, 0.0, 153.0))
                        * (0.4 + 0.9 * fbm(wx / 0.4, wy / 0.4, 154.0 + m, 2));
                    if (f - 0.03).min(w0 - f) > 0.0
                        && fbm(wx / 0.45, wy / 0.45, 156.0 + m, 2) > 0.35
                    {
                        cls = cl;
                    }
                }
            } else {
                let sk = ((slp - 0.1 - 0.08 * (fbm(wx / 0.3, wy / 0.3, 190.0, 2) - 0.5) * 2.0)
                    / 0.15)
                    .clamp(0.0, 1.0);
                if sk > 0.0 {
                    for bi in [1usize, 2] {
                        let mut v =
                            (hm + 9.0 * (fbm(wx / 0.225, wy / 0.225, 151.0, 2) - 0.5)) / 13.0;
                        v -= v.floor();
                        let lo = if bi == 1 { 0.1 } else { 0.55 };
                        let hi = lo
                            + (0.1 + 0.22 * fbm(wx / 0.35, wy / 0.35, 153.0 + bi as f64, 2)) * sk;
                        if (v - lo).min(hi - v) > 0.0
                            && fbm(wx / 0.275, wy / 0.275, 155.0 + bi as f64, 2)
                                > 0.42 + 0.12 * (1.0 - sk)
                        {
                            cls = bi;
                        }
                    }
                }
            }
            if cls != 0 {
                col = mix(col, pal[cls], 0.85);
            }
        }
        // the clay share read smoothly, frayed
        if let Some(bf) = &self.bf {
            let fb0 = self.cell_bil(px, py, |q| f64::from(bf[q]));
            if fb0 > 0.01 && fb0 < 0.99 {
                let fb = (fb0
                    + 0.22 * (fbm(wx / 0.18, wy / 0.18, 157.0, 2) - 0.5)
                    + 0.12
                        * (vnoise(
                            (px + self.ox) / (scale * 0.7),
                            (py + self.oy) / (scale * 0.7),
                            158.0,
                        ) - 0.5))
                    .clamp(0.0, 1.0);
                let ss = |a: f64, b: f64, t: f64| {
                    let u = ((t - a) / (b - a)).clamp(0.0, 1.0);
                    u * u * (3.0 - 2.0 * u)
                };
                if gk == G_BAD {
                    let c0 = col;
                    let o = [0, 1, 2].map(|ci| {
                        self.cell_bil(px, py, |q| {
                            let v = f64::from(self.bo[q * 3 + ci]);
                            if v != 0.0 { v } else { c0[ci] }
                        })
                    });
                    col = mix(col, o, 0.7 * (1.0 - ss(0.3, 0.8, fb)));
                } else if !self.is_forest(k) {
                    let c0 = col;
                    let cl = [0, 1, 2].map(|ci| {
                        self.cell_bil(px, py, |q| {
                            let v = f64::from(self.bc[q * 3 + ci]);
                            if v != 0.0 { v } else { c0[ci] }
                        })
                    });
                    col = mix(col, cl, 0.6 * ss(0.04, 0.55, fb));
                }
            }
        }
        // dunes
        let mut crest = false;
        if cv.du.as_ref().is_some_and(|du| du[kk] > 0) {
            {
                let u = ((self.dune_at(px, py) - 0.5) / 13.5).clamp(0.0, 1.0);
                col = mix(col, c::DUNE_BODY, 0.6 * u * u * (3.0 - 2.0 * u));
            }
            let bh = self.barch_at(px, py);
            if bh > 1.5 {
                col = if [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
                    .iter()
                    .any(|&(dx, dy)| self.barch_at(px + dx, py + dy) <= 1.5)
                {
                    c::BARCHAN_LINE
                } else {
                    c::BARCHAN
                };
            }
            let sv = self.slip_at(px, py);
            if sv > 0.45 {
                col = mix(col, c::SLIP, 0.5);
            }
            let s_in = sv > 0.45;
            crest = self.dune_at(px, py) > 1.5
                && (s_in != (self.slip_at(px + 1.0, py) > 0.45)
                    || s_in != (self.slip_at(px, py + 1.0) > 0.45));
        }
        // forest edge line
        if self.is_forest(k)
            && [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
                .iter()
                .any(|&(dx, dy)| {
                    let k2 = self.cell_at(px + dx, py + dy);
                    !self.is_forest(k2) && !self.is_water(k2)
                })
        {
            col = c::FOREST_EDGE;
        }
        // seasonal lakes and flats
        if cv.wet.is_some() && self.wet_part(k) == 2 && self.wet_kind(k) == 7 {
            let per = 5.0 * self.sc * if self.opts.paper { 2.0 } else { 1.0 };
            let fr = ((wy / km_px) % per + per) % per;
            if fr < 0.6 * per {
                col = c::WATER;
            }
        } else if cv.wet.is_some() && self.wet_part(k) == 2 {
            if [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
                .iter()
                .any(|&(dx, dy)| {
                    let k2 = self.cell_at(px + dx, py + dy);
                    self.wet_part(k2) != 2 && !self.is_water(k2)
                })
            {
                if (px + self.ox + py + self.oy) % 5.0 < 3.0 {
                    col = [143.0, 178.0, 204.0];
                }
            } else {
                // (paper: one line every 80 m, not 16 m, else a solid blue at 20 m a pixel)
                let per = if self.opts.paper { 0.08 } else { 0.016 };
                let fr = ((wy / per) % 1.0 + 1.0) % 1.0;
                if fr.min(1.0 - fr) * per < 0.4 * km_px {
                    col = mix(col, [169.0, 196.0, 216.0], 0.9);
                }
            }
        }
        let ice = self.is_ice(k);
        // gentle shading (light from the north-west)
        let gx = (self.hp(px + 1.0, py) - self.hp(px - 1.0, py)) / (2.0 * km_px);
        let gy = (self.hp(px, py + 1.0) - self.hp(px, py - 1.0)) / (2.0 * km_px);
        let l = [-0.5, -0.5, 0.7071];
        let dot = (-gx * l[0] - gy * l[1] + l[2]) / (gx * gx + gy * gy + 1.0).sqrt();
        let f = if self.opts.unlit {
            1.0
        } else if ice {
            (1.0 + 0.35 * (dot / l[2] - 1.0)).min(1.08).max(0.8)
        } else {
            (1.0 + 0.45 * (dot / l[2] - 1.0)).min(1.12).max(0.72)
        };
        col = [col[0] * f, col[1] * f, col[2] * f];
        // contours
        let band = |v: f64, s: f64| (v / s).floor();
        let (r, b) = (self.hp(px + 1.0, py), self.hp(px, py + 1.0));
        let rk = gk == G_ROCK;
        let wall_v = js::hypot(gx, gy) > CLIFF_V;
        let fine = cv.fine.as_ref().is_some_and(|f| f[k] == 1);
        let (ci2, ii2) = match (fine, self.opts.paper) {
            (true, false) => (0.005, 0.02),
            (false, false) => (0.02, 0.1),
            (true, true) => (0.01, 0.05),
            (false, true) => (0.05, 0.25),
        };
        if self.opts.masses || !self.opts.contours || (wall_v && !ice) {
            // no contour
        } else if band(h, ii2) != band(r, ii2) || band(h, ii2) != band(b, ii2) {
            let cc = if ice {
                c::ICE_LINE
            } else if rk {
                c::ROCK_CI
            } else if fine {
                c::CONTOUR_JG
            } else {
                c::CONTOUR_IDX
            };
            col = mix(col, cc, if ice { 0.75 } else { 0.9 });
        } else if band(h, ci2) != band(r, ci2) || band(h, ci2) != band(b, ci2) {
            let cc = if ice {
                c::ICE_LINE
            } else if rk {
                c::ROCK_C
            } else if fine {
                c::CONTOUR_JG
            } else {
                c::CONTOUR
            };
            col = mix(
                col,
                cc,
                if ice {
                    0.45
                } else if fine {
                    0.75
                } else {
                    0.6
                },
            );
        }
        if crest {
            col = mix(col, c::DUNE_CREST, 0.85);
        }
        // the land side of a shore takes part of the shore line
        let dd = f64::from(self.sd[q0]);
        if dd > -1.0 && f64::from(self.wv[q0]) > 0.05 {
            col = mix(col, c::WATER_LINE, (1.0 + dd).clamp(0.0, 1.0) * 0.9);
        }
        col
    }
}

/// Cells within `r` cells (a square) of a marked cell.
fn dilate(m: &[bool], n: usize, r: usize) -> Vec<bool> {
    let mut h = vec![false; n * n];
    for j in 0..n {
        let mut last: Option<usize> = None;
        let row = &m[j * n..j * n + n];
        // nearest mark to the left, then to the right
        let mut left = vec![usize::MAX; n];
        for i in 0..n {
            if row[i] {
                last = Some(i);
            }
            if let Some(l) = last {
                left[i] = i - l;
            }
        }
        last = None;
        for i in (0..n).rev() {
            if row[i] {
                last = Some(i);
            }
            let dr = last.map_or(usize::MAX, |l| l - i);
            h[j * n + i] = left[i].min(dr) <= r;
        }
    }
    let mut v = vec![false; n * n];
    for i in 0..n {
        let mut last: Option<usize> = None;
        let mut up = vec![usize::MAX; n];
        for j in 0..n {
            if h[j * n + i] {
                last = Some(j);
            }
            if let Some(l) = last {
                up[j] = j - l;
            }
        }
        last = None;
        for j in (0..n).rev() {
            if h[j * n + i] {
                last = Some(j);
            }
            let dd = last.map_or(usize::MAX, |l| l - j);
            v[j * n + i] = up[j].min(dd) <= r;
        }
    }
    v
}
