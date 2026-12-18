//! High rugged mountains (M1 step 2c-4a, high mountains), ported from the Biome Atlas ("Glaciers and horns",
//! step 2: `alpK`, crests that sharpen with height, horns with radiating arêtes, ~3213–3223) and
//! the design's mountain styles (sheet 28, jagged massif: a crystalline core of uneven arêtes
//! rising out of smoother ground, scree aprons around it).
//!
//! Where: crystalline rock with a large relief and high summits, or any rock but soft beds where
//! frost and ice sharpen cold high ground; not the worn mid-mountains, which the Atlas rounds
//! instead (`midK`). Old (worn) relief is sharpened less.
//!
//! The 100 m pass already holds the mountains' crests and valleys (validated), so the Atlas's
//! large crest noise is not added again. The detail map sharpens what is there: crests and spurs
//! rise into knife edges and the hollows between them deepen, more so the higher the ground
//! stands in its relief; a jagged ridged texture breaks the crests into towers and notches; a few
//! prominent summits rise as horns with three or four arêtes. Nothing changes near streams,
//! drainage lines, lakes or the sea (the landforms' water gaps), so no water is blocked or left
//! perched.
//!
//! Placement and the strength field are decided once for the world on the 100 m grid; tiles
//! only read them, so they stay seamless.

use super::global::{Global, cubic};
use super::js::{atan2, cos, hypot, sin, smoothc};
use super::landforms::{gap, gap_dug};
use super::noise::{fbm, h2, rid, steer};
use super::rivers::Network;

/// How much the crests and hollows of the 100 m surface are deepened (1: their curvature is
/// doubled at the top of the relief).
const SHARP: f64 = 2.0;
/// Height of the jagged texture, part of the local relief (the Atlas adds 0.3 of it over smooth
/// ground; the 100 m relief already holds the large forms).
const JAG: f64 = 0.07;
/// Local relief window: half-width in 100 m cells.
const WIN: usize = 12;
/// Depth of the couloirs down steep walls, km (Atlas avalanche gullies: 35 to 65 m before its
/// 0.75 relief scaling).
const GULLY: f64 = 0.06;

/// A horn: a summit sharpened into a pyramid with radiating arêtes.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Horn {
    pub x: f64,
    pub y: f64,
    /// Radius and height, km.
    pub r: f64,
    pub h: f64,
    /// Number of arêtes and the first one's direction, rad.
    pub arms: f64,
    pub ph: f64,
    /// Shape (E4 review, 14 Dec, user: for diversity): 0 a pyramid of 3 or 4 faces, 1 a
    /// round cone, 2 an oval cone, 3 a lopsided pyramid, 4 a ragged pyramid or cone (its
    /// outline and arêtes broken by noise: the user's "twisted").
    pub style: u8,
    /// Axis, rad; elongation along it (1 round); steepening on the axis's forward side (1
    /// even); how ragged the outline and arêtes are (0 to 1).
    pub dir: f64,
    pub el: f64,
    pub asym: f64,
    pub twist: f64,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Rugged {
    /// 100 m fields: strength (0 to 1), local floor and relief, km.
    alp: Vec<f32>,
    lo: Vec<f32>,
    rel: Vec<f32>,
    /// Mid-mountain strengths (2c-4i, Atlas `midK` and `preK` before its mesa and tower terms):
    /// worn crystalline and folded limestone, 0 to 1.
    mid: Vec<f32>,
    pre: Vec<f32>,
    pub horns: Vec<Horn>,
    nt: usize,
    hindex: Vec<Vec<u32>>,
    sd: f64,
}

/// What the rugged mountains give one point: height added (km) and bare rock (0 to 1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RAt {
    pub add: f64,
    pub rock: f64,
    /// The couloirs' part of `add` (km, negative or nil), which the tile fades out by the ice.
    pub gully: f64,
}

impl Rugged {
    pub fn none(nt: usize) -> Rugged {
        Rugged {
            alp: Vec::new(),
            lo: Vec::new(),
            rel: Vec::new(),
            mid: Vec::new(),
            pre: Vec::new(),
            horns: Vec::new(),
            nt,
            hindex: vec![Vec::new(); nt * nt],
            sd: 0.0,
        }
    }

    /// Strength at a point, 0 to 1.
    pub fn strength(&self, g: &Global, x: f64, y: f64) -> f64 {
        if self.alp.is_empty() {
            return 0.0;
        }
        let gk = g.m / 1000.0;
        cubic(&self.alp, g.n, x / gk - 0.5, y / gk - 0.5).clamp(0.0, 1.0)
    }

    /// Mid-mountains at a point (2c-4i): worn crystalline strength, folded limestone strength
    /// (before the mesa and tower terms), how high the point's 100 m height stands in its local
    /// relief (0 at the floor, 1 at the top), and that relief, km.
    pub fn mid_at(&self, g: &Global, x: f64, y: f64) -> (f64, f64, f64, f64) {
        if self.mid.is_empty() {
            return (0.0, 0.0, 0.0, 0.0);
        }
        let gk = g.m / 1000.0;
        let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
        let rel = cubic(&self.rel, g.n, fx, fy).max(0.05);
        let lo = cubic(&self.lo, g.n, fx, fy);
        let e0 = cubic(&g.e, g.n, fx, fy);
        (
            cubic(&self.mid, g.n, fx, fy).clamp(0.0, 1.0),
            cubic(&self.pre, g.n, fx, fy).clamp(0.0, 1.0),
            ((e0 - lo) / rel).clamp(0.0, 1.0),
            rel,
        )
    }
}

/// Builds the rugged mountains of a world.
pub fn build(g: &Global, sd: f64) -> Rugged {
    let n = g.n;
    let nn = n * n;
    let gk = g.m / 1000.0;
    let nt = (n as f64 * gk).ceil() as usize;
    let mut r = Rugged::none(nt);
    r.sd = sd;
    // local floor and top over the window: separable running min and max
    let sweep = |v: &[f32], f: fn(f32, f32) -> f32| -> Vec<f32> {
        let mut a = vec![0f32; nn];
        for j in 0..n {
            for i in 0..n {
                let mut m = v[j * n + i];
                for q in i.saturating_sub(WIN)..=(i + WIN).min(n - 1) {
                    m = f(m, v[j * n + q]);
                }
                a[j * n + i] = m;
            }
        }
        let mut b = vec![0f32; nn];
        for j in 0..n {
            for i in 0..n {
                let mut m = a[j * n + i];
                for q in j.saturating_sub(WIN)..=(j + WIN).min(n - 1) {
                    m = f(m, a[q * n + i]);
                }
                b[j * n + i] = m;
            }
        }
        b
    };
    let land: Vec<f32> = (0..nn)
        .map(|k| if g.sea[k] != 0 { 0.0 } else { g.e[k] })
        .collect();
    let lo = sweep(&land, f32::min);
    let hi = sweep(&land, f32::max);
    // rock shares around (crystalline, soft), a 7-cell box
    let share = |want: u8| -> Vec<f32> {
        let ind: Vec<f32> = (0..nn)
            .map(|k| f32::from(u8::from(g.lith[k] == want)))
            .collect();
        let mut out = vec![0f32; nn];
        for j in 0..n {
            for i in 0..n {
                let (mut s, mut w) = (0.0, 0.0);
                for b in j.saturating_sub(3)..=(j + 3).min(n - 1) {
                    for q in i.saturating_sub(3)..=(i + 3).min(n - 1) {
                        s += ind[b * n + q];
                        w += 1.0;
                    }
                }
                out[j * n + i] = s / w;
            }
        }
        out
    };
    let cryst = share(0);
    let soft = share(2);
    let lime = share(1);
    let mut mid_pre = vec![(0f32, 0f32); nn];
    r.alp = (0..nn)
        .map(|k| {
            if g.sea[k] != 0 {
                return 0.0;
            }
            let (l, h) = (f64::from(lo[k]), f64::from(hi[k]));
            let rel = h - l;
            let top = l + 0.5 * rel;
            // the temperature on the highest ground around
            let t_top = f64::from(g.t[k]) - 6.5 * (h - f64::from(g.t_at[k]));
            let cold = smoothc(1.0, -5.0, t_top);
            let cr = f64::from(cryst[k]);
            let mid = cr
                * smoothc(0.3, 0.65, rel)
                * smoothc(0.9, 1.5, top)
                * smoothc(3.1, 2.4, top)
                * (1.0 - cold);
            let alp = (cr * smoothc(0.45, 1.0, rel) * smoothc(0.7, 1.6, top) * (1.0 - 0.75 * mid))
                .max(cold * smoothc(0.3, 0.8, rel) * (1.0 - f64::from(soft[k])));
            // folded limestone (Atlas `preK` ~3228, without its mesa and tower terms, which the
            // tile reads where it stands): limestone of medium relief and height, not alpine
            let pre = f64::from(lime[k])
                * smoothc(0.25, 0.5, rel)
                * smoothc(0.5, 1.0, top)
                * smoothc(3.8, 2.8, top)
                * (1.0 - (alp * 1.6).min(1.0));
            mid_pre[k] = (mid as f32, pre as f32);
            // worn relief is sharpened less
            (alp * (0.55 + 0.45 * (1.0 - f64::from(g.age[k])))) as f32
        })
        .collect();
    r.mid = mid_pre.iter().map(|v| v.0).collect();
    r.pre = mid_pre.iter().map(|v| v.1).collect();
    r.lo = lo.clone();
    r.rel = (0..nn).map(|k| (hi[k] - lo[k]).max(0.0)).collect();

    // ---- horns: prominent summits of strong rugged ground, at least 1.1 km apart ----
    let xy = |k: usize| (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
    let mut cand: Vec<usize> = (0..nn)
        .filter(|&k| {
            if r.alp[k] < 0.35 || g.sea[k] != 0 || g.lake[k] != 0 {
                return false;
            }
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            let e = g.e[k];
            for dj in -4i64..=4 {
                for di in -4i64..=4 {
                    let (a, b) = (i + di, j + dj);
                    if (di, dj) == (0, 0) || a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                        continue;
                    }
                    if g.e[(b * n as i64 + a) as usize] >= e {
                        return false;
                    }
                }
            }
            f64::from(e - lo[k]) > 0.6 * f64::from(r.rel[k]) && r.rel[k] > 0.3
        })
        .collect();
    cand.sort_by(|&a, &b| g.e[b].total_cmp(&g.e[a]).then(a.cmp(&b)));
    for k in cand {
        let (x, y) = xy(k);
        if r.horns.iter().any(|h| hypot(h.x - x, h.y - y) < 1.1) {
            continue;
        }
        let u = h2(x, y, sd + 3307.0);
        if u > 0.8 {
            continue;
        }
        let rel = f64::from(r.rel[k]);
        let a = f64::from(r.alp[k]);
        // the shape, for diversity (user, 14 Dec; shares Proposed)
        let v = h2(x, y, sd + 1305.0);
        let style: u8 = if v < 0.35 {
            0
        } else if v < 0.5 {
            1
        } else if v < 0.65 {
            2
        } else if v < 0.85 {
            3
        } else {
            4
        };
        let w = h2(x, y, sd + 1306.0);
        let (el, asym, twist) = match style {
            0 => (1.0 + 0.2 * w, 1.0, 0.0),
            2 => (1.6 + 0.8 * w, 1.0, 0.0),
            3 => (1.0 + 0.2 * w, 1.5 + 0.5 * h2(x, y, sd + 1307.0), 0.0),
            4 => (1.0 + 0.4 * h2(x, y, sd + 1308.0), 1.0, 0.6 + 0.4 * w),
            _ => (1.0, 1.0, 0.1),
        };
        let hz = Horn {
            x,
            y,
            style,
            dir: h2(x, y, sd + 1309.0) * std::f64::consts::PI,
            el,
            asym,
            twist,
            r: 0.35 + 0.35 * h2(x, y, sd + 1301.0),
            // (E4 review, 14 Dec, Proposed: twice the Atlas height, which read as rounded bumps)
            h: rel * (0.12 + 0.12 * h2(x, y, sd + 1302.0)) * a,
            arms: 3.0 + (h2(x, y, sd + 1303.0) * 2.0).floor(),
            ph: h2(x, y, sd + 1304.0) * std::f64::consts::TAU,
        };
        let q = r.horns.len() as u32;
        let c = |v: f64| (v.max(0.0) as usize).min(nt - 1);
        // (stretched shapes reach further than their radius along one way)
        let reach = hz.r * hz.el.sqrt() * hz.asym * 1.35;
        for tj in c(y - reach)..=c(y + reach) {
            for ti in c(x - reach)..=c(x + reach) {
                r.hindex[tj * nt + ti].push(q);
            }
        }
        r.horns.push(hz);
    }
    r
}

/// The rugged mountains at a point.
pub fn at(r: &Rugged, g: &Global, net: &Network, x: f64, y: f64) -> RAt {
    let a = r.strength(g, x, y);
    if a < 0.03 {
        return RAt::default();
    }
    let gk = g.m / 1000.0;
    let n = g.n;
    let e100 = |x: f64, y: f64| cubic(&g.e, n, x / gk - 0.5, y / gk - 0.5);
    let e0 = e100(x, y);
    let lo = cubic(&r.lo, n, x / gk - 0.5, y / gk - 0.5);
    let rel = cubic(&r.rel, n, x / gk - 0.5, y / gk - 0.5).max(0.05);
    // how high the point stands in its relief (Atlas: between the 35th and 90th percentiles)
    let hr = smoothc(0.35, 0.9, (e0 - lo) / rel);
    let t = ((y.max(0.0)) as usize).min(r.nt - 1) * r.nt + ((x.max(0.0)) as usize).min(r.nt - 1);
    // the 100 m slope: steep walls carry couloirs and bare rock
    let (sx, sy) = (
        (e100(x + 0.05, y) - e100(x - 0.05, y)) / 0.1,
        (e100(x, y + 0.05) - e100(x, y - 0.05)) / 0.1,
    );
    let sl = hypot(sx, sy);
    let wall = smoothc(0.35, 0.75, sl) * a;
    if hr <= 0.0 && wall <= 0.01 && r.hindex[t].is_empty() {
        return RAt::default();
    }
    // crests and hollows of the 100 m surface: the point against the mean of two rings
    let mut m = 0.0;
    for (rad, w) in [(0.12, 0.6), (0.24, 0.4)] {
        let mut s = 0.0;
        for q in 0..8 {
            let t = q as f64 / 8.0 * std::f64::consts::TAU;
            s += e100(x + rad * t.cos(), y + rad * t.sin());
        }
        m += w * s / 8.0;
    }
    let conv = e0 - m;
    let sharp = SHARP * conv * a * hr;
    // towers and notches along the crests (Atlas: warped ridged noise at two scales)
    let wx = x + 0.15 * (fbm(x / 0.4, y / 0.4, r.sd + 1310.0, 3) - 0.5);
    let wy = y + 0.15 * (fbm(x / 0.4 + 5.0, y / 0.4, r.sd + 1311.0, 3) - 0.5);
    let ch = rid(wx / 0.35, wy / 0.35, r.sd + 1312.0, 4).powf(1.6)
        + 0.35 * rid(wx / 0.13, wy / 0.13, r.sd + 1313.0, 3).powi(2)
        - 0.55;
    // schist and gneiss (E5b review, 14 Dec, user; Proposed): the crests break into blocky
    // steps along the foliation (ribs parallel to the strike, stepped), and gentle slopes stay
    // smooth (schist pastures) instead of carrying the granite's towers
    let ch = if super::geology::rock_at(g, x, y, r.sd) == super::v2::CRYSTALLINE
        && super::geology::schist(g, x, y, r.sd)
    {
        let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
        let st = 0.5
            * atan2(
                super::cover::lin(&g.fab_s, n, fx, fy),
                super::cover::lin(&g.fab_c, n, fx, fy),
            );
        let along = wx * cos(st) + wy * sin(st);
        let across = -wx * sin(st) + wy * cos(st);
        let v = 1.3 * rid(along / 0.5, across / 0.08, r.sd + 1316.0, 3).powf(1.4);
        // stepped: each rise ends in a small flat (blocky steps)
        let q4 = v * 4.0;
        let stepped = (q4.floor() + smoothc(0.65, 1.0, q4 - q4.floor())) / 4.0;
        (stepped - 0.5) * smoothc(0.3, 0.7, sl)
    } else {
        ch
    };
    let jag = JAG * a * rel * hr * ch * smoothc(-0.002, 0.01, conv);
    // horns: a pyramid with arêtes (Atlas: (1 - d/r)^1.3 × (0.4 + 0.6 arm²))
    let mut horn = 0.0;
    let mut arm_rock: f64 = 0.0;
    for &q in &r.hindex[t] {
        let h = &r.horns[q as usize];
        let (dx, dy) = (x - h.x, y - h.y);
        // in the horn's own frame: drawn out along its axis (oval), and steeper on the
        // axis's forward side (lopsided: the summit leans that way)
        let (u, w) = (
            dx * cos(h.dir) + dy * sin(h.dir),
            -dx * sin(h.dir) + dy * cos(h.dir),
        );
        let us = if u > 0.0 {
            u * h.asym
        } else {
            u / h.asym.sqrt()
        };
        // every horn a little irregular, a ragged one much more (user: noised, not forced)
        let d = hypot(us / h.el.sqrt(), w * h.el.sqrt())
            * (1.0
                + 0.5 * h.twist * (fbm(x / 0.12, y / 0.12, r.sd + 1315.0 + f64::from(q), 3) - 0.5));
        if d >= h.r {
            continue;
        }
        // the horn rises as its own steep form over the ground (E4 review, 14 Dec, Proposed: an
        // added bump vanished on steep ground): its summit stands h above the 100 m summit,
        // and the ground is raised to its flanks where they stand higher; the arêtes fall at
        // about 37 degrees, the faces between them at about 58, a cone's flanks at about 45
        // (a ragged horn is a pyramid or a cone, half and half)
        let cone = h.style == 1 || h.style == 2 || (h.style == 4 && h.arms < 3.5);
        let arm = if cone {
            0.5
        } else {
            let ang = (atan2(dy, dx) - h.ph
                + (0.5 + 1.5 * h.twist) * (fbm(d / 0.2, f64::from(q), r.sd + 1314.0, 2) - 0.5))
                * h.arms
                / std::f64::consts::TAU;
            let fr = ang - ang.floor();
            1.0 - (2.0 * fr - 1.0).abs()
        };
        let fall = if cone { 1.0 } else { 1.6 - 0.85 * arm * arm };
        let target = e100(h.x, h.y) + h.h - d * fall;
        // (never more than the horn's own height, fading to nothing at its edge, so it never
        // stands as a wall over ground that falls away faster than its flanks; raised only,
        // so the horn stays discreet: user, 14 Dec)
        let up = (target - e0).min(h.h * (1.0 - d / h.r)).max(0.0);
        horn = f64::max(horn, up);
        arm_rock = arm_rock.max(smoothc(0.005, 0.03, up) * (0.6 + 0.4 * arm));
    }
    // couloirs (Atlas avalanche gullies, ridged noise stretched down the walls): grooves along
    // the fall line with spurs left between them, oriented with `steer` so they bend with the
    // wall without turning to grit
    let mut gully = 0.0;
    if wall > 0.01 {
        let g4 = steer(atan2(sy, sx), 0.15, |c, s| {
            let along = x * c + y * s;
            let across = -x * s + y * c;
            let wa = across + 0.06 * (fbm(along / 0.3, across / 0.3, r.sd + 1326.0, 2) - 0.5);
            rid(wa / 0.12, along / 1.0, r.sd + 1320.0, 2).powi(4)
        });
        gully = -GULLY * wall * (0.6 + 0.8 * fbm(x / 0.5, y / 0.5, r.sd + 1327.0, 2)) * (g4 - 0.15);
    }
    let add = sharp + jag + horn + gully;
    if add.abs() < 1e-5 {
        return RAt::default();
    }
    // water first: nothing changes by streams, drainage lines, lakes and the sea
    let open = if add < 0.0 {
        gap_dug(g, net, x, y, -add)
    } else {
        gap(g, net, x, y, add)
    };
    let add = add * (1.0 - open);
    let gully = gully * (1.0 - open);
    // bare rock: steep faces (the slope of the 100 m surface, a lower threshold than elsewhere),
    // knife-edge crests and the horns' arêtes; broad tops keep their cover
    let steep = smoothc(0.45, 0.8, sl);
    let rock = (a * steep)
        .max(a * hr * smoothc(0.012, 0.03, conv + jag))
        .max(arm_rock * a)
        * (1.0 - open);
    RAt { add, rock, gully }
}
