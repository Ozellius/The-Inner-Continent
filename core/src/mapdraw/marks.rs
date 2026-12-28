//! The marks drawn over the ground: tree and ground symbols on world-fixed grids, cold and
//! landform marks, rock hatching and cliffs, water lines, and the places' signs. A faithful port
//! of `drawCover` in tools/parity/cover_draw.mjs, lines 494 to 1268.

use super::draw::{D, Pic, Rgb, c, *};
use super::js::{self, Near, fbm, hash, mix};
use super::tint;

const PI: f64 = std::f64::consts::PI;

/// What takes a stone: its kind, its place on the picture, its radius against a symbol's size.
type Stones<'a> = &'a mut dyn FnMut(&tint::Stone, f64, f64, f64);
/// The radius of the smallest stones, one pixel on a picture.
const DOT: f64 = 0.11;

/// A JavaScript `for (let t = a; t <= b; t += s)` over floats.
fn steps(a: f64, b: f64, s: f64) -> impl Iterator<Item = f64> {
    let mut t = a;
    std::iter::from_fn(move || {
        if t <= b {
            let v = t;
            t += s;
            Some(v)
        } else {
            None
        }
    })
}

/// A JavaScript `for (let t = a; t < b; t += s)` over floats.
fn steps_lt(a: f64, b: f64, s: f64) -> impl Iterator<Item = f64> {
    let mut t = a;
    std::iter::from_fn(move || {
        if t < b {
            let v = t;
            t += s;
            Some(v)
        } else {
            None
        }
    })
}

/// A box sum (or mean) of radius `r` along rows, then columns, kept in f32 as the
/// JavaScript's Float32Array, for the pixels of the window `w` (x0, y0, x1, y1), off which `src`
/// is 0 (0 too in the result, except within `r` pixels of the window, where it is not finished).
/// Rows run on all cores when `par`; the column pass slides every column at once, one row at a
/// time (the same sums in the same order as one column at a time).
fn box2(
    src: impl Fn(usize) -> f32 + Sync,
    px: usize,
    r: usize,
    mean: bool,
    par: bool,
    w: [usize; 4],
) -> Vec<f32> {
    let [x0, y0, x1, y1] = w;
    let dv = (2 * r + 1) as f64;
    // (an edge pixel counts again for those off the picture)
    let cl = |v: usize| v.saturating_sub(r).min(px - 1);
    let t = super::fill(px, par, w, 0f32, |y, row| {
        let at = |v: usize| f64::from(src(y * px + cl(v)));
        let mut acc = 0.0f64;
        for x in x0..=x0 + 2 * r {
            acc += at(x);
        }
        for x in x0..x1 {
            row[x] = (if mean { acc / dv } else { acc }) as f32;
            acc += at(x + 2 * r + 1) - at(x);
        }
    });
    let mut o = vec![0f32; px * px];
    let mut acc = vec![0.0f64; px];
    for y in y0..=y0 + 2 * r {
        let row = &t[cl(y) * px..cl(y) * px + px];
        for x in x0..x1 {
            acc[x] += f64::from(row[x]);
        }
    }
    for y in y0..y1 {
        let out = &mut o[y * px..(y + 1) * px];
        let (add, sub) = (cl(y + 2 * r + 1) * px, cl(y) * px);
        for x in x0..x1 {
            out[x] = (if mean { acc[x] / dv } else { acc[x] }) as f32;
            acc[x] += f64::from(t[add + x]) - f64::from(t[sub + x]);
        }
    }
    o
}

/// The narrowest seasonal bed the paper map shows, m (Proposed).
const PAPER_SEASONAL_W: f64 = 0.45;

/// The share of a symbol pass kept on the paper map (by the pass's seed): no single trees,
/// shrubs, tussocks, termite mounds or stones; sparse marsh, scree, gravel and moraine marks
/// (simplified like a 1:100,000 hiking map, user 21 Dec).
fn paper_keep(seed: f64) -> f64 {
    match seed as i64 {
        21 | 31 | 41 | 51 | 708 | 117 => 0.0,
        85 => 0.3,
        61 | 71 | 72 => 0.35,
        167 | 81 | 83 | 97 | 103 => 0.4,
        795 | 796 | 87 => 0.5,
        91 | 93 | 95 => 0.55,
        89 => 0.7,
        _ => 1.0,
    }
}

/// Where the cliffs are (1: a cliff), and the noise whose edges draw their rock, with how many
/// levels it has there (0 off the cliffs).
pub(super) struct Rocks {
    face: Vec<u8>,
    noise: Vec<(f32, f32)>,
}

impl D<'_> {
    /// Symbols on a grid fixed to the world: step in m, seed; `f(k, r, px, py, wx, wy)`.
    fn grid(&self, step_m: f64, seed: f64, mut f: impl FnMut(usize, f64, f64, f64, f64, f64)) {
        let cv = self.cv;
        let st = step_m * self.step_k / 1000.0;
        let keep = if self.opts.paper {
            paper_keep(seed)
        } else {
            1.0
        };
        if keep <= 0.0 || self.opts.masses {
            return;
        }
        let i0 = (cv.x0 / st).floor() - 1.0;
        let j0 = (cv.y0 / st).floor() - 1.0;
        let i1 = ((cv.x0 + self.count) / st).ceil() + 1.0;
        let j1 = ((cv.y0 + self.count) / st).ceil() + 1.0;
        let p = self.px as f64;
        let mut j = j0;
        while j < j1 {
            let mut i = i0;
            while i < i1 {
                let wx = (i + 0.5 + (hash(i, j, seed) - 0.5) * 0.9) * st;
                let wy = (j + 0.5 + (hash(i, j, seed + 1.0) - 0.5) * 0.9) * st;
                let px = self.pxw(wx);
                let py = self.pyw(wy);
                if !(px < 0.0 || py < 0.0 || px >= p || py >= p)
                    && (keep >= 1.0 || hash(i, j, seed + 3.5) < keep)
                {
                    let k = self.cell_at(px, py);
                    if !(self.is_water(k) || cv.w[k] == 1) {
                        f(k, hash(i, j, seed + 2.0), px, py, wx, wy);
                    }
                }
                i += 1.0;
            }
            j += 1.0;
        }
    }

    fn tree_sym(&self, pic: &mut Pic, px: f64, py: f64, form0: u8, scattered: bool, k: usize) {
        let cv = self.cv;
        let sc = self.sc;
        let mut form = form0;
        let mut col: Option<Rgb> = None;
        if let (Some(ssn), Some(stand)) = (self.ssn, cv.stand.as_ref())
            && form != F_THORN
            && stand[k] != 0
        {
            let wi = js::round(self.wxp(px) * 1e4);
            let wj = js::round(self.wyp(py) * 1e4);
            if let Some(t) = ssn.pick(stand[k], hash(wi, wj, 174.0), false) {
                form = t.form;
                col = Some(ssn.symbol(
                    t,
                    self.delay_at(k, self.wxp(px), self.wyp(py))
                        + ssn.rule.days_plant * (hash(wi, wj, 175.0) - 0.5),
                ));
            }
        }
        if !self.opts.js && sc > 1.5 && form != F_THORN {
            return self.big_tree(pic, px, py, form, scattered, col);
        }
        if form == F_CONIFER {
            pic.tri(
                px,
                py,
                sc * if scattered { 0.8 } else { 1.0 },
                col.unwrap_or(c::TREE),
                0.88,
            );
        } else if form == F_TROPICAL {
            pic.disc(px, py, sc * 1.0, col.unwrap_or(c::TROPIC), 0.88);
        } else if form == F_THORN {
            let (w, h) = (2.3 * sc, 1.05 * sc);
            let (hc, wc) = (h.ceil() as i64, w.ceil() as i64);
            for dy in (-hc - 1)..=(hc + 1) {
                for dx in (-wc - 1)..=(wc + 1) {
                    let q = js::hypot(dx as f64 / w, dy as f64 / h);
                    if q <= 1.15 {
                        pic.put(
                            px + dx as f64,
                            py + dy as f64,
                            if q > 0.8 && self.opts.js {
                                [94.0, 107.0, 55.0]
                            } else {
                                [138.0, 154.0, 85.0]
                            },
                            0.9,
                        );
                    }
                }
            }
        } else if scattered {
            pic.disc(px, py, sc * 1.1, col.unwrap_or(c::SAV_TREE), 0.9);
        } else if !self.opts.js {
            pic.disc(px, py, sc * 1.15, col.unwrap_or(c::TREE), 0.85);
        } else {
            if let Some(cc) = col {
                pic.disc(px, py, sc * 0.8, cc, 0.45);
            }
            pic.ring(px, py, sc * 1.25, col.unwrap_or(c::TREE), 0.8);
        }
    }

    /// A tree drawn larger than its first size: a whole crown (a triangle for a conifer) of one
    /// colour, without a border (user, 27 Dec).
    fn big_tree(&self, pic: &mut Pic, x: f64, y: f64, form: u8, lone: bool, col: Option<Rgb>) {
        let conifer = form == F_CONIFER;
        let fill = col.unwrap_or(match form {
            F_TROPICAL => c::TROPIC,
            _ if lone && !conifer => c::SAV_TREE,
            _ => c::TREE,
        });
        // (a little darker than its leaves, to stand out from the ground of the same colour)
        let ink = fill.map(|v| v * 0.9);
        let r = self.sc * if conifer { 1.45 } else { 1.15 };
        let rc = (r * 1.4).ceil() as i64;
        let (xr, yr) = (js::round(x), js::round(y));
        for j in -rc..=rc {
            for i in -rc..=rc {
                let (dx, dy) = (xr + i as f64 - x, yr + j as f64 - y);
                // how far outside its edge the pixel is
                let d = if conifer {
                    let (a, b) = (dx.abs(), dy);
                    (0.894 * a - 0.447 * b - 0.447 * 0.9 * r).max(b - 0.8 * r)
                } else {
                    dx.hypot(dy) - r
                };
                let a = (0.5 - d).clamp(0.0, 1.0);
                if a > 0.0 {
                    pic.put(xr + i as f64, yr + j as f64, ink, 0.92 * a);
                }
            }
        }
    }

    fn bush_at(&self, k: usize, px: f64, py: f64) -> Option<Rgb> {
        let ssn = self.ssn?;
        let shrub = self.cv.shrub.as_ref()?;
        if shrub[k] == 0 {
            return None;
        }
        let (wx, wy) = (self.wxp(px), self.wyp(py));
        let (wi, wj) = (js::round(wx * 1e4), js::round(wy * 1e4));
        let t = ssn.pick(shrub[k], hash(wi, wj, 178.0), true)?;
        Some(ssn.bush(
            t,
            self.delay_at(k, wx, wy) + ssn.rule.days_plant * (hash(wi, wj, 179.0) - 0.5),
            hash(wi, wj, 180.0),
        ))
    }

    /// A line of a symbol: a pixel thick at the symbols' first size, thicker where they are drawn
    /// larger, so that it reads as well from close (user, 26 Dec).
    #[allow(clippy::too_many_arguments)]
    fn stroke(&self, pic: &mut Pic, ax: f64, ay: f64, bx: f64, by: f64, col: Rgb, a: f64) {
        let r = 0.19 * self.sc;
        if self.opts.js || r <= 0.5 {
            pic.line(ax, ay, bx, by, col, a);
            return;
        }
        let (dx, dy) = (bx - ax, by - ay);
        let l2 = (dx * dx + dy * dy).max(1e-9);
        for y in (ay.min(by) - r - 1.0).floor() as i64..=(ay.max(by) + r + 1.0).ceil() as i64 {
            for x in (ax.min(bx) - r - 1.0).floor() as i64..=(ax.max(bx) + r + 1.0).ceil() as i64 {
                let (x, y) = (x as f64, y as f64);
                let t = (((x - ax) * dx + (y - ay) * dy) / l2).clamp(0.0, 1.0);
                let d = (x - ax - dx * t).hypot(y - ay - dy * t);
                let v = (r + 0.5 - d).clamp(0.0, 1.0);
                if v > 0.0 {
                    pic.put(x, y, col, a * v);
                }
            }
        }
    }

    // where the plants stand: drawn here, or listed for the client (`grow`)
    fn forest_trees(&self, mut f: impl FnMut(usize, u8, f64, f64)) {
        let cv = self.cv;
        self.grid(25.0, 21.0, |k, r, px, py, _, _| {
            if !self.is_forest(k) {
                return;
            }
            let dv = f64::from(cv.vd[k]) / 255.0;
            let d = if self.swamp_t(k) { dv.max(0.75) } else { dv };
            if r > 0.045 + 0.5 * js::pow(d, 1.6) + 0.125 {
                return;
            }
            let form = if cv.v[k] == V_KRUMM {
                F_CONIFER
            } else {
                cv.f[k]
            };
            f(k, form, px, py);
        });
    }
    fn lone_trees(&self, mut f: impl FnMut(usize, f64, f64)) {
        self.grid(25.0, 31.0, |k, r, px, py, _, _| {
            if !(self.is_forest(k) || r > 0.875 * f64::from(self.cv.t[k]) / 255.0) {
                f(k, px, py);
            }
        });
    }
    fn shrubs(&self, mut f: impl FnMut(usize, f64, f64)) {
        self.grid(20.0, 41.0, |k, r, px, py, _, _| {
            let d = f64::from(self.cv.vd[k]) / 255.0;
            if self.cv.v[k] == V_SCRUB && r < 0.035 + 0.35 * js::pow(d, 1.5) {
                f(k, px, py);
            }
        });
    }
    /// (`f` is also told whether the tuft takes the colour of the shrubs of its cell)
    fn tussocks(&self, mut f: impl FnMut(usize, bool, f64, f64)) {
        self.grid(30.0, 51.0, |k, r, px, py, _, _| {
            let v = self.cv.v[k];
            if (v == V_STEPPE || v == V_TUNDRA || v == V_HEATH)
                && r <= 0.125 + 0.475 * f64::from(self.cv.vd[k]) / 255.0
            {
                f(k, r * 97.0 % 1.0 < 0.5, px, py);
            }
        });
    }
    fn island_trees(&self, mut f: impl FnMut(usize, f64, f64)) {
        if self.cv.wet.is_some() {
            self.grid(23.0, 167.0, |k, r, px, py, _, _| {
                if self.wet_part(k) == 3 && r <= 0.7 {
                    f(k, px, py);
                }
            });
        }
    }

    /// Every plant's symbol, for the client (`draw::plants`): the same places, species and delays
    /// as painted here.
    pub(super) fn grow(&self) -> Grown {
        let mut out = Grown::new();
        let Some(ssn) = self.ssn else { return out };
        let cv = self.cv;
        let side = |v: f64| {
            let v = (v / self.px as f64 * 65535.0).round();
            (v.clamp(0.0, 65535.0) as u16).to_le_bytes()
        };
        // (the lowest first: the trees stand over the shrubs, and both over the stones)
        let mut stone = |s: &tint::Stone, x: f64, y: f64, r: f64| {
            out.extend(side(x));
            out.extend(side(y));
            out.extend([s.row, (r * 100.0).round() as u8, S_STONE, 0]);
        };
        let face = self.faces();
        self.pebbles(&mut stone);
        self.stones(&face, &mut stone);
        self.talus(&face, &mut stone);
        self.mounds(&mut stone);
        // (the numbers of the draws are those of `tree_sym` and `bush_at`)
        let mut add = |k: usize, px: f64, py: f64, form0: u8, lone: bool, none: u8, bush: bool| {
            let (wx, wy) = (self.wxp(px), self.wyp(py));
            let (wi, wj) = (js::round(wx * 1e4), js::round(wy * 1e4));
            let (s1, s2, s3) = if bush {
                (178.0, 179.0, 180.0)
            } else {
                (174.0, 175.0, 180.0)
            };
            let list = if bush { &cv.shrub } else { &cv.stand };
            let stand = list.as_ref().map_or(0, |s| s[k]);
            let mut form = form0;
            let mut row = none;
            if stand != 0
                && form0 != S_THORN
                && none != tint::R_TUSSOCK
                && let Some(t) = ssn.pick_at(stand, hash(wi, wj, s1), bush)
            {
                row = if bush {
                    tint::bush_row(ssn, t)
                } else {
                    form = match ssn.species().0[t].form {
                        F_CONIFER => S_CONIFER,
                        F_TROPICAL => S_TROPICAL,
                        _ if lone => S_LONE,
                        _ => S_BROADLEAF,
                    };
                    tint::tree_row(t)
                };
            }
            let late = tint::days(tint::late(self.delay_at(k, wx, wy)))
                + ssn.rule.days_plant * (hash(wi, wj, s2) - 0.5);
            out.extend(side(px));
            out.extend(side(py));
            let u = hash(wi, wj, s3);
            out.extend([row, tint::own(late), form, (u * 255.0) as u8]);
        };
        let of = |f: u8, lone: bool| match f {
            F_CONIFER => (S_CONIFER, tint::R_TREE),
            F_TROPICAL => (S_TROPICAL, tint::R_TROPICAL),
            F_THORN => (S_THORN, tint::R_THORN),
            _ if lone => (S_LONE, tint::R_LONE),
            _ => (S_BROADLEAF, tint::R_TREE),
        };
        self.tussocks(|k, shrub, px, py| {
            let none = if shrub && cv.shrub.as_ref().is_some_and(|s| s[k] != 0) {
                tint::R_SHRUB
            } else {
                tint::R_TUSSOCK
            };
            add(k, px, py, S_TUSSOCK, false, none, true);
        });
        self.shrubs(|k, px, py| add(k, px, py, S_SHRUB, false, tint::R_SHRUB, true));
        self.lone_trees(|k, px, py| {
            let (form, none) = of(cv.f[k], true);
            add(k, px, py, form, true, none, false);
        });
        self.island_trees(|k, px, py| add(k, px, py, S_LONE, true, tint::R_ISLAND, false));
        self.forest_trees(|k, form, px, py| {
            let (form, none) = of(form, false);
            add(k, px, py, form, false, none, false);
        });
        out
    }

    /// Everything drawn over the ground colours.
    pub(super) fn marks(&self, pic: &mut Pic) {
        let cv = self.cv;
        let (sc, km_px, scale, n, pn, mpx) =
            (self.sc, self.km_px, self.scale, self.n, self.px, self.mpx);
        let pf = pn as f64;
        let mut tk = super::Tick::new();
        // forest trees
        let plants = !self.opts.live;
        if plants {
            self.forest_trees(|k, form, px, py| self.tree_sym(pic, px, py, form, false, k));
        }
        tk.at("forest trees");
        // mangrove: a crown over two arched stilt roots; mudflats dotted; the fringing reef
        {
            let mg: Rgb = [63.0, 110.0, 74.0];
            let u = sc * 0.5;
            let q = |pic: &mut Pic, ax: f64, ay: f64, cx: f64, cy: f64, bx: f64, by: f64| {
                let (mut px0, mut py0) = (ax, ay);
                for t in 1..=6 {
                    let s = f64::from(t) / 6.0;
                    let (a, b, c2) = ((1.0 - s) * (1.0 - s), 2.0 * s * (1.0 - s), s * s);
                    let (x, y) = (a * ax + b * cx + c2 * bx, a * ay + b * cy + c2 * by);
                    pic.line(px0, py0, x, y, mg, 0.85);
                    px0 = x;
                    py0 = y;
                }
            };
            self.grid(40.0, 795.0, |k, r, px, py, _, _| {
                if cv.v[self.lo(k)] != V_MANG || r > 0.75 {
                    return;
                }
                let (x, y) = (px - 2.2 * u, py + 1.6 * u);
                q(pic, x, y, x + u, y - 2.6 * u, x + 2.2 * u, y - 1.6 * u);
                q(
                    pic,
                    x + 2.2 * u,
                    y - 1.6 * u,
                    x + 3.4 * u,
                    y - 2.6 * u,
                    x + 4.4 * u,
                    y,
                );
            });
            self.grid(20.0, 796.0, |k, r, px, py, _, _| {
                if cv.g[self.lo(k)] == G_MUD && cv.v[self.lo(k)] != V_MANG && r < 0.3 {
                    pic.disc(px, py, 0.45 * sc, [168.0, 156.0, 130.0], 0.8);
                }
            });
            if let Some(co) = &cv.co {
                for j in 0..n {
                    for i in 0..n {
                        if co[j * n + i] != 3
                            || hash(
                                i as f64 + js::round(cv.x0 * 50.0),
                                j as f64 + js::round(cv.y0 * 50.0),
                                797.0,
                            ) > 0.45
                        {
                            continue;
                        }
                        pic.disc(
                            (i as f64 + 0.5) * scale,
                            (j as f64 + 0.5) * scale,
                            0.75 * sc,
                            [201.0, 143.0, 122.0],
                            0.9,
                        );
                    }
                }
            }
        }
        tk.at("mangrove, reef");
        // scattered trees
        if plants {
            self.lone_trees(|k, px, py| self.tree_sym(pic, px, py, cv.f[k], true, k));
        }
        if plants {
            self.mounds(&mut |s, x, y, r| self.painted(pic, s, x, y, r));
        }
        // shrubs on scrub
        if plants {
            self.shrubs(|k, px, py| {
                let col = self.bush_at(k, px, py).unwrap_or(c::SHRUB);
                pic.disc(px, py, sc * 0.85, col, 0.9);
            });
        }
        // tussocks
        if plants {
            self.tussocks(|k, shrub, px, py| {
                let s = 1.3 * sc;
                let bush = if shrub { self.bush_at(k, px, py) } else { None };
                let col = bush.unwrap_or(c::TUSSOCK);
                self.stroke(pic, px - s, py - s * 0.8, px, py + s * 0.1, col, 1.0);
                self.stroke(pic, px, py + s * 0.1, px + s, py - s * 0.8, col, 1.0);
            });
        }
        // tropical swamp forest: short blue dashes in aligned rows
        {
            // (paper: rows four times apart, dashes 3 px at least)
            let pk = if self.opts.paper { 4.0 } else { 1.0 };
            let (ys, xs) = (0.018 * pk, 0.03 * pk);
            let (rj0, rj1) = (
                (cv.y0 / ys).floor() - 1.0,
                ((cv.y0 + self.count) / ys).ceil() + 1.0,
            );
            for row in steps_lt(rj0, rj1, 1.0) {
                let wy = row * ys;
                let off = ((row % 2.0) + 2.0) % 2.0 * xs / 2.0;
                for i in steps_lt(
                    (cv.x0 / xs).floor() - 1.0,
                    ((cv.x0 + self.count) / xs).ceil() + 1.0,
                    1.0,
                ) {
                    if hash(row, i, 199.0) >= 0.85 {
                        continue;
                    }
                    let wx = i * xs + off + (hash(row, i, 198.0) - 0.5) * 0.0075;
                    let (px, py) = (self.pxw(wx), self.pyw(wy));
                    if px < 0.0 || py < 0.0 || px >= pf || py >= pf {
                        continue;
                    }
                    let k = self.cell_at(px, py);
                    if self.is_water(k) || !self.swamp_t(k) {
                        continue;
                    }
                    let hl = (0.01 / km_px).max(if pk > 1.0 { 1.5 } else { 0.0 });
                    pic.line(px - hl, py, px + hl, py, [79.0, 134.0, 192.0], 0.6);
                }
            }
        }
        tk.at("tussocks, shrubs, swamp");
        // wetlands: tree dots on the islands, blue dashes over the marsh
        if cv.wet.is_some() {
            if plants {
                self.island_trees(|_, px, py| {
                    pic.disc(px, py, 1.2 * sc, [79.0, 122.0, 64.0], 0.9);
                });
            }
            let pk = if self.opts.paper { 4.0 } else { 1.0 };
            let (ys, xs) = (0.022 * pk, 0.035 * pk);
            let (rj0, rj1) = (
                (cv.y0 / ys).floor() - 1.0,
                ((cv.y0 + self.count) / ys).ceil() + 1.0,
            );
            for row in steps_lt(rj0, rj1, 1.0) {
                let wy = row * ys;
                let off = ((row % 2.0) + 2.0) % 2.0 * xs / 2.0;
                for i in steps_lt(
                    (cv.x0 / xs).floor() - 1.0,
                    ((cv.x0 + self.count) / xs).ceil() + 1.0,
                    1.0,
                ) {
                    if hash(row, i, 169.0) >= 0.8 {
                        continue;
                    }
                    let wx = i * xs + off + (hash(row, i, 168.0) - 0.5) * 0.01;
                    let (px, py) = (self.pxw(wx), self.pyw(wy));
                    if px < 0.0 || py < 0.0 || px >= pf || py >= pf {
                        continue;
                    }
                    let k = self.cell_at(px, py);
                    if self.is_water(k) || self.wet_part(k) != 1 {
                        continue;
                    }
                    let hl = (0.008 / km_px).max(if pk > 1.0 { 1.5 } else { 0.0 });
                    pic.line(px - hl, py, px + hl, py, [94.0, 147.0, 196.0], 1.0);
                }
            }
        }
        tk.at("wetlands");
        // marsh marks
        self.grid(45.0, 61.0, |k, r, px, py, _, _| {
            let (g, v) = (cv.g[k], cv.v[k]);
            if !(g == G_MARSH || g == G_BOG || v == V_REEDS)
                || self.swamp_t(k)
                || self.wet_part(k) != 0
                || r > 0.45
            {
                return;
            }
            let s = sc;
            self.stroke(pic, px - 3.0 * s, py, px + 3.0 * s, py, c::MARSH_SYM, 1.0);
            self.stroke(
                pic,
                px - 1.5 * s,
                py - 2.4 * s,
                px - 1.5 * s,
                py,
                c::MARSH_SYM,
                1.0,
            );
            self.stroke(
                pic,
                px + 1.5 * s,
                py - 2.4 * s,
                px + 1.5 * s,
                py,
                c::MARSH_SYM,
                1.0,
            );
            self.stroke(pic, px, py - 3.2 * s, px, py, c::MARSH_SYM, 1.0);
        });
        // karst pavement joints along the strike
        self.grid(45.0, 91.0, |k, r, px, py, _, _| {
            if cv.g[k] != G_LAP || r > 0.55 {
                return;
            }
            let a =
                cv.strike.as_ref().map_or(PI / 2.0, |s| f64::from(s[k])) + (r / 0.55 - 0.5) * 0.25;
            let h = 2.4 * sc;
            self.stroke(
                pic,
                px - js::cos(a) * h,
                py - js::sin(a) * h,
                px + js::cos(a) * h,
                py + js::sin(a) * h,
                [142.0, 133.0, 119.0],
                0.75,
            );
        });
        if plants {
            self.pebbles(&mut |s, x, y, r| self.painted(pic, s, x, y, r));
        }
        // a serac block: an angular broken slab, longer across the flow
        let block = |pic: &mut Pic, px: f64, py: f64, r: f64, h: f64, ux: f64, uy: f64| {
            let hk = js::round(h * 1e4);
            let nn = 3.0 + (h * 3.0).floor() % 3.0;
            let el = 1.3 + 1.2 * hash(hk, 3.0, 625.0);
            let tw = (hash(hk, 4.0, 626.0) - 0.5) * 0.9;
            let (ca, sa) = (js::cos(tw), js::sin(tw));
            let (ax, ay) = (-uy * ca - ux * sa, ux * ca - uy * sa);
            let (mut qx, mut qy, mut fx, mut fy) = (0.0, 0.0, 0.0, 0.0);
            let mut t = 0.0;
            while t <= nn {
                let tm = t % nn;
                let a = tm / nn * 6.283 + h * 2.1 + (hash(tm, hk, 627.0) - 0.5) * 1.1;
                let rr = r * (0.55 + 0.7 * hash(tm, hk, 616.0));
                let (cc, dd) = (js::cos(a) * rr * el, js::sin(a) * rr);
                let (x, y) = (px + ax * cc + ux * dd, py + ay * cc + uy * dd);
                if t == 0.0 {
                    fx = x;
                    fy = y;
                }
                if t > 0.0 {
                    let (ex, ey) = if t == nn { (fx, fy) } else { (x, y) };
                    pic.line(qx, qy, ex, ey, [94.0, 143.0, 180.0], 0.85);
                }
                qx = x;
                qy = y;
                t += 1.0;
            }
        };
        // seracs
        self.grid(14.0, 87.0, |k, r, px, py, wx, wy| {
            let fall = cv.g[k] == G_ICEFALL;
            if !fall && cv.g[k] != G_ICE {
                return;
            }
            let d = self.patch(wx, wy, 621.0);
            let mut want = if fall { 0.25 + 0.6 * d } else { 0.0 };
            if !fall {
                let gx = (self.hp(px + 2.0, py) - self.hp(px - 2.0, py)) / (4.0 * km_px);
                let gy = (self.hp(px, py + 2.0) - self.hp(px, py - 2.0)) / (4.0 * km_px);
                let s = js::hypot(gx, gy);
                want = ((s - 0.18) / 0.3).clamp(0.0, 1.0) * ((d - 0.45) / 0.55).max(0.0) * 0.5;
            }
            let gx = self.hp(px + 3.0, py) - self.hp(px - 3.0, py);
            let gy = self.hp(px, py + 3.0) - self.hp(px, py - 3.0);
            let gl0 = js::hypot(gx, gy);
            let gl = if gl0 != 0.0 { gl0 } else { 1.0 };
            let (ux, uy) = (-gx / gl, -gy / gl);
            let along = (wx * ux + wy * uy) * 1000.0;
            let band = 0.5
                + 0.5
                    * js::sin(
                        along / (25.0 + 20.0 * self.patch(wx, wy, 628.0)) * 6.283
                            + 9.0 * self.patch(wx, wy, 629.0),
                    );
            want *= 0.15 + 1.1 * band * band;
            if r > want {
                return;
            }
            let z = hash(js::round(wx * 300.0), js::round(wy * 300.0), 617.0);
            block(
                pic,
                px,
                py,
                (0.5 + 2.2 * z * z * z + 0.7 * self.patch(wx, wy, 622.0)) * sc,
                r * 1.9 + z,
                ux,
                uy,
            );
        });
        // the rubble of a covered tongue
        self.grid(15.0, 93.0, |k, r, px, py, wx, wy| {
            if !self.tongue(k) || r > 0.3 {
                return;
            }
            let a = r * 21.0;
            let l = (1.2 + 1.2 * hash(js::round(wx * 300.0), js::round(wy * 300.0), 619.0)) * sc;
            pic.line(
                px - l * js::cos(a),
                py - l * js::sin(a),
                px + l * js::cos(a),
                py + l * js::sin(a),
                c::MORAINE_DOT,
                0.7,
            );
        });
        self.grid(8.0, 97.0, |k, r, px, py, wx, wy| {
            if !self.tongue(k) || r > 0.05 + 0.4 * js::pow(self.patch(wx, wy, 623.0), 2.0) {
                return;
            }
            pic.disc(
                px,
                py,
                (0.4 + 0.4 * hash(js::round(wx * 300.0), js::round(wy * 300.0), 624.0)) * sc,
                c::CREV,
                0.9,
            );
        });
        // crevasses
        self.grid(40.0, 89.0, |k, r, px, py, wx, wy| {
            if cv.g[k] != G_ICE {
                return;
            }
            let gx = (self.hp(px + 2.0, py) - self.hp(px - 2.0, py)) / (4.0 * km_px);
            let gy = (self.hp(px, py + 2.0) - self.hp(px, py - 2.0)) / (4.0 * km_px);
            let s = js::hypot(gx, gy);
            if s < 0.25 || r > (s - 0.25) / 0.5 * 0.7 {
                return;
            }
            let (i, j) = (js::round(wx * 25.0), js::round(wy * 25.0));
            let l = (3.0 + 4.0 * hash(i, j, 90.0)) * sc;
            let (ux, uy) = (gx / s, gy / s);
            let (mut qx, mut qy) = (px - uy * l, py + ux * l);
            for t in 1..=6 {
                let f = f64::from(t) / 6.0 * 2.0 - 1.0;
                let bx = px + uy * l * f + ux * 1.5 * sc * (1.0 - f * f);
                let by = py - ux * l * f + uy * 1.5 * sc * (1.0 - f * f);
                pic.line(qx, qy, bx, by, c::CREV, 0.7);
                qx = bx;
                qy = by;
            }
        });
        tk.at("ground symbols");
        // ice-wedge polygons
        {
            let st = 0.04;
            let hj = |i: f64, j: f64, s: f64| {
                let v = js::sin(i * 127.1 + j * 311.7 + s * 74.7) * 43758.5453;
                v - v.floor()
            };
            for py in self.win[1]..self.win[3] {
                for px in self.win[0]..self.win[2] {
                    let (fpx, fpy) = (px as f64, py as f64);
                    let k = self.cell_at(fpx, fpy);
                    if cv.g[k] != G_POLY {
                        continue;
                    }
                    let (wx, wy) = (self.wxp(fpx), self.wyp(fpy));
                    let (i0, j0) = ((wx / st).floor(), (wy / st).floor());
                    let (mut d1, mut d2) = (1e9, 1e9);
                    for dj in -1..=1 {
                        for di in -1..=1 {
                            let (i, j) = (i0 + f64::from(di), j0 + f64::from(dj));
                            let sx = (i + 0.15 + 0.7 * hj(i, j, 1.0)) * st;
                            let sy = (j + 0.15 + 0.7 * hj(i, j, 2.0)) * st;
                            let d = js::hypot(wx - sx, wy - sy);
                            if d < d1 {
                                d2 = d1;
                                d1 = d;
                            } else if d < d2 {
                                d2 = d;
                            }
                        }
                    }
                    if d2 - d1 < 1.2 * km_px {
                        pic.put(fpx, fpy, c::POLY_LINE, 0.35);
                    }
                }
            }
        }
        tk.at("polygons");
        // landforms: rocky crests, tor stacks, boulders
        if let Some(lf) = &cv.lf {
            let lc: Rgb = [106.0, 98.0, 90.0];
            let to_px = |p: [f64; 2]| (self.ptx(p[0]), self.pty(p[1]));
            // the rock strokes keep to the width of the crest: on a small-scale map they shrink
            // to a few broken touches
            let sr = sc.min(0.012 / km_px).max(0.3 * sc);
            // (and stand further apart and paler there, so they never close up into a dark line)
            let small = 1.0 - sr / sc;
            let (gap, ink) = (sc * (1.0 + 0.5 * small), 1.0 - 0.4 * small);
            for (kind, side, pts) in &lf.crests {
                let kind = *kind;
                let mut acc = 0.0;
                let on_rock = |x: f64, y: f64| {
                    [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
                        .iter()
                        .any(|&(dx, dy)| {
                            let g = cv.g[self.lo(self.cell_at(x + dx * scale, y + dy * scale))];
                            g == G_ROCK || g == G_SCREE
                        })
                };
                for i in 1..pts.len() {
                    let (ax, ay) = to_px(pts[i - 1]);
                    let (bx, by) = to_px(pts[i]);
                    if !on_rock((ax + bx) / 2.0, (ay + by) / 2.0) {
                        acc = 0.0;
                        continue;
                    }
                    // a natural broken crest (user, 22 Dec: no line running along a ridge):
                    // short bent strokes of rock down both faces, uneven and set off the crest,
                    // longer and closer on the steep side, with now and then a short piece of
                    // the edge itself; gathered in outcrops, thick, thin or missing
                    let l = js::hypot(bx - ax, by - ay).max(1e-6);
                    acc += l;
                    let h = |q: f64| hash(i as f64 + 0.37 * kind as f64, pts.len() as f64, q);
                    let mass = hash((i / 6) as f64, pts.len() as f64, 574.0);
                    if acc < (0.9 + 1.4 * h(572.0) + 1.2 * (1.0 - mass)) * gap {
                        continue;
                    }
                    acc = 0.0;
                    if mass < 0.18 {
                        continue;
                    }
                    let (tx, ty) = ((bx - ax) / l, (by - ay) / l);
                    let steep = if kind == 1 { -side } else { *side };
                    let (nx, ny) = (-ty * steep, tx * steep);
                    let mut stroke = |face: f64, down: f64, len: f64, q: f64| {
                        let off = down + (h(q) - 0.3) * 2.2 * sr;
                        let lean = (h(q + 1.0) - 0.5) * 1.7;
                        let (x0, y0) = (bx + nx * face * off, by + ny * face * off);
                        let (mx, my) = (
                            x0 + (nx * face + tx * lean) * 0.5 * len,
                            y0 + (ny * face + ty * lean) * 0.5 * len,
                        );
                        let bend = (h(q + 2.0) - 0.5) * 2.2;
                        let (x1, y1) = (
                            mx + (nx * face + tx * bend) * 0.5 * len,
                            my + (ny * face + ty * bend) * 0.5 * len,
                        );
                        pic.line(x0, y0, mx, my, lc, 0.85 * ink);
                        pic.line(mx, my, x1, y1, lc, 0.65 * ink);
                    };
                    let big = (0.5 + 1.1 * mass) * sr;
                    stroke(1.0, 0.0, (1.4 + 4.2 * h(571.0) * h(575.0)) * big, 573.0);
                    if h(576.0) < 0.4 + 0.4 * mass {
                        stroke(-1.0, 0.0, (1.0 + 2.4 * h(577.0)) * big, 578.0);
                    }
                    // a second row lower on the steep face of the thick outcrops
                    if mass > 0.55 && h(584.0) < 0.75 {
                        stroke(
                            1.0,
                            (2.5 + 2.5 * h(585.0)) * sr,
                            (1.2 + 2.2 * h(586.0)) * sr,
                            587.0,
                        );
                    }
                    if h(581.0) < 0.35 * mass {
                        let (o, e) = ((h(582.0) - 0.5) * 1.6 * sr, (1.2 + 1.6 * h(583.0)) * sr);
                        let (cx, cy) = (bx + nx * o, by + ny * o);
                        pic.line(
                            cx - tx * e,
                            cy - ty * e,
                            cx + (tx + 0.3 * nx) * e,
                            cy + (ty + 0.3 * ny) * e,
                            lc,
                            0.9 * ink,
                        );
                    }
                }
            }
            for &[x, y, r] in &lf.stacks {
                let (cx, cy) = to_px([x, y]);
                let rr = (1.8 * sc).max(r * 0.7 / km_px);
                pic.disc(cx, cy, rr, [216.0, 210.0, 200.0], 1.0);
                pic.ring(cx, cy, rr, [63.0, 58.0, 53.0], 0.9);
            }
            for &[x, y, s] in &lf.boulders {
                let (cx, cy) = to_px([x, y]);
                let r = 0.9f64.max((0.6 + s / 4.0) * sc);
                pic.tri(cx, cy + r * 0.6, r / 2.2, [74.0, 67.0, 60.0], 1.0);
            }
            self.grid(28.0, 590.0, |k, r, px, py, _, _| {
                if self.is_water(k) || self.is_forest(k) || cv.g[self.lo(k)] != 3 || r > 0.3 {
                    return;
                }
                pic.tri(px, py, (0.35 + 0.35 * r) * sc, [74.0, 67.0, 60.0], 1.0);
            });
        }
        // earth pinnacles
        if let Some(bad) = &cv.bad {
            self.grid(26.0, 3370.0, |k, r, px, py, _, _| {
                if self.is_water(k) || self.is_ice(k) || bad[self.lo(k)] != 7 || r > 0.5 {
                    return;
                }
                let h = (3.4 + 5.0 * r) * sc;
                let w = (1.1 + 0.9 * r) * sc;
                let ink: Rgb = [112.0, 98.0, 84.0];
                for t in steps(0.0, 1.0, 0.25) {
                    pic.line(
                        px + w * t * 0.8,
                        py,
                        px,
                        py - h * (1.0 - t),
                        [150.0, 138.0, 122.0],
                        0.5,
                    );
                }
                pic.line(px - w, py, px, py - h, ink, 0.7);
                pic.line(px + w, py, px, py - h, ink, 0.95);
            });
        }
        tk.at("landforms, pinnacles");
        self.rock(pic);
        tk.at("rock and cliffs");
        self.waters(pic);
        tk.at("water, places");
        let _ = (mpx, n);
    }

    /// Where the map draws cliffs, pixel by pixel (1: a cliff): steep rock, along its ribs, and
    /// ledges, without the smallest patches. The walk stops at these too (`cliffs`).
    pub(super) fn faces(&self) -> Vec<u8> {
        let cv = self.cv;
        let (km_px, scale, pn, mpx) = (self.km_px, self.scale, self.px, self.mpx);
        let mut tk = super::Tick::new();
        let hs = |x: f64, y: f64| self.hp(x, y);
        let grad = |x: f64, y: f64| {
            (
                (hs(x + 1.0, y) - hs(x - 1.0, y)) / (2.0 * km_px),
                (hs(x, y + 1.0) - hs(x, y - 1.0)) / (2.0 * km_px),
            )
        };
        let cap_near = |px: f64, py: f64| -> Option<f64> {
            let (cl, cap) = (cv.cl.as_ref()?, cv.cap.as_ref()?);
            for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                let k2 = self.cell_at(px + dx * scale, py + dy * scale);
                if cl[k2] != 0 {
                    return Some(f64::from(cap[k2]));
                }
            }
            None
        };
        let turns: [(f64, f64); 8] = std::array::from_fn(|t| {
            let a = t as f64 * PI / 4.0;
            (js::cos(a), js::sin(a))
        });
        let raw = super::fill(pn, self.par, [0, 1, pn, pn - 1], 0f32, |py, row| {
            for px in 1..pn - 1 {
                if !self.steep(px, py) {
                    continue;
                }
                let (x, y) = (px as f64, py as f64);
                let k = self.cell_at(x, y);
                if self.is_water(k) || self.is_ice(k) {
                    continue;
                }
                let (gx, gy) = grad(x, y);
                let sl = js::hypot(gx, gy);
                let g0 = cv.g[self.lo(k)];
                let rocky = g0 == G_ROCK || g0 == G_SCREE;
                let alp = cv.a[k] > 64;
                let mut fk = 1.0;
                if rocky && sl >= 0.8 {
                    let r = 60.0 / mpx;
                    let h0 = hs(x, y);
                    let mut m = 0.0;
                    for (c, s) in turns {
                        m += hs(x + c * r, y + s * r);
                    }
                    let cvx = (h0 - m / 8.0) * 1000.0;
                    let cf = (cvx / 5.0).clamp(-1.0, 1.0);
                    let (ux, uy) = (gx / sl, gy / sl);
                    let (wx, wy) = (self.wxp(x), self.wyp(y));
                    let rib = fbm(
                        (-wx * uy + wy * ux) / 0.05,
                        (wx * ux + wy * uy) / 0.2,
                        2951.0,
                        2,
                    );
                    fk = (1.0 - 0.3 * cf) * (0.7 + 0.7 * rib);
                }
                if (rocky && sl >= (if alp { 1.15 } else { 1.2 }) * fk)
                    || (sl >= 0.55 && cap_near(x, y).is_some_and(|c| hs(x, y) <= c + 0.0015))
                {
                    row[px] = 1.0;
                }
            }
        });
        tk.at("  raw face");
        let rad = 1usize.max(js::round(5.0 / mpx) as usize);
        let all = [0, 0, pn, pn];
        let sm = if raw.iter().all(|&v| v == 0.0) {
            raw
        } else {
            let once = box2(|q| raw[q], pn, rad, true, self.par, all);
            box2(|q| once[q], pn, rad, true, self.par, all)
        };
        let mut face: Vec<u8> = sm.iter().map(|&v| u8::from(v >= 0.5)).collect();
        tk.at("  face blur");
        // drop specks: faces under ~40 m across
        {
            let mut lab = vec![0i32; pn * pn];
            let min_a = js::pow(40.0 / mpx, 2.0) * 0.5;
            let mut nl = 0i32;
            let mut keep = vec![0u8];
            for q0 in 0..pn * pn {
                if face[q0] == 0 || lab[q0] != 0 {
                    continue;
                }
                let mut st = vec![q0];
                let mut cnt = 0usize;
                nl += 1;
                lab[q0] = nl;
                while let Some(q) = st.pop() {
                    cnt += 1;
                    let (x, y) = ((q % pn) as i64, (q / pn) as i64);
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (a, b) = (x + dx, y + dy);
                        if a < 0 || b < 0 || a >= pn as i64 || b >= pn as i64 {
                            continue;
                        }
                        let q2 = b as usize * pn + a as usize;
                        if face[q2] != 0 && lab[q2] == 0 {
                            lab[q2] = nl;
                            st.push(q2);
                        }
                    }
                }
                keep.push(u8::from(cnt as f64 >= min_a));
            }
            for q in 0..pn * pn {
                face[q] = u8::from(face[q] != 0 && keep[lab[q] as usize] != 0);
            }
        }
        tk.at("  specks");
        face
    }

    /// Whether a cliff face (`faces`) covers a point of the picture.
    fn on_face(&self, face: &[u8], x: f64, y: f64) -> bool {
        // (the pixel `js::round` gives)
        if !(x >= -0.5 && y >= -0.5) {
            return false;
        }
        let near = |v: f64| {
            let i = v as u32;
            i as usize + usize::from(v - f64::from(i) >= 0.5)
        };
        let (x, y) = (near(x), near(y));
        x < self.px && y < self.px && face[y * self.px + x] == 1
    }

    /// The fall of the ground round a point: km of height a km, across and down.
    fn fall(&self, x: f64, y: f64) -> (f64, f64) {
        (
            (self.hp(x + 1.0, y) - self.hp(x - 1.0, y)) / (2.0 * self.km_px),
            (self.hp(x, y + 1.0) - self.hp(x, y - 1.0)) / (2.0 * self.km_px),
        )
    }

    /// The stones of rock and scree.
    fn stones(&self, face: &[u8], f: Stones) {
        let (cv, sc) = (self.cv, self.sc);
        let stone = &tint::STONES[0];
        // (those rolling down stop at the water: 26 Dec)
        let afloat =
            |x: f64, y: f64| !self.opts.js && matches!(cv.w[self.cell_at(x, y)], 3 | 4 | 6 | 7);
        let p1 = (self.px - 1) as f64;
        self.grid(18.0, 117.0, |k, r, px, py, wx, wy| {
            let g = cv.g[self.lo(k)];
            if !(g == G_ROCK || g == G_SCREE) || self.is_ice(k) || self.on_face(face, px, py) {
                return;
            }
            let (i, j) = (js::round(wx * 1000.0 / 3.0), js::round(wy * 1000.0 / 3.0));
            let hh = |s3: f64| hash(i, j, s3);
            let (gx, gy) = (
                self.hp(px + 1.0, py) - self.hp(px - 1.0, py),
                self.hp(px, py + 1.0) - self.hp(px, py - 1.0),
            );
            let gl = js::hypot(gx, gy);
            if g == G_SCREE && gl > 1e-9 {
                if r > 0.3 {
                    return;
                }
                let (ux, uy) = (-gx / gl, -gy / gl);
                let nn = 3.0 + (hh(1.0) * 3.0).floor();
                let gap = (1.4 + hh(2.0)) * sc;
                for t in steps_lt(0.0, nn, 1.0) {
                    let w = (hh(10.0 + t) - 0.5) * 0.8 * sc;
                    let (x, y) = (px + ux * gap * t - uy * w, py + uy * gap * t + ux * w);
                    if afloat(x, y) {
                        break;
                    }
                    f(stone, x, y, 0.3 + 0.4 * hh(20.0 + t));
                }
                return;
            }
            let (gx, gy) = self.fall(js::round(px).clamp(0.0, p1), js::round(py).clamp(0.0, p1));
            if f64::from(js::hypot(gx, gy) as f32) < S85 {
                if r > 0.22 {
                    return;
                }
                let nn = 2.0 + (hh(1.0) * 3.0).floor();
                for t in steps_lt(0.0, nn, 1.0) {
                    let a = hh(10.0 + t) * 6.283;
                    let d = hh(20.0 + t) * 2.2 * sc;
                    let (x, y) = (px + js::cos(a) * d, py + js::sin(a) * d);
                    if afloat(x, y) {
                        continue;
                    }
                    f(stone, x, y, 0.3 + 0.45 * hh(30.0 + t));
                }
            }
        });
    }

    /// The talus below the cliff faces.
    fn talus(&self, face: &[u8], f: Stones) {
        let mpx = self.mpx;
        self.grid(9.0, 103.0, |k, r, px, py, _, _| {
            if self.on_face(face, px, py) || self.is_ice(k) || self.is_forest(k) {
                return;
            }
            let (gx, gy) = self.fall(px, py);
            let sl = js::hypot(gx, gy);
            if sl < 0.2 {
                return;
            }
            let (ux, uy) = (gx / sl, gy / sl);
            let mut hit = -1.0;
            let mut t = 1.0;
            while t < 50.0 / mpx {
                if self.on_face(face, px + ux * t, py + uy * t) {
                    hit = t * mpx;
                    break;
                }
                t += 1.0;
            }
            if hit < 0.0 || r > 0.75 * (1.0 - hit / 50.0) {
                return;
            }
            f(&tint::STONES[2], px, py, 0.6);
        });
    }

    /// The termite mounds.
    fn mounds(&self, f: Stones) {
        let cv = self.cv;
        self.grid(65.0, 708.0, |k, r, px, py, _, _| {
            if cv.f[k] == F_THORN && cv.t[k] <= 38 && !self.is_water(k) && r <= 0.12 {
                f(&tint::STONES[9], px, py, 0.8);
            }
        });
    }

    /// The small stones of the grounds: lava, volcanic sand, scree, gravel beds, fans, moraines.
    fn pebbles(&self, f: Stones) {
        let cv = self.cv;
        // rough lava, volcanic sand
        self.grid(15.0, 93.0, |k, r, px, py, _, _| {
            if cv.g[k] == G_LAVA && r < 0.5 {
                f(&tint::STONES[7], px, py, 0.5);
            }
        });
        self.grid(25.0, 95.0, |k, r, px, py, _, _| {
            if cv.g[k] == G_ASH && r < 0.3 {
                f(&tint::STONES[8], px, py, 0.6);
            }
        });
        // scree dots
        self.grid(17.5, 71.0, |k, r, px, py, _, _| {
            if cv.g[k] == G_SCREE && r < 0.45 {
                f(&tint::STONES[3], px, py, DOT);
            }
        });
        self.grid(11.0, 72.0, |k, r, px, py, _, _| {
            if cv.g[k] == G_SCREE && cv.rub.as_ref().is_some_and(|rb| rb[k] != 0) && r < 0.55 {
                f(&tint::STONES[1], px, py, 0.4 + 0.5 * r);
            }
        });
        // gravel beds, fans
        self.grid(12.0, 81.0, |k, r, px, py, _, _| {
            if cv.g[k] == G_GRAVEL && r < 0.5 {
                f(&tint::STONES[4], px, py, DOT);
            }
        });
        self.grid(12.0, 83.0, |k, r, px, py, _, _| {
            if cv.g[k] == G_FAN && r < 0.5 {
                f(&tint::STONES[5], px, py, 0.35 + 0.35 * r);
            }
        });
        // moraine rubble stipple
        self.grid(9.0, 85.0, |k, r, px, py, _, _| {
            if cv.g[k] != G_MORAINE {
                return;
            }
            let lim = match &cv.rub {
                Some(rb) if self.medial[k] == 0 => 0.1 + 0.6 * f64::from(rb[k]) / 255.0,
                _ => 0.55,
            };
            if r < lim {
                f(&tint::STONES[6], px, py, DOT);
            }
        });
    }

    /// A stone on a picture; the smallest are one pixel.
    fn painted(&self, pic: &mut Pic, s: &tint::Stone, x: f64, y: f64, r: f64) {
        if r > DOT {
            pic.disc(x, y, r * self.sc, s.col, s.a);
        } else {
            pic.put(x, y, s.col, s.a);
        }
    }

    /// The pixels wanted, row by row.
    fn wanted(&self) -> impl Iterator<Item = usize> {
        let ([x0, y0, x1, y1], pn) = (self.win, self.px);
        (y0..y1).flat_map(move |y| y * pn + x0..y * pn + x1)
    }

    /// The cliffs and the noise of their rock, for the window wanted.
    fn rocks(&self) -> Rocks {
        let cv = self.cv;
        let (pn, mpx) = (self.px, self.mpx);
        let face = self.faces();
        let mut tk = super::Tick::new();
        let in_face = |x: f64, y: f64| self.on_face(&face, x, y);
        // how far the cliff goes on, pixels
        let reach = |x: f64, y: f64, vx: f64, vy: f64| {
            let mut t = 0.0;
            while t < 200.0 / mpx && in_face(x + vx * (t + 1.0), y + vy * (t + 1.0)) {
                t += 1.0;
            }
            t
        };
        let vh = |near: &mut Near, x: f64, y: f64, s3: f64| {
            let (i, j) = (x.floor(), y.floor());
            let (u, v) = (x - i, y - j);
            let (su, sv) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
            let [a, b, cc, d] = near.corners(i, j, s3);
            a + (b - a) * su + (cc - a) * sv + (a - b - cc + d) * su * sv
        };
        let fbm2 = |near: &mut [Near; 3], x: f64, y: f64, s3: f64| {
            0.55 * vh(&mut near[0], x, y, s3)
                + 0.3 * vh(&mut near[1], 2.03 * x, 2.03 * y, s3 + 7.0)
                + 0.15 * vh(&mut near[2], 4.1 * x, 4.1 * y, s3 + 13.0)
        };
        let anc = 0.04;
        // the fall direction at each anchor, with its cosine and sine (a table over the anchors of
        // this square: the same values as the JavaScript's memo, whatever the order)
        let (ia0, ja0) = ((cv.x0 / anc).floor() - 1.0, (cv.y0 / anc).floor() - 1.0);
        let na = ((self.count / anc).ceil() + 4.0) as usize;
        let theta: Vec<(f64, f64, f64)> = (0..na * na)
            .map(|q| {
                let (ia, ja) = (ia0 + (q % na) as f64, ja0 + (q / na) as f64);
                let px = self.pxw(ia * anc);
                let py = self.pyw(ja * anc);
                let (gx, gy) = self.fall(
                    px.max(1.0).min((pn - 2) as f64),
                    py.max(1.0).min((pn - 2) as f64),
                );
                let th = js::atan2(-gy, -gx);
                (th, js::cos(th), js::sin(th))
            })
            .collect();
        let th_at = |ia: f64, ja: f64| theta[(ja - ja0) as usize * na + (ia - ia0) as usize];
        // the width and the height of the cliff at each of its pixels, then their means around
        // (`rr` pixels), for the window and the pixel after it
        let rr = 1usize.max(js::round(12.0 / mpx) as usize);
        let off = |w: [usize; 4]| {
            let e = pn.saturating_sub(1);
            [w[0].max(1), w[1].max(1), w[2].min(e), w[3].min(e)]
        };
        let wide = off(self.around(rr + 2));
        let sdf = super::fill(pn, self.par, wide, (0f32, 0f32, 0f32), |py, row| {
            for px in wide[0]..wide[2] {
                if face[py * pn + px] == 0 {
                    continue;
                }
                let (x, y) = (px as f64, py as f64);
                let (gx, gy) = self.fall(x, y);
                let sl = js::hypot(gx, gy);
                if sl < 1e-6 {
                    continue;
                }
                let (ux, uy) = (-gx / sl, -gy / sl);
                let (up, dn) = (reach(x, y, -ux, -uy), reach(x, y, ux, uy));
                let hs = |x: f64, y: f64| self.hp(x, y);
                row[px] = (
                    ((up + dn + 1.0) * mpx) as f32,
                    ((hs(x - ux * up, y - uy * up) - hs(x + ux * dn, y + uy * dn)).max(0.0)
                        * 1000.0) as f32,
                    1.0,
                );
            }
        });
        tk.at("  reach");
        let edge = self.around(rr + 2);
        if sdf.iter().all(|t| t.2 == 0.0) {
            let noise = vec![(0.0, 0.0); pn * pn];
            return Rocks { face, noise };
        }
        let boxed = |f: &(dyn Fn(usize) -> f32 + Sync)| box2(f, pn, rr, false, self.par, edge);
        let (bm, bs, bd) = (
            boxed(&|q| sdf[q].2),
            boxed(&|q| sdf[q].0),
            boxed(&|q| sdf[q].1),
        );
        drop(sdf);
        tk.at("  reach boxes");
        let one = self.around(1);
        let noise = super::fill(pn, self.par, one, (0f32, 0f32), |py, row| {
            // (each of the four anchors around reads its noises along the row; from one anchor to
            // the next they start again)
            let mut near = [([Near::default(); 3], [Near::default(); 3]); 4];
            for px in one[0]..one[2] {
                let qq = py * pn + px;
                if face[qq] == 0 {
                    continue;
                }
                let mut nlq: f32;
                let (x, y) = (px as f64, py as f64);
                let b = f64::from(bm[qq]);
                let span = if b > 0.0 { f64::from(bs[qq]) / b } else { 20.0 };
                let drop = if b > 0.0 { f64::from(bd[qq]) / b } else { 20.0 };
                let f = (0.4 + 0.015 * span).clamp(0.7, 2.5);
                nlq = ((2.0 + drop / 10.0).clamp(3.0, 12.0)) as f32;
                let (wx, wy) = (self.wxp(x), self.wyp(y));
                let (fa, fb) = (wx / anc, wy / anc);
                let (ia, ja) = (fa.floor(), fb.floor());
                let (ta, tb) = (fa - ia, fb - ja);
                let kc = self.cell_at(x, y);
                let lith = cv.r[kc].min(4) as usize;
                let hik = cv.a[kc] > 64 && lith == 0;
                if !hik {
                    nlq = (f64::from(nlq) * [0.5, 1.2, 0.75, 1.0, 0.9][lith]) as f32;
                }
                let mut v = 0.0;
                for (at, (di, dj, w)) in [
                    (0.0, 0.0, (1.0 - ta) * (1.0 - tb)),
                    (1.0, 0.0, ta * (1.0 - tb)),
                    (0.0, 1.0, (1.0 - ta) * tb),
                    (1.0, 1.0, ta * tb),
                ]
                .into_iter()
                .enumerate()
                {
                    let (na, nb) = &mut near[at];
                    let (th, cos, sin) = th_at(ia + di, ja + dj);
                    let dx = (wx - (ia + di) * anc) * 1000.0;
                    let dy = (wy - (ja + dj) * anc) * 1000.0;
                    let u = dx * cos + dy * sin;
                    let q = -dx * sin + dy * cos;
                    let (oa, ob) = ((ia + di) * 3.1, (ja + dj) * 1.7);
                    let r = if hik {
                        0.75 * fbm2(na, u / (30.0 * f) + oa, q / (7.0 * f) + ob, 1201.0)
                            + 0.25 * fbm2(nb, dx / (9.0 * f), dy / (9.0 * f), 1203.0)
                    } else if lith == 0 {
                        0.7 * fbm2(na, u / (34.0 * f) + oa, q / (26.0 * f) + ob, 1211.0)
                            + 0.3 * fbm2(nb, dx / (16.0 * f), dy / (16.0 * f), 1213.0)
                    } else if lith == 1 {
                        0.8 * fbm2(na, u / (6.0 * f) + oa, q / (40.0 * f) + ob, 1221.0)
                            + 0.2 * fbm2(nb, dx / (10.0 * f), dy / (10.0 * f), 1223.0)
                    } else if lith == 2 {
                        0.7 * fbm2(na, u / (6.0 * f) + oa, q / (34.0 * f) + ob, 1231.0)
                            + 0.3 * fbm2(nb, u / (26.0 * f) + oa, q / (6.0 * f) + ob, 1233.0)
                    } else if lith == 4 {
                        let st = cv.strike.as_ref().map_or(th, |s| f64::from(s[kc]));
                        let fu = dx * js::cos(st) + dy * js::sin(st);
                        let fq = -dx * js::sin(st) + dy * js::cos(st);
                        0.8 * fbm2(na, fu / (45.0 * f) + oa, fq / (3.5 * f) + ob, 1251.0)
                            + 0.2 * fbm2(nb, dx / (12.0 * f), dy / (12.0 * f), 1253.0)
                    } else {
                        0.85 * fbm2(na, u / (25.0 * f) + oa, q / (3.5 * f) + ob, 1241.0)
                            + 0.15 * fbm2(nb, dx / (8.0 * f), dy / (8.0 * f), 1243.0)
                    };
                    v += w * r;
                }
                row[px] = (v as f32, nlq);
            }
        });
        tk.at("  rock noise");
        Rocks { face, noise }
    }

    /// Rock hatching, stones, cliffs and talus (the survey way and the IGN way).
    fn rock(&self, pic: &mut Pic) {
        let cv = self.cv;
        let (sc, pn) = (self.sc, self.px);
        let p1 = (pn - 1) as f64;
        let mut tk = super::Tick::new();
        let sp0 = |x: f64, y: f64| {
            let at = |v: f64| js::round(v).clamp(0.0, p1);
            let (gx, gy) = self.fall(at(x), at(y));
            f64::from(js::hypot(gx, gy) as f32)
        };
        let rock_at = |k: usize| {
            let g = cv.g[self.lo(k)];
            g == G_ROCK || g == G_SCREE
        };
        // the window wanted, `m` pixels at least off the edges of the picture
        let inside = |m: usize| {
            let [x0, y0, x1, y1] = self.win;
            [x0.max(m), y0.max(m), x1.min(pn - m), y1.min(pn - m)]
        };
        let Rocks { face, noise } = self.rocks.get_or_init(|| self.rocks());
        tk.at("  rocks");
        let in_face = |x: f64, y: f64| self.on_face(face, x, y);
        // rock hatching down the fall line
        let hatch = |pic: &mut Pic,
                     step: f64,
                     seed: f64,
                     f: &dyn Fn(usize, f64) -> f64,
                     col: &dyn Fn(usize) -> Rgb,
                     a0: f64| {
            self.grid(step, seed, |k, r, px, py, wx, wy| {
                if self.is_ice(k) || in_face(px, py) {
                    return;
                }
                let m = f(k, sp0(px, py));
                let (i, j) = (js::round(wx * 1000.0 / 3.0), js::round(wy * 1000.0 / 3.0));
                if m <= 0.0
                    || r > 0.6
                        * m.min(1.0)
                        * if cv.g[self.lo(k)] == G_SCREE {
                            0.5
                        } else {
                            1.0
                        }
                {
                    return;
                }
                let cc = col(k);
                let (gx, gy) = (
                    self.hp(px + 1.0, py) - self.hp(px - 1.0, py),
                    self.hp(px, py + 1.0) - self.hp(px, py - 1.0),
                );
                let gl = js::hypot(gx, gy);
                if gl < 1e-9 {
                    return;
                }
                let (ux, uy) = (-gx / gl, -gy / gl);
                let l = (0.8
                    + 3.4 * m.min(1.0) * js::pow(hash(i, j, seed + 4.0), 0.8)
                    + hash(i, j, seed + 7.0) * 1.4)
                    * sc;
                let wob = (hash(i, j, seed + 5.0) - 0.5) * 0.5;
                let (vx, vy) = (
                    ux * js::cos(wob) - uy * js::sin(wob),
                    ux * js::sin(wob) + uy * js::cos(wob),
                );
                pic.line(px, py, px + vx * l, py + vy * l, cc, a0);
                if hash(i, j, seed + 6.0) < 0.25 * m {
                    let (cx, cy) = (
                        px + vx * l * 0.5 - vy * 1.4 * sc,
                        py + vy * l * 0.5 + vx * 1.4 * sc,
                    );
                    pic.line(cx, cy, cx + vy * 2.6 * sc, cy - vx * 2.6 * sc, cc, a0);
                }
            });
        };
        let ink = |k: usize| {
            if cv.r[k] == 1 || cv.r[k] == 2 {
                c::HATCH_LIME
            } else {
                c::HATCH
            }
        };
        hatch(
            pic,
            13.0,
            91.0,
            &|k, sl| {
                if cv.g[self.lo(k)] == G_ROCK && cv.a[k] > 64 && sl <= S85 {
                    0.15 + 0.5 * ((sl - S50) / (S85 - S50)).clamp(0.0, 1.0)
                } else {
                    0.0
                }
            },
            &|_| c::HATCH_HI,
            0.4,
        );
        hatch(
            pic,
            14.0,
            95.0,
            &|k, sl| {
                if rock_at(k) {
                    (sl - S85) / (S95 - S85) * 0.9
                } else {
                    0.0
                }
            },
            &ink,
            0.45,
        );
        tk.at("  hatching");
        if !self.opts.live {
            self.stones(face, &mut |s, x, y, r| self.painted(pic, s, x, y, r));
        }
        tk.at("  stones");
        // the cliff marks, "rock" style: the edges of a noise stretched down the fall line
        const ROCKS: [Rgb; 5] = [
            [38.0, 34.0, 30.0],
            [90.0, 62.0, 42.0],
            [110.0, 74.0, 44.0],
            [52.0, 50.0, 60.0],
            [46.0, 50.0, 56.0],
        ];
        const HI: [Rgb; 5] = [
            [56.0, 52.0, 50.0],
            [78.0, 62.0, 50.0],
            [92.0, 70.0, 52.0],
            [52.0, 50.0, 60.0],
            [54.0, 58.0, 64.0],
        ];
        let ink_of = |k: usize| {
            let lith = cv.r[k].min(4) as usize;
            if cv.a[k] > 64 { HI[lith] } else { ROCKS[lith] }
        };
        {
            // (paper: a light tint over the face and a third of the edges, lighter: the faces
            // read as rock without dark blobs at 20 m a pixel)
            let paper = self.opts.paper;
            let [x0, y0, x1, y1] = inside(1);
            for py in y0..y1 {
                for px in x0..x1 {
                    let q = py * pn + px;
                    // (-1 off the cliffs)
                    let at = |q: usize| match noise[q] {
                        (_, 0.0) => -1.0,
                        (v, _) => f64::from(v),
                    };
                    let v = at(q);
                    if v < 0.0 {
                        continue;
                    }
                    if paper {
                        pic.put(px as f64, py as f64, [150.0, 140.0, 130.0], 0.22);
                    }
                    let nl = f64::from(noise[q].1) / if paper { 3.0 } else { 1.0 };
                    let lev = |x: f64| (x * nl).floor();
                    let (r1, d1) = (at(q + 1), at(q + pn));
                    if (r1 >= 0.0 && lev(r1) != lev(v)) || (d1 >= 0.0 && lev(d1) != lev(v)) {
                        let k = self.cell_at(px as f64, py as f64);
                        let gxn = (if r1 >= 0.0 { r1 } else { v }) - v;
                        let gyn = (if d1 >= 0.0 { d1 } else { v }) - v;
                        let shade = if gxn + gyn > 0.0 { 0.9 } else { 0.55 }
                            * if paper { 0.5 } else { 1.0 };
                        pic.put(px as f64, py as f64, ink_of(k), shade);
                    }
                }
            }
        }
        tk.at("  rock edges");
        if !self.opts.live {
            self.talus(face, &mut |s, x, y, r| self.painted(pic, s, x, y, r));
        }
        tk.at("  talus");
        // the top line
        let [x0, y0, x1, y1] = inside(2);
        for py in y0..y1 {
            for px in x0..x1 {
                let q = py * pn + px;
                if face[q] == 0 {
                    continue;
                }
                if face[q - 1] != 0 && face[q + 1] != 0 && face[q - pn] != 0 && face[q + pn] != 0 {
                    continue;
                }
                let (x, y) = (px as f64, py as f64);
                let (gx, gy) = self.fall(x, y);
                let sl0 = js::hypot(gx, gy);
                let sl = if sl0 != 0.0 { sl0 } else { 1.0 };
                if in_face(x + gx / sl * 1.2, y + gy / sl * 1.2) {
                    continue;
                }
                pic.put(x, y, ink_of(self.cell_at(x, y)), 0.8);
            }
        }
    }

    /// Rivers, rills, dolines, dams, the special places, geothermal fields, springs, falls.
    fn waters(&self, pic: &mut Pic) {
        let cv = self.cv;
        let (sc, km_px, scale, n, pn, mpx) =
            (self.sc, self.km_px, self.scale, self.n, self.px, self.mpx);
        let pf = pn as f64;
        let dryc: Rgb = [127.0, 167.0, 196.0];
        let rbw = 1.3;
        let capsule = |cov: &mut [f32], ax: f64, ay: f64, bx: f64, by: f64, ra: f64, rb: f64| {
            let r = ra.max(rb);
            let x0 = 0f64.max((ax.min(bx) - r - 1.0).floor());
            let x1 = (pf - 1.0).min((ax.max(bx) + r + 1.0).ceil());
            let y0 = 0f64.max((ay.min(by) - r - 1.0).floor());
            let y1 = (pf - 1.0).min((ay.max(by) + r + 1.0).ceil());
            let (dx, dy) = (bx - ax, by - ay);
            let l2 = dx * dx + dy * dy;
            let mut y = y0;
            while y <= y1 {
                let mut x = x0;
                while x <= x1 {
                    let t = if l2 > 0.0 {
                        (((x - ax) * dx + (y - ay) * dy) / l2).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let d = js::hypot(x - (ax + dx * t), y - (ay + dy * t));
                    let rr = ra + (rb - ra) * t;
                    let v = (rr + 0.5 - d).clamp(0.0, 1.0);
                    let q = y as usize * pn + x as usize;
                    if v > f64::from(cov[q]) {
                        cov[q] = v as f32;
                    }
                    x += 1.0;
                }
                y += 1.0;
            }
        };
        let rad = |w: f64| (0.6 * sc).max(w / mpx / 2.0);
        // badland rills
        if let Some(rills) = &cv.rills {
            let mut cov_r = vec![0f32; pn * pn];
            for l in rills {
                for s in 1..l.len() {
                    let (x1, y1, x2, y2) = (
                        self.ptx(l[s - 1][0]),
                        self.pty(l[s - 1][1]),
                        self.ptx(l[s][0]),
                        self.pty(l[s][1]),
                    );
                    if x1 < -5.0 && x2 < -5.0
                        || y1 < -5.0 && y2 < -5.0
                        || x1 > pf + 5.0 && x2 > pf + 5.0
                        || y1 > pf + 5.0 && y2 > pf + 5.0
                    {
                        continue;
                    }
                    capsule(&mut cov_r, x1, y1, x2, y2, 0.35 * sc, 0.35 * sc);
                }
            }
            for q in self.wanted() {
                if cov_r[q] == 0.0 || self.is_water(self.cell_of(q)) {
                    continue;
                }
                let ink = self.bad_pal(self.lo(self.cell_of(q)))[3];
                let o = q * 3;
                for t in 0..3 {
                    let v = f64::from(pic.rgb[o + t]);
                    pic.rgb[o + t] = js::u8of(v + (ink[t] - v) * f64::from(cov_r[q]) * 0.75);
                }
                pic.hide(q, f64::from(cov_r[q]) * 0.75);
            }
        }
        // the routed streams, rounded and wandering a few metres
        let lerp = |a: [f64; 4], b: [f64; 4], t: f64| {
            [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
                a[3],
            ]
        };
        let smooth_line = |rv: &[[f64; 4]]| -> Vec<[f64; 4]> {
            let mut l: Vec<[f64; 4]> = rv.to_vec();
            let mut it = 0;
            while it < 3 && l.len() > 2 {
                let mut o = vec![l[0]];
                for s in 0..l.len() - 1 {
                    o.push(lerp(l[s], l[s + 1], 0.25));
                    o.push(lerp(l[s], l[s + 1], 0.75));
                }
                o.push(l[l.len() - 1]);
                l = o;
                it += 1;
            }
            let mut r = vec![l[0]];
            for s in 1..l.len() {
                let (a, b) = (l[s - 1], l[s]);
                let nn = (js::hypot(b[0] - a[0], b[1] - a[1]) / 0.004).ceil();
                let mut t = 1.0;
                while t <= nn {
                    r.push(lerp(a, b, t / nn));
                    t += 1.0;
                }
            }
            let mut cum = vec![0.0];
            for s in 1..r.len() {
                cum.push(cum[s - 1] + js::hypot(r[s][0] - r[s - 1][0], r[s][1] - r[s - 1][1]));
            }
            let ll = cum[cum.len() - 1];
            (0..r.len())
                .map(|s| {
                    let p = r[s];
                    let fade = 1f64.min(cum[s].min(ll - cum[s]) / 0.03);
                    if fade <= 0.0 {
                        return p;
                    }
                    let (a, b) = (r[s.saturating_sub(1)], r[(s + 1).min(r.len() - 1)]);
                    let dl0 = js::hypot(b[0] - a[0], b[1] - a[1]);
                    let dl = if dl0 != 0.0 { dl0 } else { 1.0 };
                    let (wx, wy) = if self.opts.js {
                        (cv.x0 + p[0], cv.y0 + p[1])
                    } else {
                        (self.wxp(self.ptx(p[0])), self.wyp(self.pty(p[1])))
                    };
                    let d = (fbm(wx / 0.06, wy / 0.06, 1301.0, 3) - 0.5) * 2.0 * 0.0045 * fade;
                    [
                        p[0] - (b[1] - a[1]) / dl * d,
                        p[1] + (b[0] - a[0]) / dl * d,
                        p[2],
                        p[3],
                    ]
                })
                .collect()
        };
        let (mut cov_p, mut cov_f, mut cov_s) = (
            vec![0f32; pn * pn],
            vec![0f32; pn * pn],
            vec![0f32; pn * pn],
        );
        for rv in self.river_lines(smooth_line) {
            let mut run = 0.0;
            for s in 1..rv.len() {
                let [ax, ay, aw, dry] = rv[s - 1];
                let [bx, by, bw, _] = rv[s];
                let (x1, y1, x2, y2) = (self.ptx(ax), self.pty(ay), self.ptx(bx), self.pty(by));
                let seg = js::hypot(x2 - x1, y2 - y1);
                if x1 < -20.0 && x2 < -20.0
                    || y1 < -20.0 && y2 < -20.0
                    || x1 > pf + 20.0 && x2 > pf + 20.0
                    || y1 > pf + 20.0 && y2 > pf + 20.0
                {
                    run += seg;
                    continue;
                }
                if dry == 0.0 {
                    let (ra, rb) = (rad(aw), rad(bw));
                    capsule(&mut cov_p, x1, y1, x2, y2, ra, rb);
                    if ra.max(rb) > rbw + 0.3 {
                        capsule(
                            &mut cov_f,
                            x1,
                            y1,
                            x2,
                            y2,
                            (ra - rbw).max(0.0),
                            (rb - rbw).max(0.0),
                        );
                    }
                    run += seg;
                    continue;
                }
                let wash = aw >= 6.0;
                // (the paper map: the hiking maps' dashed blue line, of a size that reads, and
                // only for beds of some size, else every dry gully shows)
                let paper = self.opts.paper;
                if paper && aw < PAPER_SEASONAL_W {
                    run += seg;
                    continue;
                }
                let least = |v: f64, m: f64| if paper { v.max(m) } else { v };
                let on = least((if wash { 6.0 } else { 3.0 }) * sc, 5.0);
                let off = least((if wash { 3.0 } else { 2.0 }) * sc, 3.0);
                let per = on + off;
                let r = least(if wash { 1.0 * sc } else { 0.6 * sc }, 0.75);
                let mut t = 0.0;
                while t < seg {
                    let ph = (run + t) % per;
                    if ph < on {
                        let e = seg.min(t + (on - ph));
                        let (u0, u1) = (t / seg, e / seg);
                        if e - t > 0.3 || paper {
                            capsule(
                                &mut cov_s,
                                x1 + (x2 - x1) * u0,
                                y1 + (y2 - y1) * u0,
                                x1 + (x2 - x1) * u1,
                                y1 + (y2 - y1) * u1,
                                r * 0.8,
                                r * 0.8,
                            );
                        }
                        t = e;
                    } else {
                        t += per - ph;
                    }
                }
                run += seg;
            }
        }
        let paint = |pic: &mut Pic, cov: &[f32], col: Rgb, in_lakes: bool| {
            for q in self.wanted() {
                if cov[q] == 0.0
                    || (!in_lakes && self.is_water(self.cell_of(q)) && f64::from(self.sd[q]) > 1.5)
                {
                    continue;
                }
                let o = q * 3;
                for t in 0..3 {
                    let v = f64::from(pic.rgb[o + t]);
                    pic.rgb[o + t] = js::u8of(v + (col[t] - v) * f64::from(cov[q]));
                }
                pic.hide(q, f64::from(cov[q]));
            }
        };
        // (a dry bed never lies over a river it runs into or beside: user, 26 Dec)
        if self.opts.js {
            paint(pic, &cov_p, c::WATER_LINE, false);
            paint(pic, &cov_f, c::WATER, true);
            paint(pic, &cov_s, dryc, false);
        } else {
            paint(pic, &cov_s, dryc, false);
            paint(pic, &cov_p, c::WATER_LINE, false);
            paint(pic, &cov_f, c::WATER, true);
        }
        // dolines
        if let Some(dol) = &cv.dol {
            let (dc, swc, swd): (Rgb, Rgb, Rgb) = (
                [140.0, 123.0, 99.0],
                [63.0, 134.0, 194.0],
                [31.0, 79.0, 128.0],
            );
            for &[dx, dy, r, sw] in dol {
                let (cx, cy) = (self.ptx(dx), self.pty(dy));
                let rx = (1.5 * sc).max(r * 0.7 / km_px);
                let ry = (1.1 * sc).max(r * 0.5 / km_px);
                if cx < -rx || cy < -ry || cx > pf + rx || cy > pf + ry {
                    continue;
                }
                if sw == 2.0 {
                    let rr = 3.4 * sc;
                    for o in [0.0, 0.7] {
                        pic.line(cx - rr + o, cy - rr, cx + o, cy + rr * 0.6, swc, 1.0);
                        pic.line(cx + o, cy + rr * 0.6, cx + rr + o, cy - rr, swc, 1.0);
                    }
                    pic.disc(cx, cy + 2.0 * sc, 1.3 * sc, swd, 1.0);
                    continue;
                }
                let nseg = 16f64.max((rx * 2.0).ceil());
                let mut a = 0.0;
                while a < nseg {
                    let (t0, t1) = (a / nseg * 6.2832, (a + 1.0) / nseg * 6.2832);
                    pic.line(
                        cx + rx * js::cos(t0),
                        cy + ry * js::sin(t0),
                        cx + rx * js::cos(t1),
                        cy + ry * js::sin(t1),
                        dc,
                        0.9,
                    );
                    a += 1.0;
                }
                if sw != 0.0 {
                    let rr = 2.6 * sc;
                    pic.line(cx - rr, cy - rr, cx, cy + rr * 0.6, swc, 1.0);
                    pic.line(cx, cy + rr * 0.6, cx + rr, cy - rr, swc, 1.0);
                    pic.disc(cx, cy + 1.6 * sc, 1.1 * sc, swd, 1.0);
                }
            }
        }
        // beaver dams
        for seg in &cv.daml {
            let w = 1.2f64.max(4.0 / mpx);
            for i in 0..seg.len().saturating_sub(1) {
                for o in steps(-w / 2.0, w / 2.0, 0.5) {
                    let ([ax, ay], [bx, by]) = (seg[i], seg[i + 1]);
                    let d0 = js::hypot(bx - ax, by - ay);
                    let d = if d0 != 0.0 { d0 } else { 1.0 };
                    let (nx, ny) = (-(by - ay) / d * o * km_px, (bx - ax) / d * o * km_px);
                    pic.line(
                        self.ptx(ax + nx),
                        self.pty(ay + ny),
                        self.ptx(bx + nx),
                        self.pty(by + ny),
                        [112.0, 78.0, 48.0],
                        0.95,
                    );
                }
            }
        }
        // special places
        if let Some(spl) = &cv.spl {
            let pp = |p: [f64; 2]| (self.ptx(p[0]), self.pty(p[1]));
            for (kind, seg) in &spl.lines {
                for i in 0..seg.len().saturating_sub(1) {
                    let (ax, ay) = pp(seg[i]);
                    let (bx, by) = pp(seg[i + 1]);
                    match kind.as_str() {
                        "lake with two outlets" => {
                            let w = 1f64.max(1.2 * sc);
                            for o in steps(-w / 2.0, w / 2.0, 0.5) {
                                pic.line(ax + o, ay, bx + o, by, [94.0, 147.0, 196.0], 0.95);
                            }
                        }
                        "open fissure" => {
                            let d0 = js::hypot(bx - ax, by - ay);
                            let d = if d0 != 0.0 { d0 } else { 1.0 };
                            let (ux, uy) = ((bx - ax) / d, (by - ay) / d);
                            let (nx, ny) = (-uy, ux);
                            let hw = 1.2f64.max(1.4 * sc);
                            let rb: Rgb = [120.0, 80.0, 45.0];
                            for sgn in [-1.0, 1.0] {
                                pic.line(
                                    ax + nx * hw * sgn,
                                    ay + ny * hw * sgn,
                                    bx + nx * hw * sgn,
                                    by + ny * hw * sgn,
                                    rb,
                                    0.85,
                                );
                            }
                            let step = 2.5f64.max(3.0 * sc);
                            for t in steps_lt((i % 2) as f64 * step / 2.0, d, step) {
                                for sgn in [-1.0, 1.0] {
                                    let (cx, cy) = (ax + ux * t, ay + uy * t);
                                    pic.line(
                                        cx + nx * (hw + 1.6 * sc) * sgn,
                                        cy + ny * (hw + 1.6 * sc) * sgn,
                                        cx + nx * hw * sgn,
                                        cy + ny * hw * sgn,
                                        rb,
                                        0.7,
                                    );
                                }
                            }
                        }
                        "natural bridge" => {
                            let d0 = js::hypot(bx - ax, by - ay);
                            let d = if d0 != 0.0 { d0 } else { 1.0 };
                            let (nx, ny) = (-(by - ay) / d, (bx - ax) / d);
                            let w = 1.5f64.max(4.0 / mpx);
                            for s2 in [-1.0, 1.0] {
                                pic.line(
                                    ax + nx * w * s2,
                                    ay + ny * w * s2,
                                    bx + nx * w * s2,
                                    by + ny * w * s2,
                                    [60.0, 50.0, 45.0],
                                    1.0,
                                );
                            }
                            for o in steps_lt(-w + 0.5, w, 0.5) {
                                pic.line(
                                    ax + nx * o,
                                    ay + ny * o,
                                    bx + nx * o,
                                    by + ny * o,
                                    [175.0, 165.0, 150.0],
                                    0.9,
                                );
                            }
                        }
                        _ => {}
                    }
                }
            }
            for (kind, x, y) in &spl.marks {
                let (x, y) = (*x, *y);
                let (px, py) = (self.ptx(x), self.pty(y));
                let rr0 = 4f64.max(6.0 * sc);
                if px < -20.0 || py < -20.0 || px > pf + 20.0 || py > pf + 20.0 {
                    continue;
                }
                match kind.as_str() {
                    "arch" => {
                        let r = rr0;
                        for a in 0..16 {
                            let t0 = PI + f64::from(a) / 16.0 * PI;
                            let t1 = PI + f64::from(a + 1) / 16.0 * PI;
                            for w in [0.0, 1.0] {
                                pic.line(
                                    px + (r - w) * js::cos(t0),
                                    py + (r - w) * js::sin(t0),
                                    px + (r - w) * js::cos(t1),
                                    py + (r - w) * js::sin(t1),
                                    [50.0, 40.0, 35.0],
                                    1.0,
                                );
                            }
                        }
                        pic.line(px - r - 1.0, py, px - r + 2.0, py, [50.0, 40.0, 35.0], 1.0);
                        pic.line(px + r - 2.0, py, px + r + 1.0, py, [50.0, 40.0, 35.0], 1.0);
                    }
                    "hole" => {
                        let r0 = 2f64.max(2.4 * sc);
                        for dy in steps(-r0 - 1.0, r0 + 1.0, 1.0) {
                            for dx in steps(-r0 - 1.0, r0 + 1.0, 1.0) {
                                let d = js::hypot(dx, dy * 1.3);
                                if d <= r0 {
                                    pic.put(
                                        px + dx,
                                        py + dy,
                                        if d > r0 - 1.0 {
                                            [110.0, 96.0, 80.0]
                                        } else {
                                            [128.0, 116.0, 102.0]
                                        },
                                        0.8,
                                    );
                                }
                            }
                        }
                        let rr = 2.6 * sc;
                        let fy = py - r0 - 1.0 * sc - rr * 0.6;
                        pic.line(
                            px - rr,
                            fy - rr * 0.8,
                            px,
                            fy + rr * 0.6,
                            [63.0, 134.0, 194.0],
                            1.0,
                        );
                        pic.line(
                            px,
                            fy + rr * 0.6,
                            px + rr,
                            fy - rr * 0.8,
                            [63.0, 134.0, 194.0],
                            1.0,
                        );
                    }
                    "doline" => {
                        let r0 = 4f64.max(5.0 * sc);
                        for a in 0..40 {
                            let t = f64::from(a) / 40.0 * 2.0 * PI;
                            pic.put(
                                px + r0 * js::cos(t),
                                py + r0 * js::sin(t),
                                [120.0, 80.0, 45.0],
                                1.0,
                            );
                        }
                        for a in 0..8 {
                            let t = f64::from(a) / 8.0 * 2.0 * PI;
                            pic.line(
                                px + r0 * js::cos(t),
                                py + r0 * js::sin(t),
                                px + (r0 - 2.5) * js::cos(t),
                                py + (r0 - 2.5) * js::sin(t),
                                [120.0, 80.0, 45.0],
                                1.0,
                            );
                        }
                    }
                    "pillar" => {
                        let r0 = 2.5f64.max(3.0 * sc);
                        for dy in steps(-r0 - 3.0, r0 + 3.0, 1.0) {
                            for dx in steps(-r0 - 3.0, r0 + 3.0, 1.0) {
                                if js::hypot(dx - 2.0, dy - 2.0) <= r0 {
                                    pic.put(px + dx, py + dy, [40.0, 40.0, 40.0], 0.35);
                                }
                            }
                        }
                        for dy in steps(-r0, r0, 1.0) {
                            for dx in steps(-r0, r0, 1.0) {
                                let d = js::hypot(dx, dy);
                                if d <= r0 {
                                    pic.put(
                                        px + dx,
                                        py + dy,
                                        if d < r0 * 0.5 && dx + dy < 0.0 {
                                            [150.0, 140.0, 130.0]
                                        } else {
                                            [70.0, 62.0, 55.0]
                                        },
                                        1.0,
                                    );
                                }
                            }
                        }
                    }
                    "tree giant" | "tree survivor" => {
                        let giant = kind == "tree giant";
                        let rm = if giant { 25.0 } else { 15.0 };
                        let r0 = 3f64.max(rm / mpx);
                        let lobes = if giant { 7.0 } else { 3.0 };
                        let ph = (x * 997.0 + y * 131.0) % 6.283;
                        let rad = |t: f64| {
                            r0 * if giant {
                                0.86 + 0.1 * js::sin(lobes * t + ph)
                                    + 0.05 * js::sin(13.0 * t + 2.0 * ph)
                            } else {
                                0.85 + 0.15 * js::sin(lobes * t + ph) + 0.08 * js::sin(7.0 * t + ph)
                            }
                        };
                        let (base, dark, lite): (Rgb, Rgb, Rgb) = if giant {
                            (
                                [58.0, 108.0, 50.0],
                                [26.0, 56.0, 26.0],
                                [120.0, 170.0, 90.0],
                            )
                        } else {
                            (
                                [92.0, 104.0, 62.0],
                                [48.0, 56.0, 32.0],
                                [150.0, 155.0, 100.0],
                            )
                        };
                        let ext = (r0 * 1.5).ceil();
                        for dy in steps(-ext, ext, 1.0) {
                            for dx in steps(-ext, ext, 1.0) {
                                let (sx, sy) = (dx - r0 * 0.3, dy - r0 * 0.3);
                                let ts = js::atan2(sy, sx);
                                if js::hypot(sx, sy) <= rad(ts) {
                                    pic.put(px + dx, py + dy, [30.0, 40.0, 30.0], 0.3);
                                }
                            }
                        }
                        for dy in steps(-ext, ext, 1.0) {
                            for dx in steps(-ext, ext, 1.0) {
                                let t = js::atan2(dy, dx);
                                let d = js::hypot(dx, dy);
                                let rr = rad(t);
                                if d > rr && d <= rr + 1.8 {
                                    pic.put(px + dx, py + dy, [248.0, 246.0, 236.0], 0.9);
                                }
                            }
                        }
                        for dy in steps(-ext, ext, 1.0) {
                            for dx in steps(-ext, ext, 1.0) {
                                let t = js::atan2(dy, dx);
                                let d = js::hypot(dx, dy);
                                let rr = rad(t);
                                if d > rr {
                                    continue;
                                }
                                let l = (0.5 - (dx + dy) / (2.8 * r0)
                                    + 0.15 * js::sin(lobes * t + ph) * (d / rr))
                                    .clamp(0.0, 1.0);
                                let col = if d > rr - 1.2 {
                                    dark
                                } else if l > 0.5 {
                                    mix(base, lite, (l - 0.5) * 1.6)
                                } else {
                                    mix(dark, base, l * 2.0)
                                };
                                pic.put(px + dx, py + dy, col, 1.0);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        // geothermal fields
        if let Some(gm) = &self.gm {
            let at = |px: f64, py: f64| {
                let (xr, yr) = (js::round(px), js::round(py));
                if xr >= 0.0 && yr >= 0.0 && xr < pf && yr < pf {
                    gm[yr as usize * pn + xr as usize]
                } else {
                    0
                }
            };
            let fine = 1usize.max(js::round(2.0 / mpx) as usize);
            for py in (0..pn).step_by(fine) {
                for px in (0..pn).step_by(fine) {
                    let (x, y) = (px as f64, py as f64);
                    let t = at(x, y);
                    if t == 0 {
                        continue;
                    }
                    let (wx, wy) = (self.wxp(x), self.wyp(y));
                    let hh = hash((wx * 500.0).floor(), (wy * 500.0).floor(), 3551.0);
                    if (t == 3 && hh < 0.025) || (t >= 4 && hh < 0.07) {
                        pic.put(
                            x,
                            y,
                            if t >= 4 {
                                [200.0, 170.0, 30.0]
                            } else {
                                [150.0, 140.0, 120.0]
                            },
                            1.0,
                        );
                    }
                    if (t == 1 || t == 2) && hh < 0.6 {
                        let r = 1f64.max(3.0 / mpx);
                        if at(x + r, y) == 0
                            || at(x - r, y) == 0
                            || at(x, y + r) == 0
                            || at(x, y - r) == 0
                        {
                            pic.put(x, y, [214.0, 140.0, 60.0], 0.9);
                        }
                    }
                    if t == 2 && hh > 0.9985 {
                        let r = 6.0 * sc;
                        for a in 0..8 {
                            let t0 = 0.35 + f64::from(a) / 8.0 * 2.4;
                            let t1 = 0.35 + f64::from(a + 1) / 8.0 * 2.4;
                            pic.line(
                                x + r * js::cos(t0),
                                y + r * 0.66 * js::sin(t0),
                                x + r * js::cos(t1),
                                y + r * 0.66 * js::sin(t1),
                                [185.0, 140.0, 90.0],
                                0.9,
                            );
                        }
                    }
                }
            }
            for seg in &cv.geol {
                for i in 0..seg.len().saturating_sub(1) {
                    let t = i as f64 / 1f64.max(seg.len() as f64 - 2.0);
                    let col = mix(
                        [222.0, 96.0, 40.0],
                        [236.0, 160.0, 60.0],
                        (t * 1.5).min(1.0),
                    );
                    let al = (2.5 * (1.0 - t)).min(1.0);
                    let w = 1f64.max(1.6 * sc);
                    for o in steps(-w / 2.0, w / 2.0, 0.5) {
                        pic.line(
                            self.ptx(seg[i][0]) + o,
                            self.pty(seg[i][1]),
                            self.ptx(seg[i + 1][0]) + o,
                            self.pty(seg[i + 1][1]),
                            col,
                            al,
                        );
                    }
                }
            }
            for (kind, x, y, cls) in &cv.geom {
                let (px, py) = (self.ptx(*x), self.pty(*y));
                if px < -20.0 || py < -20.0 || px > pf + 20.0 || py > pf + 20.0 {
                    continue;
                }
                let u = sc;
                match kind.as_str() {
                    "pool" => {
                        let r = 3.4 * u;
                        for dy in steps(-r, r, 0.5) {
                            for dx in steps(-r, r, 0.5) {
                                let q = js::pow(dx / r, 2.0) + js::pow(dy / (0.8 * r), 2.0);
                                if q <= 1.0 {
                                    let col = if q > 0.7 {
                                        [20.0, 80.0, 130.0]
                                    } else if *cls >= 2.0 {
                                        [64.0, 190.0, 205.0]
                                    } else {
                                        [110.0, 170.0, 215.0]
                                    };
                                    pic.put(px + dx, py + dy, col, 1.0);
                                }
                            }
                        }
                    }
                    "geyser" => {
                        pic.disc(px, py, 2.2 * u, [40.0, 120.0, 200.0], 1.0);
                        for a in 0..8 {
                            let an = f64::from(a) * PI / 4.0;
                            pic.line(
                                px + 3.2 * u * js::cos(an),
                                py + 3.2 * u * js::sin(an),
                                px + 5.2 * u * js::cos(an),
                                py + 5.2 * u * js::sin(an),
                                [10.0, 40.0, 90.0],
                                1.0,
                            );
                        }
                    }
                    "mud pot" => {
                        pic.disc(px, py, 1.6 * u, [60.0, 45.0, 35.0], 1.0);
                        pic.disc(px, py, 1.1 * u, [120.0, 100.0, 85.0], 1.0);
                    }
                    "fumarole" => {
                        let s: Rgb = [70.0, 70.0, 70.0];
                        pic.disc(px, py, 1.6 * u, s, 1.0);
                        for o in [-0.4, 0.0, 0.4] {
                            pic.line(px + o, py - 1.6 * u, px + 1.5 * u + o, py - 3.6 * u, s, 1.0);
                            pic.line(
                                px + 1.5 * u + o,
                                py - 3.6 * u,
                                px - 0.6 * u + o,
                                py - 5.6 * u,
                                s,
                                1.0,
                            );
                            pic.line(
                                px - 0.6 * u + o,
                                py - 5.6 * u,
                                px + 1.4 * u + o,
                                py - 7.6 * u,
                                s,
                                1.0,
                            );
                        }
                    }
                    "gas hollow" => {
                        let r = 4.5 * u;
                        for a in 0..12 {
                            let t0 = f64::from(a) * PI / 6.0;
                            pic.line(
                                px + r * js::cos(t0),
                                py + r * js::sin(t0),
                                px + r * js::cos(t0 + 0.26),
                                py + r * js::sin(t0 + 0.26),
                                [140.0, 40.0, 150.0],
                                1.0,
                            );
                        }
                    }
                    _ => {}
                }
            }
        }
        // resurgences
        if let Some(sp) = &cv.springs {
            for &[sx, sy, dx2, dy2, _] in sp {
                let (px, py, qx, qy) = (self.ptx(sx), self.pty(sy), self.ptx(dx2), self.pty(dy2));
                if px < -10.0 || py < -10.0 || px > pf + 10.0 || py > pf + 10.0 {
                    continue;
                }
                let dl0 = js::hypot(qx - px, qy - py);
                let dl = if dl0 != 0.0 { dl0 } else { 1.0 };
                let (ux, uy) = ((qx - px) / dl, (qy - py) / dl);
                let r = 4.0 * sc;
                for a in 0..24 {
                    let t0 = f64::from(a) / 24.0 * 2.0 * PI;
                    let t1 = f64::from(a + 1) / 24.0 * 2.0 * PI;
                    pic.line(
                        px + r * js::cos(t0),
                        py + r * js::sin(t0),
                        px + r * js::cos(t1),
                        py + r * js::sin(t1),
                        [31.0, 95.0, 153.0],
                        1.1,
                    );
                }
                pic.disc(px, py, 1.6 * sc, [63.0, 134.0, 194.0], 1.0);
                pic.line(
                    px + ux * r,
                    py + uy * r,
                    px + ux * (r + 5.0 * sc),
                    py + uy * (r + 5.0 * sc),
                    [31.0, 95.0, 153.0],
                    1.4,
                );
            }
        }
        // waterfalls
        if let Some(falls) = &cv.falls {
            let (fbl, fd, lb, ld, pool): (Rgb, Rgb, Rgb, Rgb, Rgb) = (
                [31.0, 95.0, 153.0],
                [122.0, 106.0, 88.0],
                [42.0, 99.0, 160.0],
                [106.0, 90.0, 72.0],
                [63.0, 134.0, 194.0],
            );
            let glyph_of = |ch: char| -> &'static str {
                match ch {
                    '0' => "111101101101111",
                    '1' => "010110010010111",
                    '2' => "111001111100111",
                    '3' => "111001111001111",
                    '4' => "101101111001001",
                    '5' => "111100111001111",
                    '6' => "111100111101111",
                    '7' => "111001001001001",
                    '8' => "111101111101111",
                    '9' => "111101111001111",
                    _ => "000000111111101",
                }
            };
            let text = |pic: &mut Pic, s: &str, x: f64, y: f64, col: Rgb| {
                let u = 1f64.max(js::round(1.3 * sc));
                for halo in [true, false] {
                    let mut ox = js::round(x);
                    for ch in s.chars() {
                        if ch == ' ' {
                            ox += 2.0 * u;
                            continue;
                        }
                        let g = glyph_of(ch).as_bytes();
                        for r in 0..5 {
                            for q in 0..3 {
                                if g[r * 3 + q] != b'1' {
                                    continue;
                                }
                                for a in steps_lt(0.0, u, 1.0) {
                                    for b in steps_lt(0.0, u, 1.0) {
                                        let (xx, yy) =
                                            (ox + q as f64 * u + a, y + r as f64 * u + b);
                                        if halo {
                                            for hy in -1..=1 {
                                                for hx in -1..=1 {
                                                    pic.put(
                                                        xx + f64::from(hx),
                                                        yy + f64::from(hy),
                                                        [250.0, 250.0, 245.0],
                                                        0.85,
                                                    );
                                                }
                                            }
                                        } else {
                                            pic.put(xx, yy, col, 1.0);
                                        }
                                    }
                                }
                            }
                        }
                        ox += 4.0 * u;
                    }
                }
            };
            let mut placed: Vec<(f64, f64)> = Vec::new();
            for &[lx, ly, fx, fy, h, tiers, kind, w, lab] in falls {
                let (px, py, qx, qy) = (self.ptx(lx), self.pty(ly), self.ptx(fx), self.pty(fy));
                if px < -20.0 || py < -20.0 || px > pf + 20.0 || py > pf + 20.0 {
                    continue;
                }
                let (dx, dy) = (qx - px, qy - py);
                let dl0 = js::hypot(dx, dy);
                let dl = if dl0 != 0.0 { dl0 } else { 1.0 };
                let (ux, uy) = (dx / dl, dy / dl);
                let (nx, ny) = (-uy, ux);
                let hl = if self.opts.paper {
                    (1.6 * sc).max(w / 1000.0 / km_px / 2.0 + 1.0)
                } else {
                    (3.2 * sc).max(w / 1000.0 / km_px / 2.0 + 2.4 * sc)
                };
                let dry = kind == 3.0;
                let offs: Vec<f64> = if kind == 0.0 {
                    vec![0.0, 1.8 * sc]
                } else if kind == 2.0 {
                    vec![0.0, dl.min(6.0 * sc) / 2.0, dl.min(6.0 * sc)]
                } else if kind == 1.0 {
                    let m = tiers.min(4.0);
                    let cnt = if m > 0.0 { m as usize } else { 0 };
                    (0..cnt).map(|t| t as f64 * dl.max(3.0 * sc) / m).collect()
                } else {
                    vec![0.0]
                };
                let sw = if kind == 2.0 { 0.75 } else { 1.0 };
                for o in offs {
                    let (cx, cy) = (px + ux * o, py + uy * o);
                    let hh = if kind == 2.0 { hl * 0.75 } else { hl };
                    let ts: &[f64] = if kind == 2.0 || self.opts.paper {
                        &[0.0]
                    } else {
                        &[-0.5, 0.5]
                    };
                    for &t in ts {
                        pic.line(
                            cx - nx * hh + ux * t,
                            cy - ny * hh + uy * t,
                            cx + nx * hh + ux * t,
                            cy + ny * hh + uy * t,
                            if dry { fd } else { fbl },
                            sw,
                        );
                    }
                }
                let rr = ((1.1 * sc + h / (km_px * 1000.0 * 14.0)).max(1.3 * sc)).min(3.5 * sc);
                let (ox, oy) = (qx + ux * rr * 0.5, qy + uy * rr * 0.5);
                let n1 = (n - 1) as f64;
                let fi = (oy / scale).floor().clamp(0.0, n1) as usize;
                let fj = (ox / scale).floor().clamp(0.0, n1) as usize;
                // (as the JavaScript: the water class of the foot's cell read as a cell index)
                let wet_foot = self.is_water(cv.w[fi * n + fj] as usize);
                if kind != 2.0 && h >= 15.0 && !wet_foot {
                    let nseg = 20;
                    for a in 0..nseg {
                        if dry && a % 2 == 1 {
                            continue;
                        }
                        let t0 = f64::from(a) / f64::from(nseg) * 6.2832;
                        let t1 = f64::from(a + 1) / f64::from(nseg) * 6.2832;
                        pic.line(
                            ox + rr * js::cos(t0),
                            oy + rr * 0.75 * js::sin(t0),
                            ox + rr * js::cos(t1),
                            oy + rr * 0.75 * js::sin(t1),
                            if dry { fd } else { pool },
                            0.8,
                        );
                    }
                    if !dry {
                        pic.disc(ox, oy, rr * 0.6, c::WATER, 0.7);
                    }
                }
                let (tx, ty) = (
                    px + nx * (hl + 3.0 * sc) + 1.0,
                    py + ny * (hl + 3.0 * sc) - 3.0 * sc,
                );
                if self.opts.labels
                    && lab != 0.0
                    && placed
                        .iter()
                        .all(|&(ax, ay)| js::hypot(ax - tx, ay - ty) > 40.0 * sc)
                {
                    placed.push((tx, ty));
                    text(
                        pic,
                        &format!("{} m", js::round(h)),
                        tx,
                        ty,
                        if dry { ld } else { lb },
                    );
                }
            }
        }
    }
}
