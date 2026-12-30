//! The ground pass of the map drawing: a faithful port of `drawCover` in
//! tools/parity/cover_draw.mjs (lines 49 to 493), from the cell grids to the picture's colours.
//! The symbols, rock and water lines follow in `marks.rs`. Grids the JavaScript keeps in
//! Float32Array are kept in f32 here, so the numbers read back are the same.

use super::input::Cover;
use super::js::{self, Near, Nears, fbm, fbm_near, hash, mix, u8of, vnoise};
use super::season::Season;

pub(super) type Rgb = [f64; 3];

pub(super) mod c {
    use super::Rgb;
    pub const PAPER: Rgb = [242.0, 238.0, 227.0];
    pub const MEADOW: Rgb = [215.0, 234.0, 186.0];
    pub const STEPPE: Rgb = [236.0, 226.0, 168.0];
    pub const STEPPE_DARK: Rgb = [230.0, 217.0, 151.0];
    pub const STEPPE_LIGHT: Rgb = [242.0, 236.0, 188.0];
    pub const TUNDRA: Rgb = [222.0, 227.0, 208.0];
    pub const SAND: Rgb = [243.0, 228.0, 190.0];
    pub const SALT: Rgb = [236.0, 234.0, 226.0];
    pub const MARSH: Rgb = [215.0, 230.0, 207.0];
    pub const BOG: Rgb = [197.0, 177.0, 141.0];
    pub const SCRUB: Rgb = [205.0, 218.0, 159.0];
    pub const FOREST: Rgb = [186.0, 217.0, 157.0];
    pub const FOREST_DENSE: Rgb = [162.0, 204.0, 145.0];
    pub const FOREST_OPEN: Rgb = [205.0, 228.0, 178.0];
    pub const FOREST_EDGE: Rgb = [130.0, 173.0, 119.0];
    pub const RAIN: Rgb = [148.0, 191.0, 123.0];
    pub const RAIN_DEEP: Rgb = [136.0, 182.0, 111.0];
    pub const ROCK: Rgb = [217.0, 216.0, 212.0];
    pub const WATER: Rgb = [169.0, 208.0, 224.0];
    pub const WATER_LINE: Rgb = [79.0, 143.0, 192.0];
    pub const TREE: Rgb = [96.0, 138.0, 81.0];
    pub const TROPIC: Rgb = [82.0, 125.0, 72.0];
    pub const SHRUB: Rgb = [137.0, 151.0, 101.0];
    pub const SAV_TREE: Rgb = [122.0, 138.0, 85.0];
    pub const TUSSOCK: Rgb = [157.0, 146.0, 105.0];
    pub const MARSH_SYM: Rgb = [133.0, 160.0, 119.0];
    pub const SCREE: Rgb = [124.0, 121.0, 115.0];
    pub const GRAVEL: Rgb = [227.0, 226.0, 220.0];
    pub const GRAVEL_DOT: Rgb = [140.0, 140.0, 136.0];
    pub const FAN: Rgb = [236.0, 230.0, 210.0];
    pub const FAN_DOT: Rgb = [176.0, 164.0, 138.0];
    pub const CONTOUR: Rgb = [196.0, 154.0, 112.0];
    pub const CONTOUR_JG: Rgb = [168.0, 124.0, 82.0];
    pub const CONTOUR_IDX: Rgb = [165.0, 118.0, 74.0];
    pub const ICE: Rgb = [234.0, 244.0, 248.0];
    pub const ICE_LINE: Rgb = [127.0, 176.0, 210.0];
    pub const CREV: Rgb = [110.0, 160.0, 200.0];
    pub const MORAINE: Rgb = [221.0, 213.0, 196.0];
    pub const MORAINE_DOT: Rgb = [138.0, 106.0, 74.0];
    pub const POLY_LINE: Rgb = [158.0, 170.0, 150.0];
    pub const ROCK_C: Rgb = [148.0, 147.0, 143.0];
    pub const ROCK_CI: Rgb = [112.0, 111.0, 107.0];
    pub const HATCH: Rgb = [80.0, 69.0, 58.0];
    pub const HATCH_LIME: Rgb = [98.0, 97.0, 92.0];
    pub const HATCH_SOFT: Rgb = [128.0, 72.0, 52.0];
    pub const HATCH_HI: Rgb = [112.0, 94.0, 76.0];
    pub const ROCK_HI: Rgb = [208.0, 199.0, 181.0];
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
pub(super) const G_BOULDERS: u8 = 3;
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
        1 => Some([h("#F2CCB0"), h("#F7E2CB"), h("#E9AC80"), h("#BC6A44")]),
        2 => Some([h("#E6BFA4"), h("#D49A7C"), h("#EFD9C4"), h("#A35E48")]),
        3 => Some([h("#E4DDD2"), h("#D3C2AE"), h("#EAD3C6"), h("#8F8274")]),
        4 => Some([h("#EEE5D2"), h("#DCCAA9"), h("#F5EFE3"), h("#9A8B74")]),
        5 => Some([h("#F0D79C"), h("#E2BA6E"), h("#F7E9C0"), h("#9E7B3C")]),
        7 => Some([h("#E6DED0"), h("#D3C2AE"), h("#EFE8DA"), h("#8F8274")]),
        _ => None,
    }
}

/// The cell a pixel shows (`D::choice`). All zeros: chosen only if something asks for it.
#[derive(Clone, Copy, Default)]
pub(super) struct Chosen {
    /// the cell's number + 1 (as u32: up to 4.29 billion cells, a 1,310 km world; i32 overflowed
    /// past 925 km)
    k1: u32,
    /// the density of the plants, read smoothly between the cells of its kind
    dens: u8,
    /// how much water is around, 0 to 1
    wat: f32,
}

/// What the cell choice keeps from a pixel of a row to the next: its noises, and the 16 cells last
/// read for the shores and for the land.
#[derive(Default)]
pub(super) struct Frays {
    fray: Nears<2>,
    bend: Nears<2>,
    around: [Around; 2],
}

/// The 16 cells around a place, and the kinds of ground they are of.
#[derive(Clone, Copy, Default)]
struct Around {
    at: Option<(i64, i64)>,
    cells: [u32; 16],
    /// the kinds, in the order met, how many, and which one each cell is of
    kinds: [i32; 16],
    count: usize,
    of: [u8; 16],
    /// the density of each cell's plants
    dens: [f64; 16],
}

/// The noises of the ground's colour (`D::base`), read along a row.
#[derive(Default)]
struct Grounds {
    rain: [Near; 3],
    steppe: [[Near; 3]; 2],
    clay: [([Near; 3], [Near; 2]); 2],
}

/// The noises of a pixel's colour (`D::pixel`), read along a row.
#[derive(Default)]
struct Grains {
    ground: Grounds,
    edge: (Nears<10>, Nears<10>),
    ring: Nears<4>,
    bed: [[Near; 2]; 8],
    clay: ([Near; 2], Near),
    season: Seasons,
}

/// The noises of the season (`D::season_cell`), read along a row.
#[derive(Default)]
struct Seasons {
    fray: (Nears<2>, Nears<2>),
    place: [Near; 3],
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
    /// what each pixel shows
    pub cells: Vec<Chosen>,
    pub h: Vec<f32>,
    pub land_of: Vec<u32>,
    pub medial: Vec<u8>,
    /// each cell's kind, and what the ground colour tells apart inside it (`kind`, `part`)
    kinds: Vec<i32>,
    parts: Vec<u32>,
    /// where the cell choice has little to choose (`calms`)
    calm: Vec<u8>,
    /// the blocks of pixels whose colour takes nothing from the grounds around (`plains`)
    plain: Vec<bool>,
    pub is: Option<Vec<f32>>,
    pub slb: Option<Vec<f32>>,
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
    /// the pixels wanted (x0, y0, x1, y1): beyond, the picture is not finished
    pub win: [usize; 4],
    /// the cliffs, worked out once for the picture with its symbols and the one without
    pub rocks: std::sync::OnceLock<super::marks::Rocks>,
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
        if self.cells.is_empty() {
            return self.cell0(px, py);
        }
        let (x, y) = (self.nearest(px), self.nearest(py));
        self.cell_of(y * self.px + x)
    }
    /// The cell of a pixel (its number in the picture).
    #[inline]
    pub fn cell_of(&self, q: usize) -> usize {
        match self.cells[q].k1 {
            0 => {
                let c = self.choice(&mut Frays::default(), q % self.px, q / self.px);
                c.k1 as usize - 1
            }
            k1 => k1 as usize - 1,
        }
    }
    /// The column (row) of the pixel nearest to a place, inside the picture: `js::round`, clamped.
    #[inline]
    fn nearest(&self, v: f64) -> usize {
        if v <= 0.0 {
            return 0;
        }
        let i = v as u32;
        (i as usize + usize::from(v - f64::from(i) >= 0.5)).min(self.px - 1)
    }
    #[inline]
    pub fn hp(&self, x: f64, y: f64) -> f64 {
        f64::from(self.h[self.nearest(y) * self.px + self.nearest(x)])
    }
    /// Whether a pixel is steep enough for a cliff: none under a slope of 0.55, whatever the rock
    /// (`faces`), which leaves out most of the map. Not on the edges of the picture.
    #[inline]
    pub fn steep(&self, x: usize, y: usize) -> bool {
        let (q, pn) = (y * self.px + x, self.px);
        if x == 0 || y == 0 || x + 1 >= pn || y + 1 >= pn {
            return false;
        }
        let fall =
            |a: usize, b: usize| (f64::from(self.h[a]) - f64::from(self.h[b])) / (2.0 * self.km_px);
        let (gx, gy) = (fall(q + 1, q - 1), fall(q + pn, q - pn));
        gx * gx + gy * gy >= 0.3
    }
    /// The window wanted and `m` pixels round it.
    pub fn around(&self, m: usize) -> [usize; 4] {
        let [x0, y0, x1, y1] = self.win;
        let low = |v: usize| v.saturating_sub(m);
        [
            low(x0),
            low(y0),
            (x1 + m).min(self.px),
            (y1 + m).min(self.px),
        ]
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
    fn bad_pal_at(&self, gr: &mut Grounds, k: usize, wx: f64, wy: f64) -> [Rgb; 4] {
        let [x, y] = &mut gr.clay;
        let jx = 0.04 * (fbm_near(&mut x.0, wx / 0.12, wy / 0.12, 186.0) - 0.5) * 2.0
            + 0.012 * (fbm_near(&mut x.1, wx / 0.03, wy / 0.03, 188.0) - 0.5) * 2.0;
        let jy = 0.04 * (fbm_near(&mut y.0, wx / 0.12, wy / 0.12, 187.0) - 0.5) * 2.0
            + 0.012 * (fbm_near(&mut y.1, wx / 0.03, wy / 0.03, 189.0) - 0.5) * 2.0;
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
        let dens = self.cv.vd[self.lo(k0)];
        self.base_of(&mut Grounds::default(), k0, wx, wy, dens)
    }
    /// The same with the density of the plants there.
    fn base_of(&self, gr: &mut Grounds, k0: usize, wx: f64, wy: f64, dens: u8) -> Rgb {
        const GEOC: [Rgb; 6] = [
            [0.0; 3],
            [222.0, 205.0, 160.0],
            [228.0, 228.0, 180.0],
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
                [194.0, 209.0, 160.0]
            } else {
                [183.0, 210.0, 154.0]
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
                [197.0, 177.0, 141.0]
            } else if wk == 1 {
                [215.0, 230.0, 207.0]
            } else {
                [210.0, 228.0, 200.0]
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
            return [151.0, 193.0, 155.0];
        }
        if g == 0 && v == 0 {
            return [227.0, 215.0, 190.0];
        }
        if g == G_MUD {
            return [220.0, 213.0, 195.0];
        }
        if v == V_RAIN {
            return if fbm_near(&mut gr.rain, wx / 0.4, wy / 0.4, 18.0) > 0.55 {
                c::RAIN_DEEP
            } else {
                c::RAIN
            };
        }
        if cv.f[k] == F_THORN && cv.t[k] > 38 && (v == V_STEPPE || v == V_GRASS || v == V_SCRUB) {
            return [219.0, 223.0, 159.0];
        }
        if v == V_STEPPE {
            if fbm_near(&mut gr.steppe[0], wx / 0.45, wy / 0.45, 110.0) > 0.56 {
                return c::STEPPE_DARK;
            }
            if fbm_near(&mut gr.steppe[1], wx / 0.35, wy / 0.35, 111.0) < 0.4 {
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
            return self.bad_pal_at(gr, k, wx, wy)[0];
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
            return [186.0, 178.0, 172.0];
        }
        if g == G_ASH {
            return [199.0, 196.0, 188.0];
        }
        if g == G_SCREE && cv.rub.as_ref().is_some_and(|r| r[k] != 0) {
            return [204.0, 201.0, 193.0];
        }
        if g == G_ROCK || g == G_SCREE || g == G_BOULDERS {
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
        self.place_near(&mut [Near::default(); 3], wx, wy)
    }
    #[inline]
    fn place_near(&self, near: &mut [Near; 3], wx: f64, wy: f64) -> f64 {
        self.ssn.map_or(0.0, |ssn| {
            ssn.rule.days_place * (fbm_near(near, wx / 0.25, wy / 0.25, 171.0) - 0.5)
        })
    }
    /// The cell whose plants colour a pixel, and how late they are (`tint::late`). The patches of a
    /// season have hard edges, frayed by a noise and never blended (user, 26 Dec): the cell is
    /// read a little beside the pixel, and the delay goes by steps.
    fn season_cell(&self, gr: &mut Seasons, k: usize, px: f64, py: f64) -> (usize, u8) {
        let sc = self.scale;
        let at = |d: f64| ((px + self.ox) / (sc * d), (py + self.oy) / (sc * d));
        let ((ax, ay), (bx, by)) = (at(1.4), at(0.4));
        let a = gr.fray.0.vnoise(ax, ay, &[172.0, 173.0]);
        let b = gr.fray.1.vnoise(bx, by, &[179.0, 180.0]);
        let f = |q: usize| ((a[q] - 0.5) * 2.0 + (b[q] - 0.5) * 0.7) * sc;
        let k = self.lo(k);
        let k2 = self.lo(self.cell0(px + f(0), py + f(1)));
        let (ssn, cv) = (self.ssn.expect("a season"), self.cv);
        let of = |c: usize| super::tint::what(cv, ssn, c);
        // (the edges of the forests and the meadows are the map's own)
        let k2 = if of(k2).0 == of(k).0 { k2 } else { k };
        let (wx, wy) = (self.wxp(px), self.wyp(py));
        let delay = if self.dcell.is_empty() {
            0.0
        } else {
            self.dcell[k2] + self.place_near(&mut gr.place, wx, wy)
        };
        (k2, super::tint::late(delay))
    }

    /// What the client colours a pixel by (`Drawn::season`).
    fn season_of(&self, gr: &mut Seasons, k: usize, px: f64, py: f64) -> [u8; 2] {
        let (Some(ssn), false) = (self.ssn, self.is_water(k) || self.is_ice(k)) else {
            return [0; 2];
        };
        if self.cv.stand.is_none() || self.cv.temp.is_none() {
            return [0; 2];
        }
        let (k2, late) = self.season_cell(gr, k, px, py);
        let kind = super::tint::kind(ssn, super::tint::what(self.cv, ssn, k2));
        [kind, if kind == 0 { 0 } else { late }]
    }

    fn seasonal(
        &self,
        gr: &mut Seasons,
        col: Rgb,
        k: usize,
        (px, py): (f64, f64),
        (wx, wy): (f64, f64),
    ) -> Rgb {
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
            let (k2, late) = self.season_cell(gr, k, px, py);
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

/// Side of a block of pixels of `D::plain`.
const BLOCK: usize = 8;

/// What the 16 cells around a place are (`D::calm`): of several grounds, with water; of several,
/// all land; land of one ground.
const ROUGH: u8 = 0;
const LAND: u8 = 1;
const ONE: u8 = 2;

impl D<'_> {
    /// The 16 cells from (i - 1, j - 1) on; a stream's gives the dry ground beside it.
    fn around_cell(&self, i: i64, j: i64) -> Around {
        let n1 = (self.n - 1) as i64;
        let mut near = Around {
            at: Some((i, j)),
            ..Around::default()
        };
        for q in 0..16 {
            let (a, b) = (q as i64 % 4, q as i64 / 4);
            let c = (j - 1 + b).clamp(0, n1) as usize * self.n + (i - 1 + a).clamp(0, n1) as usize;
            let c = if self.cv.w[c] == 2 { self.lo(c) } else { c };
            let (kind, known) = (self.kinds[c], near.count);
            let t = (near.kinds[..known].iter())
                .position(|&k| k == kind)
                .unwrap_or(known);
            if t == known {
                near.kinds[t] = kind;
                near.count += 1;
            }
            (near.cells[q], near.of[q]) = (c as u32, t as u8);
            near.dens[q] = f64::from(self.cv.vd[self.lo(c)]);
        }
        near
    }
    /// `ROUGH`, `LAND` or `ONE` for each 4 x 4 cells, the first of them 2 cells before the map's
    /// corner (places off the map read its edge cells).
    fn calms(&self) -> Vec<u8> {
        let (n, side) = (self.n, self.n + 4);
        let at = |v: usize| v.saturating_sub(3).min(n - 1);
        super::rows(side, self.par, |j| {
            (0..side)
                .map(|i| {
                    let mut own = None;
                    let mut calm = ONE;
                    for q in 0..16 {
                        let c = at(j + q / 4) * n + at(i + q % 4);
                        let kind = self.kinds[c];
                        if kind == -1 || self.cv.w[c] == 2 {
                            return ROUGH;
                        }
                        let this = (kind, self.parts[c]);
                        if kind < 0 || *own.get_or_insert(this) != this {
                            calm = LAND;
                        }
                    }
                    calm
                })
                .collect()
        })
    }
    /// The 16 cells from (i - 1, j - 1) on.
    #[inline]
    fn calm(&self, i: i64, j: i64) -> u8 {
        let side = self.n as i64 + 4;
        let (a, b) = (i + 2, j + 2);
        if a < 0 || b < 0 || a >= side || b >= side {
            return ROUGH;
        }
        self.calm[(b * side + a) as usize]
    }

    /// The blocks with one open ground all round, as far as `pixel` looks for others to blend in.
    /// Only where the colours have no season (they are blended before it, else after).
    fn plains(&self) -> Vec<bool> {
        if !self.opts.live && self.ssn.is_some() {
            return Vec::new();
        }
        let side = self.px.div_ceil(BLOCK);
        let own: Vec<Option<(i32, u32)>> = super::rows(side, self.par, |j| {
            (0..side)
                .map(|i| {
                    let mut one = None;
                    for y in j * BLOCK..((j + 1) * BLOCK).min(self.px) {
                        for x in i * BLOCK..((i + 1) * BLOCK).min(self.px) {
                            let k = self.cells[y * self.px + x].k1.checked_sub(1)? as usize;
                            let this = (self.kinds[k], self.parts[k]);
                            if this.0 < 0 || *one.get_or_insert(this) != this || self.is_forest(k) {
                                return None;
                            }
                        }
                    }
                    one
                })
                .collect()
        });
        // (`pixel` looks at most 2.41 cells away: 2 x cos 0.6 for the ring, 0.75 for its edge)
        let far = (BLOCK + (2.41 * self.scale).ceil() as usize) / BLOCK;
        // along rows, then columns
        let along = |of: &(dyn Fn(usize, usize) -> Option<(i32, u32)> + Sync)| {
            super::rows(side, self.par, |j| {
                (0..side)
                    .map(|i| {
                        let one = of(i, j)?;
                        let mut near = i.saturating_sub(far)..=(i + far).min(side - 1);
                        near.all(|a| of(a, j) == Some(one)).then_some(one)
                    })
                    .collect::<Vec<_>>()
            })
        };
        let rows = along(&|i, j| own[j * side + i]);
        let turned = along(&|j, i| rows[j * side + i]);
        (0..side * side)
            .map(|q| turned[q % side * side + q / side].is_some())
            .collect()
    }
    #[inline]
    fn is_plain(&self, x: usize, y: usize) -> bool {
        let side = self.px.div_ceil(BLOCK);
        !self.plain.is_empty() && self.plain[y / BLOCK * side + x / BLOCK]
    }

    /// The cell a pixel shows, the density of its plants, and how much water is around.
    fn choice(&self, fr: &mut Frays, px: usize, py: usize) -> Chosen {
        let (d, cv, n, scale) = (self, self.cv, self.n, self.scale);
        let n1 = (n - 1) as i64;
        // (the parity check keeps the JavaScript's way; at 20 m a pixel nothing would show)
        let even = !self.opts.js && !self.opts.paper;
        let (fpx, fpy) = (px as f64, py as f64);
        // two noises of the edges, across and down, `size` cells wide, `most` cells strong
        let bent = |near: &mut Nears<2>, seeds: &[f64; 2], size: f64, most: f64| {
            let at = |v: f64| v / (scale * size);
            near.vnoise(at(fpx + d.ox), at(fpy + d.oy), seeds)
                .map(|v| (v - 0.5) * scale * most)
        };
        let [ex, ey] = bent(&mut fr.fray, &[3.0, 4.0], 0.8, 0.6);
        let (sx, sy) = (fpx + ex, fpy + ey);
        // the 16 smooth weights; the strength of each kind around, its strongest cell and weight
        let mut softs = [0f64; 16];
        let (mut kw, mut kc, mut kb) = ([0f64; 16], [0u32; 16], [-1e9f64; 16]);
        let (mut wat, mut bw, mut bk) = (0f64, -1e9, -1i64);
        let mut read = Around::default();
        // the shores first, then the land, read at a bent place away from the water
        for land in [false, true] {
            if land && !even {
                break;
            }
            let (mut x, mut y) = (sx, sy);
            if land {
                // (a slower bend, about 60 m long, for the edges between two kinds of land)
                let away = (1.0 - 2.0 * wat).clamp(0.0, 1.0);
                let [bx, by] = bent(&mut fr.bend, &[5.0, 6.0], 3.0, 1.3);
                x += away * bx;
                y += away * by;
            }
            let (fx, fy) = (x / scale - 0.5, y / scale - 0.5);
            let (i, j) = (fx.floor(), fy.floor());
            let (wx4, wy4) = (cr_w(fx - i), cr_w(fy - j));
            let (bx4, by4) = (bs_w(fx - i), bs_w(fy - j));
            let (i, j) = (i as i64, j as i64);
            // most of the map: the 16 cells are of one ground, so nothing is to be chosen but the
            // nearest and the density between them (the same sums as below)
            let calm = if even { d.calm(i, j) } else { ROUGH };
            if calm != ROUGH && !land {
                continue; // (no water around)
            }
            if calm == ONE {
                let (mut sum, mut all, mut top) = (0.0, 0.0, (-1.0, 0));
                for b in 0..4 {
                    for a in 0..4 {
                        let c0 = (j - 1 + b as i64).clamp(0, n1) as usize * n
                            + (i - 1 + a as i64).clamp(0, n1) as usize;
                        let w = by4[b] * bx4[a];
                        sum += w * f64::from(cv.vd[d.lo(c0)]);
                        all += w;
                        if w > top.0 {
                            top = (w, c0);
                        }
                    }
                }
                return Chosen {
                    k1: top.1 as u32 + 1,
                    dens: if all > 0.0 {
                        u8of(sum / all)
                    } else {
                        cv.vd[d.lo(top.1)]
                    },
                    wat: wat as f32,
                };
            }
            let near = &mut fr.around[usize::from(land)];
            if near.at != Some((i, j)) {
                *near = d.around_cell(i, j);
            }
            for q in 0..16 {
                let (a, b) = (q % 4, q / 4);
                let mut w = wy4[b] * wx4[a];
                let t = usize::from(near.of[q]);
                if near.kinds[t] == -1 && !land {
                    wat += w;
                    if w > bw {
                        bw = w;
                        bk = i64::from(near.cells[q]);
                    }
                }
                if even {
                    if !land {
                        continue;
                    }
                    softs[q] = by4[b] * bx4[a];
                    // half the rounder weights: corners turn, a patch of one cell stays
                    w = (w + softs[q]) / 2.0;
                }
                kw[t] += w;
                if w > kb[t] {
                    kb[t] = w;
                    kc[t] = near.cells[q];
                }
            }
            if !even || land {
                read = *near;
            }
            if wat >= 0.5 && bk >= 0 {
                break;
            }
        }
        if wat >= 0.5 && bk >= 0 {
            return Chosen {
                k1: bk as u32 + 1,
                dens: 0,
                wat: wat as f32,
            };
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
        for t in 0..read.count {
            let kind = read.kinds[t];
            let bonus = if kind == -2 { 10.0 } else { 0.0 };
            if kind != -1 && (d.is.is_none() || kind != -2 || isv >= 0.5) && kw[t] + bonus > bv {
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
        if even && best >= 0 && read.kinds[best as usize] >= 0 {
            // inside the kind: its strongest part, and the density between its cells, so neither
            // follows the 20 m cells (user, 24 Dec)
            let (mut np, mut sum, mut all) = (0usize, 0.0, 0.0);
            let mut parts = [(0u32, 0f64, 0f64, 0u32); 16];
            for q in 0..16 {
                if i64::from(read.of[q]) != best {
                    continue;
                }
                let (c0, w) = (read.cells[q], softs[q]);
                sum += w * read.dens[q];
                all += w;
                let p = d.parts[c0 as usize];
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
        Chosen {
            k1: k + 1,
            dens,
            wat: wat as f32,
        }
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
    let d = picture(cv, count, opts, ssn, false, false, None);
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
    picture(cv, count, &o, Some(ssn), false, false, None).plants
}

/// `draw`, with what its symbols hide; `bare`: the ground without its symbols too; `win`: the only
/// pixels wanted (x0, y0, x1, y1), the others left unfinished.
pub fn draw_over(
    cv: &mut Cover,
    count: f64,
    opts: &Opts,
    ssn: Option<&Season>,
    bare: bool,
    win: Option<[usize; 4]>,
) -> Drawn {
    picture(cv, count, opts, ssn, true, bare, win)
}

fn picture(
    cv: &mut Cover,
    count: f64,
    opts: &Opts,
    ssn: Option<&Season>,
    symbols: bool,
    bare: bool,
    win: Option<[usize; 4]>,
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
        super::fill(px, par, [0, 0, px, px], 0f32, |py, row| {
            let fy = py as f64 / scale - 0.5;
            let j = fy.floor();
            let wy = bs_w(fy - j);
            let j = j as i64;
            // (the 16 heights around: the same for all the pixels of a cell)
            let (mut last, mut around) = (i64::MIN, [[0f64; 4]; 4]);
            for (pxx, out) in row.iter_mut().enumerate() {
                let fx = pxx as f64 / scale - 0.5;
                let i = fx.floor();
                let wx = bs_w(fx - i);
                let i = i as i64;
                if i != last {
                    last = i;
                    for (b, r) in around.iter_mut().enumerate() {
                        for (a, h) in r.iter_mut().enumerate() {
                            *h = at(i - 1 + a as i64, j - 1 + b as i64);
                        }
                    }
                }
                let mut v = 0.0;
                for b in 0..4 {
                    for a in 0..4 {
                        v += wy[b] * wx[a] * around[b][a];
                    }
                }
                *out = v as f32;
            }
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
        cells: Vec::new(),
        h,
        land_of,
        medial,
        is: None,
        slb: None,
        kinds: Vec::new(),
        parts: Vec::new(),
        calm: Vec::new(),
        plain: Vec::new(),
        win: win.unwrap_or([0, 0, px, px]),
        rocks: std::sync::OnceLock::new(),
        sd: Vec::new(),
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
    d.kinds = (0..n * n).map(|k| d.kind(k)).collect();
    d.parts = (0..n * n).map(|k| d.part(k)).collect();
    d.calm = d.calms();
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
    // the smooth cell choice, a little beyond the window; farther, on the slopes where the cliffs
    // are looked for (`faces`: the pixel, and those a cell away where ledges may be); the rest
    // only where it is asked for
    {
        let near = d.around((3.0 * scale).ceil() as usize);
        let ledges = cv.cl.as_ref().is_some_and(|c| c.iter().any(|&c| c != 0));
        let (d0, step) = (&d, js::round(scale) as usize);
        let steep = |x: usize, y: usize| x < px && y < px && d0.steep(x, y);
        let cells = super::fill(px, par, [0, 0, px, px], Chosen::default(), |y, row| {
            let mut fr = Frays::default();
            let across = (near[1]..near[3]).contains(&y);
            for (x, v) in row.iter_mut().enumerate() {
                if across && (near[0]..near[2]).contains(&x)
                    || steep(x, y)
                    || ledges
                        && (steep(x + step, y)
                            || steep(x.wrapping_sub(step), y)
                            || steep(x, y + step)
                            || steep(x, y.wrapping_sub(step)))
                {
                    *v = d0.choice(&mut fr, x, y);
                }
            }
        });
        d.cells = cells;
        d.plain = d.plains();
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
    let win = d.win;
    d.sd = super::fill(px, par, win, 0f32, |py, row| {
        for pxx in win[0]..win[2] {
            let at = |x: usize, y: usize| f64::from(d.cells[y * px + x].wat);
            let a = at(pxx, py);
            let gx = (at((pxx + 1).min(px - 1), py) - at(pxx.saturating_sub(1), py)) / 2.0;
            let gy = (at(pxx, (py + 1).min(px - 1)) - at(pxx, py.saturating_sub(1))) / 2.0;
            row[pxx] = ((a - 0.5) / js::hypot(gx, gy).max(1e-4)).clamp(-9.0, 9.0) as f32;
        }
    });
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
    let rgb = super::fill(px, par, win, [0u8; 3], |py, row| {
        let mut gr = Grains::default();
        for pxx in win[0]..win[2] {
            let c = d.pixel(&mut gr, pxx as f64, py as f64);
            row[pxx] = c.map(|v| u8of(v.min(255.0)));
        }
    });
    let rgb = rgb.into_flattened();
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
    let mut tk = super::Tick::new();
    let over = pic.over.unwrap_or_default();
    // the plants of each pixel, for the client to colour (not under a stream nor a cliff mark)
    let season = if opts.live && !opts.woods {
        super::fill(px, par, win, [0u8; 2], |py, row| {
            let mut gr = Seasons::default();
            for x in win[0]..win[2] {
                let q = py * px + x;
                if over.get(q).is_none_or(|&o| o <= 127) {
                    row[x] = d.season_of(&mut gr, d.cell_of(q), x as f64, py as f64);
                }
            }
        })
    } else {
        Vec::new()
    };
    tk.at("season");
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
    fn pixel(&self, gr: &mut Grains, px: f64, py: f64) -> Rgb {
        let cv = self.cv;
        let pn = self.px;
        let q0 = py as usize * pn + px as usize;
        let k = self.cell_of(q0);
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
        // (on the paper map and in the parity check, the cell's own)
        let dens = self.cells[q0].dens;
        let mut col = self.base_of(&mut gr.ground, k, wx, wy, dens);
        col = self.seasonal(&mut gr.season, col, k, (px, py), (wx, wy));
        let gk = cv.g[self.lo(k)];
        if !self.is_plain(px as usize, py as usize) && !self.is_forest(k) && gk != G_SNOW {
            // (across then down: a place beside the pixel, then four around it)
            const AT: [f64; 10] = [31.0, 33.0, 41.0, 42.0, 43.0, 44.0, 45.0, 46.0, 47.0, 48.0];
            const FINE: [f64; 10] = [32.0, 34.0, 42.0, 43.0, 44.0, 45.0, 46.0, 47.0, 48.0, 49.0];
            let at = |d: f64| ((px + self.ox) / (scale * d), (py + self.oy) / (scale * d));
            let ((ax, ay), (bx, by), (cx, cy)) = (at(1.6), at(0.45), at(0.9));
            let a = gr.edge.0.vnoise(ax, ay, &AT);
            let b = gr.edge.1.vnoise(bx, by, &FINE);
            let f2 = |q: usize| ((a[q] - 0.5) * 2.2 + (b[q] - 0.5) * 0.8) * scale;
            let k2 = self.cell_at(px + f2(0), py + f2(1));
            let (g1, g2) = (gk, cv.g[self.lo(k2)]);
            let rk = |g: u8| g == G_ROCK || g == G_SCREE;
            if k2 != k
                && !self.is_water(k2)
                && !self.is_forest(k2)
                && !self.is_ice(k2)
                && rk(g1) != rk(g2)
            {
                let dens2 = cv.vd[self.lo(k2)];
                col = mix(col, self.base_of(&mut gr.ground, k2, wx, wy, dens2), 0.5);
            } else if gk != G_BAD {
                let mut acc = col;
                let mut nw = 1.0;
                let ring = gr.ring.vnoise(cx, cy, &[40.0, 41.0, 42.0, 43.0]);
                for t4 in 0..4 {
                    let (ca, sa) = self.cs4[t4];
                    let r4 = scale * (1.2 + 0.8 * ring[t4]);
                    let k3 = self.cell_at(
                        px + ca * r4 + f2(2 + t4) * 0.5,
                        py + sa * r4 + f2(6 + t4) * 0.5,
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
                    let dens3 = cv.vd[self.lo(k3)];
                    let b3 = self.base_of(&mut gr.ground, k3, wx, wy, dens3);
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
            let pal = self.bad_pal_at(&mut gr.ground, self.lo(k), wx, wy);
            let bed = &mut gr.bed;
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
                        * (0.4 + 0.9 * fbm_near(&mut bed[0], wx / 0.4, wy / 0.4, 154.0 + m));
                    if (f - 0.03).min(w0 - f) > 0.0
                        && fbm_near(&mut bed[1], wx / 0.45, wy / 0.45, 156.0 + m) > 0.35
                    {
                        cls = cl;
                    }
                }
            } else {
                let sk = ((slp
                    - 0.1
                    - 0.08 * (fbm_near(&mut bed[2], wx / 0.3, wy / 0.3, 190.0) - 0.5) * 2.0)
                    / 0.15)
                    .clamp(0.0, 1.0);
                if sk > 0.0 {
                    for bi in [1usize, 2] {
                        let mut v = (hm
                            + 9.0 * (fbm_near(&mut bed[3], wx / 0.225, wy / 0.225, 151.0) - 0.5))
                            / 13.0;
                        v -= v.floor();
                        let lo = if bi == 1 { 0.1 } else { 0.55 };
                        let hi = lo
                            + (0.1
                                + 0.22
                                    * fbm_near(
                                        &mut bed[3 + bi],
                                        wx / 0.35,
                                        wy / 0.35,
                                        153.0 + bi as f64,
                                    ))
                                * sk;
                        if (v - lo).min(hi - v) > 0.0
                            && fbm_near(&mut bed[5 + bi], wx / 0.275, wy / 0.275, 155.0 + bi as f64)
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
                    + 0.22 * (fbm_near(&mut gr.clay.0, wx / 0.18, wy / 0.18, 157.0) - 0.5)
                    + 0.12
                        * (gr.clay.1.vnoise(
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
        if dd > -1.0 && f64::from(self.cells[q0].wat) > 0.05 {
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
