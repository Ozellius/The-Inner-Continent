//! Volcanoes at their real size (M1 step 2c-4d), ported from the Biome Atlas prototype
//! (biomes.html ~3147-3190, stage 1; lava ~3480; lahar valleys and ash flats ~3921; landmark
//! reference "Volcanic"). Atlas lengths are 5 m pixels, here km.
//!
//! The world map holds each edifice as a smooth 1 km shape. As the Atlas detail sheets do
//! (`EB = E - VH`), the global pass takes that shape off and stamps the edifice's own body
//! instead (`body`), before its erosion: stratovolcanoes with a small summit crater, cinder
//! cones truncated with a bowl crater (45% breached on one side), shields, calderas (a steep
//! inner wall down to a flat floor at 0.42 of the height, which keeps its lake), maars (a wide
//! crater below the ground in a low tuff rim) and lava domes (steep-sided, flat-topped). Each
//! caldera gets one or two young cones on its floor or rim; 13% of the other small cones are
//! maars and 13% of the young ones lava domes. On 35% of dormant or old stratovolcanoes a flank
//! has collapsed: a horseshoe scar near the top.
//!
//! The 20 m tiles add the fine parts (`fine`) before their erosion: radial ravines (two sets of
//! ray-aligned grooves, the second twice as many and taking over down the flank, deeper on old
//! and wet volcanoes), the hummocks of a collapsed flank, the pulled-rug ridges of a lava dome,
//! and a little roughness. After erosion come the lava flows of the young vents (`lava`):
//! traced once on the global surface, they meander down the steepest slope and widen into
//! lobes, 3.5 m thick.

use super::global::cubic;
use super::js::{atan2, cos, exp, hypot, pow, sin, smoothc};
use super::noise::{fbm, h2, vn};
use super::world::{EdificeKind, World};

const TAU: f64 = std::f64::consts::TAU;
/// Caldera rim, as a share of the radius (Atlas CRC).
const CRC: f64 = 0.38;
/// Cone rim, as a share of the radius (Atlas rimU).
const RIM_U: f64 = 0.3;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Strato,
    Cone,
    Shield,
    Caldera,
    Maar,
    LDome,
}

/// One vent, at its real size (km).
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Vent {
    pub kind: Kind,
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub h: f64,
    /// 0 active (young), 1 dormant, 2 extinct.
    pub age: usize,
    /// Index in the vent list (its seed).
    pub id: usize,
    /// A breached cone's open side, or a collapsed flank's direction (radians).
    pub brk: Option<f64>,
    pub hum: Option<f64>,
    /// Lava dome: long axis and elongation.
    pub an: f64,
    pub el: f64,
    /// Ravine depth, km, and ravine count around.
    pub dm: f64,
    pub na: f64,
    /// Debris avalanche hummocks: x, y, radius km, height km.
    pub hummocks: Vec<[f64; 4]>,
    /// A summit horseshoe with a lava dome in it: its open side (radians).
    pub horse: Option<f64>,
}

/// The volcanic part of the global pass: the vents and the lava flows of the young ones.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct Volc {
    pub vents: Vec<Vent>,
    /// Lava flows: points x, y (km) and half-width (km).
    pub flows: Vec<Vec<[f64; 3]>>,
    /// Each flow's box (x0, y0, x1, y1), widened by its largest half-width.
    pub boxes: Vec<[f64; 4]>,
}

impl Volc {
    pub fn new(vents: Vec<Vent>, flows: Vec<Vec<[f64; 3]>>) -> Volc {
        let boxes = flows
            .iter()
            .map(|f| {
                f.iter()
                    .fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| {
                        let r = p[2] * 1.3;
                        [
                            b[0].min(p[0] - r),
                            b[1].min(p[1] - r),
                            b[2].max(p[0] + r),
                            b[3].max(p[1] + r),
                        ]
                    })
            })
            .collect();
        Volc {
            vents,
            flows,
            boxes,
        }
    }
}

/// Atlas `ridged`: ridged noise with weights 1, 1/2... and frequencies ×2.1.
fn ridged(x: f64, y: f64, s: f64, o: u32) -> f64 {
    let (mut t, mut a, mut f, mut n) = (0.0, 1.0, 1.0, 0.0);
    for i in 0..o {
        t += a * (1.0 - (2.0 * vn(x * f, y * f, s + f64::from(i) * 31.0) - 1.0).abs());
        n += a;
        a *= 0.5;
        f *= 2.1;
    }
    t / n
}

fn ang_d(a: f64, b: f64) -> f64 {
    let d = (a - b).abs() % TAU;
    if d > std::f64::consts::PI { TAU - d } else { d }
}

/// The vents of a world, from its edifices (lava-dome plateaus excepted, as in the Atlas).
pub fn vents(w: &World, sd: f64) -> Vec<Vent> {
    let s = sd + 1300.0;
    let mut v: Vec<Vent> = Vec::new();
    let base = |kind: Kind, x: f64, y: f64, r: f64, h: f64, age: usize| Vent {
        kind,
        x,
        y,
        r,
        h,
        age,
        id: 0,
        brk: None,
        hum: None,
        an: 0.0,
        el: 1.0,
        dm: 0.0,
        na: 8.0,
        hummocks: Vec::new(),
        horse: None,
    };
    let mut post = Vec::new();
    for ed in &w.edifices {
        let kind = match ed.kind {
            EdificeKind::Strato => Kind::Strato,
            EdificeKind::Cone => Kind::Cone,
            EdificeKind::Shield => Kind::Shield,
            EdificeKind::Caldera => Kind::Caldera,
            EdificeKind::Dome => continue,
        };
        // an old stratovolcano has lost a third of its height (Atlas, sheet volcano list)
        let h = ed.h
            * if kind == Kind::Strato && ed.age == 2 {
                0.7
            } else {
                1.0
            };
        let vi = v.len() as f64;
        v.push(base(kind, ed.x, ed.y, ed.r, h, ed.age.min(2)));
        // young cones on a caldera's floor or rim, tall enough to stand out of its lake
        if kind == Kind::Caldera {
            let nc = 1 + (h2(vi, 1.0, s) * 2.5).floor() as usize;
            for ci in 0..nc {
                let c = ci as f64;
                let an = h2(vi, c + 2.0, s + 1.0) * TAU;
                let ru = 0.15 + 0.5 * h2(vi, c + 2.0, s + 2.0);
                post.push(base(
                    Kind::Cone,
                    ed.x + cos(an) * ru * CRC * ed.r,
                    ed.y + sin(an) * ru * CRC * ed.r,
                    ed.r * CRC * (0.18 + 0.14 * h2(vi, c, s + 3.0)),
                    h * (0.4 + 0.25 * h2(vi, c, s + 4.0)),
                    0,
                ));
            }
        }
    }
    let n_own = v.len();
    // small vents only on ground where a cone can stand and be seen (A2, Proposed): not on a
    // steep slope (over 0.35) nor sunk in a valley (over 250 m below the ground 1.2 km
    // around); such a vent moves to the best place within about 4 km (at worst 1.4 times
    // these limits), its whole foot off the sea, lakes and other vents, or is left out
    let n_own = {
        let ground = |x: f64, y: f64| {
            let (fx, fy) = (x / w.kmpp - 0.5, y / w.kmpp - 0.5);
            cubic(&w.e, w.n, fx, fy) - cubic(&w.vh, w.n, fx, fy)
        };
        let side = w.n as f64 * w.kmpp;
        let bad = |x: f64, y: f64| {
            let h = 0.5;
            let sl = hypot(
                ground(x + h, y) - ground(x - h, y),
                ground(x, y + h) - ground(x, y - h),
            ) / (2.0 * h);
            let ring = (0..8)
                .map(|t| {
                    let t = f64::from(t) * TAU / 8.0;
                    ground(x + 1.2 * cos(t), y + 1.2 * sin(t))
                })
                .sum::<f64>()
                / 8.0;
            (sl / 0.35).max((ring - ground(x, y)) / 0.25)
        };
        let wet = |x: f64, y: f64| {
            let (i, j) = (
                ((x / w.kmpp) as usize).min(w.n - 1),
                ((y / w.kmpp) as usize).min(w.n - 1),
            );
            w.sea[j * w.n + i] != 0 || w.lake[j * w.n + i] != 0
        };
        let mut keep = vec![true; n_own];
        for i in 0..n_own {
            if !matches!(v[i].kind, Kind::Cone) || bad(v[i].x, v[i].y) <= 1.0 {
                continue;
            }
            let (mut best, mut at) = (f64::MAX, None);
            for q in 0..60 {
                let (rr, t) = (0.75 * f64::from(1 + q / 12), f64::from(q % 12) * TAU / 12.0);
                let (x, y) = (v[i].x + rr * cos(t), v[i].y + rr * sin(t));
                let r = v[i].r;
                if x < r
                    || y < r
                    || x > side - r
                    || y > side - r
                    || (0..9).any(|t| {
                        let (rr, t) = (if t == 8 { 0.0 } else { r }, f64::from(t) * TAU / 8.0);
                        wet(x + rr * cos(t), y + rr * sin(t))
                    })
                {
                    continue;
                }
                let clear = v.iter().enumerate().all(|(o, u)| {
                    // (a big volcano is the flank a cone may sit on, not an obstacle)
                    o == i
                        || !keep.get(o).copied().unwrap_or(true)
                        || matches!(u.kind, Kind::Strato | Kind::Shield | Kind::Caldera)
                        || hypot(u.x - x, u.y - y) > u.r + v[i].r
                });
                let b = bad(x, y);
                if clear && b <= 1.4 && b < best {
                    (best, at) = (b, Some((x, y)));
                }
            }
            match at {
                Some((x, y)) => (v[i].x, v[i].y) = (x, y),
                None => keep[i] = false,
            }
        }
        let mut q = 0;
        v.retain(|_| {
            q += 1;
            q > n_own || keep[q - 1]
        });
        v.extend(post);
        keep.iter().filter(|&&k| k).count()
    };
    for (i, vt) in v.iter_mut().enumerate() {
        let vi = i as f64;
        vt.id = i;
        // some small vents are maars or lava domes
        if vt.kind == Kind::Cone && i < n_own {
            let hm = h2(vi, 20.0, s + 5.0);
            if hm < 0.13 {
                vt.kind = Kind::Maar;
            } else if hm < 0.26 && vt.age <= 1 {
                vt.kind = Kind::LDome;
                vt.an = h2(vi, 21.0, s + 5.0) * std::f64::consts::PI;
                vt.el = 1.3 + 0.6 * h2(vi, 22.0, s + 5.0);
            }
        }
        if vt.kind == Kind::Cone && h2(vi, 7.0, s + 6.0) < 0.45 {
            vt.brk = Some(h2(vi, 8.0, s + 6.0) * TAU);
        }
        if vt.kind == Kind::Strato && vt.age >= 1 && h2(vi, 9.0, s + 6.0) < 0.35 {
            vt.hum = Some(h2(vi, 10.0, s + 6.0) * TAU);
        }
        // a summit horseshoe with a lava dome in it (Montagne Pelée, St Helens; user 19 Dec,
        // Proposed): a quarter of the young and dormant stratovolcanoes whose flank has not
        // collapsed (own seeds, `sd + 3454` on)
        if vt.kind == Kind::Strato
            && vt.age <= 1
            && vt.hum.is_none()
            && h2(vi, 1.0, sd + 3541.0) < 0.25
        {
            vt.horse = Some(h2(vi, 2.0, sd + 3541.0) * TAU);
        }
        // ravines: deeper on old and wet volcanoes (rain read at the vent)
        let (fx, fy) = (vt.x / w.kmpp - 0.5, vt.y / w.kmpp - 0.5);
        let pm = cubic(&w.p, w.n, fx, fy);
        let wet = 0.6 + 0.7 * smoothc(500.0, 2200.0, pm);
        let age_k = [0.25, 0.6, 1.0][vt.age];
        // heavy rain cuts as hard as age (user, 19 Dec: Montagne Pelée's deep ravines)
        let rain_k = smoothc(1200.0, 3200.0, pm);
        let kf = match vt.kind {
            Kind::Maar | Kind::LDome => 0.0,
            Kind::Cone => 0.35,
            Kind::Shield => 0.4,
            _ => 1.0,
        };
        vt.dm = kf * (5.0 + 45.0 * age_k + 40.0 * rain_k) * wet * (vt.h / 0.7).min(1.0) / 1000.0;
        vt.na = (TAU * 0.4 * vt.r / 0.35).max(8.0);
        // the hummocks of the collapsed flank, at its foot
        if let Some(hum) = vt.hum {
            let nh = 50 + (50.0 * h2(vi, 11.0, s + 7.0)) as usize;
            for hi in 0..nh {
                let k = hi as f64;
                let ha = hum + (h2(vi, k, s + 8.0) - 0.5) * 0.9;
                let hu = 0.75 + 0.8 * pow(h2(vi, k, s + 9.0), 0.7);
                let hr = 0.045 + 0.11 * h2(vi, k, s + 10.0);
                let hh = (6.0 + 22.0 * h2(vi, k, s + 11.0) * (1.6 - hu * 0.5)) / 1000.0;
                vt.hummocks.push([
                    vt.x + cos(ha) * hu * vt.r,
                    vt.y + sin(ha) * hu * vt.r,
                    hr,
                    hh,
                ]);
            }
        }
    }
    v
}

/// The reach of a vent, km: nothing of it lies farther from its centre.
pub fn reach(v: &Vent) -> f64 {
    let hum = v.hummocks.iter().fold(0.0f64, |m, h| {
        m.max(hypot(h[0] - v.x, h[1] - v.y) + 2.5 * h[2])
    });
    (v.r * 1.35).max(hum)
}

/// Depth of the summit craters of cones and stratovolcanoes at (x, y), km. The 20 m erosion
/// fills closed hollows, so the tiles fill the craters before it and dig them out after it
/// (maar bowls are large enough for the 100 m pass to keep their lake).
pub fn crater(vents: &[Vent], x: f64, y: f64) -> f64 {
    let mut c = 0.0;
    for v in vents {
        let u = hypot(x - v.x, y - v.y) / v.r;
        c += match v.kind {
            Kind::Cone if u < RIM_U => 0.32 * v.h * (1.0 - (u / RIM_U).powi(2)),
            Kind::Strato => strato_crater(v, x, y),
            _ => 0.0,
        };
    }
    c
}

/// A stratovolcano's summit crater depth at (x, y), km: a bowl with a ragged rim, not a compass
/// circle (user, 19 Dec), its size varying from vent to vent; none where a horseshoe opens the
/// summit (its own hollow).
fn strato_crater(v: &Vent, x: f64, y: f64) -> f64 {
    if v.horse.is_some() {
        return 0.0;
    }
    let (dx, dy) = (x - v.x, y - v.y);
    let d = hypot(dx, dy);
    let rc = v.r * 0.05 * (0.7 + 0.6 * h2(v.id as f64, 3.0, 3455.0));
    if d > rc * 1.4 {
        return 0.0;
    }
    let th = atan2(dy, dx);
    let vi = v.id as f64;
    let u = d / rc
        * (1.0 + 0.22 * (fbm(cos(th) * 1.8 + vi, sin(th) * 1.8, 3456.0 + vi * 7.0, 3) - 0.5) * 2.0);
    if u < 1.0 {
        0.07 * v.h * (1.0 - u * u)
    } else {
        0.0
    }
}

/// A summit horseshoe's frame at distance `d` and bearing `th` from its vent.
struct HorseFrame {
    rs: f64,
    along: f64,
    across: f64,
    ds: f64,
    depth: f64,
    w0: f64,
    hard: bool,
}

fn horse_frame(v: &Vent, d: f64, th: f64) -> Option<HorseFrame> {
    let dir = v.horse?;
    let vi = v.id as f64;
    let rs = (0.06 * v.r).clamp(0.4, 0.9) * (0.85 + 0.3 * h2(vi, 4.0, 3457.0));
    // three wall styles (user, 19 Dec): soft 30%, medium 40%, hard (cliff-walled) 30%
    let hs = h2(vi, 5.0, 3531.0);
    let (dk, dmax, w0) = if hs < 0.3 {
        (0.12, 0.3, 0.88)
    } else if hs < 0.7 {
        (0.16, 0.4, 0.93)
    } else {
        (0.22, 0.55, 0.97)
    };
    let along = d * cos(th - dir);
    let across = (d * sin(th - dir)).abs();
    // the hollow reaches further down its open side; a ragged rim
    let a = if along > 0.0 { along * 0.7 } else { along };
    let ds = hypot(a, across) / rs
        * (1.0 + 0.12 * (fbm(cos(th) * 2.2 + vi, sin(th) * 2.2, 3458.0 + vi * 7.0, 3) - 0.5) * 2.0);
    Some(HorseFrame {
        rs,
        along,
        across,
        ds,
        depth: (dk * v.h).min(dmax),
        w0,
        hard: hs >= 0.7,
    })
}

/// The hard-style summit horseshoes at (x, y), for the 20 m pass: (how much the point lies on
/// a wall, 0 to 1; the height to add, km). The 100 m pass softens a wall into a slope of
/// about 27°; the 20 m pass gathers it back into a step (the inner foot lowered, the lip
/// raised, the same overall shape) and draws it as rock. Fades out towards the opening.
pub fn horse_hard(vents: &[Vent], x: f64, y: f64) -> (f64, f64) {
    let (mut m, mut add) = (0.0f64, 0.0);
    for v in vents {
        if v.horse.is_none() {
            continue;
        }
        let (dx, dy) = (x - v.x, y - v.y);
        let d = hypot(dx, dy);
        if d > 0.2 * v.r + 2.0 {
            continue;
        }
        let Some(f) = horse_frame(v, d, atan2(dy, dx)) else {
            continue;
        };
        if !f.hard {
            continue;
        }
        let open = if f.along > 0.0 {
            smoothc(0.9 * f.rs, 0.6 * f.rs, f.across) * smoothc(0.0, 0.3 * f.rs, f.along)
        } else {
            0.0
        };
        let k = 1.0 - open;
        if k <= 0.0 {
            continue;
        }
        // a ragged lip at 100 to 300 m, the wall broken here and there by couloirs
        let vi = v.id as f64;
        let ds = f.ds
            * (1.0
                + 0.1 * (fbm(x / 0.25 + vi, y / 0.25, 3545.0, 3) - 0.5) * 2.0
                + 0.04 * (fbm(x / 0.08, y / 0.08 + vi, 3546.0, 2) - 0.5) * 2.0);
        let th = atan2(dy, dx);
        let gap = smoothc(
            0.62,
            0.72,
            fbm(cos(th) * 6.0 + vi, sin(th) * 6.0, 3547.0, 2),
        );
        let wd = 0.85 * f.depth * (1.0 - 0.6 * gap);
        let sharp = smoothc(1.02, 0.96, ds);
        let soft = smoothc(1.2, 0.75, ds);
        // (the lip raised fully, the foot lowered less, so little water stands at the foot)
        let step = sharp - soft;
        add -= k * wd * if step > 0.0 { 0.6 * step } else { step };
        m = m.max(k * (1.0 - gap) * smoothc(0.8, 0.9, ds).min(smoothc(1.12, 1.04, ds)));
    }
    (m, add)
}

/// A summit horseshoe (Montagne Pelée's Caldeira, St Helens): a hollow cut into the top with
/// steep walls, its floor falling towards its open side so it drains (no lake), a breach
/// running on down the flank below the opening, and a lava dome on the floor against its back
/// wall. `c` is the cone's height there; returns the new height, km.
fn horseshoe(v: &Vent, d: f64, th: f64, c: f64) -> f64 {
    let Some(f) = horse_frame(v, d, th) else {
        return c;
    };
    let (rs, along, across, ds, depth, w0) = (f.rs, f.along, f.across, f.ds, f.depth, f.w0);
    let (dir, vi) = (v.horse.unwrap_or(0.0), v.id as f64);
    // its floor: a plane falling towards the opening
    // (gently behind the vent, so the back wall keeps most of its height; steeply ahead)
    let tilt = if along > 0.0 { 0.8 } else { 0.3 };
    let floor = v.h - depth - tilt * depth * along / rs;
    let wall = smoothc(1.0, w0, ds);
    let mut h = c - wall * (c - floor).max(0.0);
    // the breach below the opening: it starts at the hollow's floor where the rim would be and
    // keeps falling with the flank, its depth below the cone tapering to nothing, so no dam
    let run = 0.3 * v.r;
    let a_rim = rs / 0.7;
    let c_rim = v.h * pow((1.0 - a_rim / v.r).max(0.0), 1.7);
    let d0 = (c_rim - (v.h - depth - 0.8 * depth * a_rim / rs)).max(0.0);
    if along > 0.5 * a_rim {
        let t = ((along - a_rim) / run).clamp(0.0, 1.0);
        let wb = rs * (0.8 - 0.45 * t);
        let side = smoothc(wb, wb * 0.6, across);
        h = h.min(c - d0 * (1.0 - t) * side);
    }
    // the dome, on the floor against the back wall
    let (px, py) = (d * cos(th), d * sin(th));
    let (cx, cy) = (-cos(dir) * 0.3 * rs, -sin(dir) * 0.3 * rs);
    let rd = 0.42 * rs;
    let dd = hypot(px - cx, py - cy) / rd
        * (1.0 + 0.2 * (fbm(px / 0.12 + vi, py / 0.12, 3459.0 + vi * 7.0, 2) - 0.5) * 2.0);
    h + 0.6 * depth * pow(smoothc(1.05, 0.4, dd), 0.7) * wall
}

/// The body of a vent at (x, y): height added, km (negative in craters below the ground), and
/// whether the point lies inside a caldera or maar crater.
pub fn body(v: &Vent, x: f64, y: f64) -> (f64, bool) {
    let (dx, dy) = (x - v.x, y - v.y);
    let d = hypot(dx, dy);
    let th = atan2(dy, dx);
    let vi = v.id as f64;
    let sdv = 1340.0 + vi * 7.0;
    let mut u = d / v.r;
    // a ragged outline, not a compass circle
    if matches!(v.kind, Kind::Caldera | Kind::Strato) {
        let k = if v.kind == Kind::Caldera { 0.16 } else { 0.08 };
        u *= 1.0 + k * (fbm(cos(th) * 1.6 + vi, sin(th) * 1.6, sdv + 3.0, 3) - 0.5) * 2.0;
    }
    if u > 1.1 && !(v.kind == Kind::Caldera && d / v.r < 1.15) {
        return (0.0, false);
    }
    let mut cald = false;
    let mut hh = match v.kind {
        Kind::Cone => {
            let mut hh = if u >= RIM_U {
                v.h * pow(((1.0 - u) / (1.0 - RIM_U)).max(0.0), 1.15)
            } else {
                v.h * (1.0 - 0.32 * (1.0 - (u / RIM_U).powi(2)))
            };
            if let Some(brk) = v.brk {
                let bf = smoothc(0.5, 0.15, ang_d(th, brk)) * smoothc(1.05, 0.5, u);
                let low = hh.min(v.h * 0.68 * ((1.0 - u) / (1.0 - RIM_U * 0.5)).min(1.0));
                hh = hh * (1.0 - bf) + low * bf;
            }
            hh
        }
        Kind::Strato => {
            let c = v.h * pow((1.0 - u).max(0.0), 1.7) - strato_crater(v, x, y);
            horseshoe(v, d, th, c)
        }
        Kind::Shield => v.h * pow((1.0 - u * u).max(0.0), 1.6),
        Kind::Maar => {
            if u < 0.64 {
                cald = true;
            }
            v.h * 0.22 * exp(-((u - 0.8) / 0.16).powi(2))
                - if u < 0.68 {
                    v.h * 0.55 * (1.0 - (u / 0.68).powi(2))
                } else {
                    0.0
                }
        }
        Kind::LDome => {
            let u2 = dome_u(v, dx, dy, th);
            if u2 > 1.15 {
                0.0
            } else {
                v.h * 0.9 * pow(smoothc(1.05, 0.72, u2), 0.7)
            }
        }
        Kind::Caldera => {
            // long gentle outer flanks up to the rim, then a steep inner wall down to a flat
            // floor; the outer foot stays near-round, only the rim is ragged
            let ue = d / v.r
                * (1.0 + 0.06 * (fbm(cos(th) * 1.6 + vi, sin(th) * 1.6, sdv + 3.0, 3) - 0.5) * 2.0);
            let outer = v.h * pow(((1.0 - ue) / (1.0 - CRC)).max(0.0), 1.35);
            let wall = smoothc(CRC * 0.97, CRC * 0.8, u);
            let floor_h = v.h * 0.42 - v.h * 0.04 * (1.0 - (u / (CRC * 0.8)).min(1.0).powi(2));
            if u < CRC * 0.95 {
                cald = true;
            }
            if u < CRC {
                floor_h + (v.h - floor_h) * (1.0 - wall) * (0.7 + 0.3 * smoothc(CRC * 0.8, CRC, u))
            } else {
                v.h.min(outer)
            }
        }
    };
    // the scar of the lost flank: an amphitheatre near the top, opening down the slope
    if let Some(hum) = v.hum {
        let aw = 0.45 + 0.6 * u;
        hh -= (v.h * 0.12).min(0.22)
            * smoothc(0.8, 0.2, u)
            * smoothc(0.03, 0.12, u)
            * pow(smoothc(aw, aw * 0.35, ang_d(th, hum)), 1.5);
    }
    (hh, cald)
}

/// A lava dome's distance measure (1 at its foot).
fn dome_u(v: &Vent, dx: f64, dy: f64, th: f64) -> f64 {
    let (ca, sa) = (cos(v.an), sin(v.an));
    let al = (dx * ca + dy * sa) / (v.r * 0.6 * v.el);
    let ac = (-dx * sa + dy * ca) / (v.r * 0.6);
    hypot(al, ac)
        * (1.0
            + 0.16
                * (fbm(
                    cos(th) * 2.0 + v.id as f64,
                    sin(th) * 2.0,
                    1345.0 + v.id as f64 * 7.0,
                    3,
                ) - 0.5)
                * 2.0)
}

/// The fine parts of all vents at (x, y), km: hummocks and lava-dome ridges added, the deepest
/// ravine taken off (where the ravines of two volcanoes cross, summing them would dig pits),
/// and a little roughness on the bodies, once for their total height.
pub fn fine_all(vents: &[Vent], x: f64, y: f64, sd: f64) -> (f64, f64) {
    let (mut add, mut gd, mut hh) = (0.0, 0.0f64, 0.0);
    let mut near = false;
    for v in vents {
        let rv = reach(v);
        if (x - v.x).abs() < rv && (y - v.y).abs() < rv {
            near = true;
            let (a, g) = fine(v, x, y);
            add += a;
            gd = gd.max(g);
            hh += body(v, x, y).0;
        }
    }
    if !near {
        return (0.0, 0.0);
    }
    // (the old ±10% bumps made 180 m humps on a big cone and hid its shape)
    let rough = (0.1 * hh.abs()).min(0.015) * 2.0 * (fbm(x / 0.15, y / 0.15, sd + 1347.0, 2) - 0.5);
    (add + rough, gd)
}

/// Large edifices (stratovolcanoes, shields) are stamped before the 100 m erosion, which joins
/// their ravines and the rivers into one network; small vents and calderas after it.
pub fn is_large(v: &Vent) -> bool {
    matches!(v.kind, Kind::Strato | Kind::Shield)
}

/// The deepest ravine at (x, y) averaged over a 100 m cell (3 × 3 samples), km: the ravine
/// floors are narrower than a cell, so a single sample would put rivers on and off them. Only
/// the vents `pick` keeps.
pub fn ravine_cell(
    vents: &[Vent],
    reach: &[f64],
    x: f64,
    y: f64,
    half: f64,
    pick: fn(&Vent) -> bool,
) -> f64 {
    let mut s = 0.0;
    for j in -1..=1 {
        for i in -1..=1 {
            let px = x + f64::from(i) * half * 2.0 / 3.0;
            let py = y + f64::from(j) * half * 2.0 / 3.0;
            let mut gd = 0.0f64;
            for (v, &rv) in vents.iter().zip(reach) {
                if pick(v) && (px - v.x).abs() < rv && (py - v.y).abs() < rv {
                    gd = gd.max(fine(v, px, py).1);
                }
            }
            s += gd;
        }
    }
    s / 9.0
}

/// The fine parts of a vent at (x, y), km: what it adds (collapse hummocks, the ridges of a
/// lava dome's top) and its ravine depth.
pub fn fine(v: &Vent, x: f64, y: f64) -> (f64, f64) {
    let (dx, dy) = (x - v.x, y - v.y);
    let d = hypot(dx, dy);
    let mut add = 0.0;
    for hm in &v.hummocks {
        let dh = hypot(x - hm[0], (y - hm[1]) * 1.3);
        if dh < 2.5 * hm[2] {
            add += hm[3] * exp(-(dh / hm[2]).powi(2));
        }
    }
    let u = d / v.r;
    if u > 1.1 {
        return (add, 0.0);
    }
    let th = atan2(dy, dx);
    let sdv = 1340.0 + v.id as f64 * 7.0;
    if v.kind == Kind::LDome {
        let u2 = dome_u(v, dx, dy, th);
        if u2 < 1.15 {
            add += v.h
                * 0.035
                * sin(u2 * 26.0 + 2.0 * fbm(x / 0.2, y / 0.2, sdv + 6.0, 2))
                * smoothc(1.0, 0.6, u2)
                * smoothc(0.05, 0.3, u2);
        }
    }
    let mut gd = 0.0;
    // radial ravines, born below the summit and multiplying down the flanks; a soft warp so
    // none is ruler-straight; outside the caldera wall
    if (v.kind != Kind::Caldera || u > CRC * 1.25) && v.dm > 0.002 && u > 0.05 && u < 1.05 {
        let gully = |t: f64, n: f64| pow(ridged(t / TAU * n, d / 1.6, sdv, 2), 2.5);
        let tw = th + 0.2 * (fbm(x / 0.55, y / 0.55, sdv + 1.0, 2) - 0.5) / d.max(0.3);
        let (g1, g2) = if tw > -2.6 {
            (gully(tw, v.na), gully(tw, 2.0 * v.na))
        } else {
            // across the ±π seam the two readings are blended, so the grooves meet
            let tb = smoothc(-std::f64::consts::PI, -2.6, tw);
            (
                gully(tw + TAU, v.na) * (1.0 - tb) + gully(tw, v.na) * tb,
                gully(tw + TAU, 2.0 * v.na) * (1.0 - tb) + gully(tw, 2.0 * v.na) * tb,
            )
        };
        let mix = smoothc(0.35, 0.7, u);
        gd = v.dm
            * (g1 * (1.0 - 0.5 * mix) + g2 * mix * 0.8)
            * smoothc(0.05, 0.2, u)
            * smoothc(1.05, 0.7, u)
            * if v.kind == Kind::Caldera {
                smoothc(CRC * 1.25, CRC * 1.6, u) * 0.6
            } else {
                1.0
            };
    }
    (add, gd)
}

/// Lava flows from the young vents (Atlas ~3482), traced on a surface `e(x, y)` (km): 2 or 3
/// per vent (3 when active), from 0.3 of the radius, stepping 20 m down the steepest slope with
/// a wobble, 1.2 to 2.8 km long, 30 m wide at first and widening to 150 m; they stop at the sea
/// or the world's edge.
pub fn flows(
    vents: &[Vent],
    size_km: f64,
    sd: f64,
    e: impl Fn(f64, f64) -> f64,
    sea: impl Fn(f64, f64) -> bool,
) -> Vec<Vec<[f64; 3]>> {
    let s = sd + 1360.0;
    let mut out = Vec::new();
    let young: Vec<&Vent> = vents
        .iter()
        .filter(|v| {
            v.age <= 1
                && matches!(
                    v.kind,
                    Kind::Strato | Kind::Cone | Kind::Shield | Kind::Caldera
                )
        })
        .collect();
    for (vi, v) in young.iter().enumerate() {
        let nf = if v.age == 0 { 3 } else { 2 };
        for fi in 0..nf {
            let key = (vi * 9 + fi) as f64;
            let an = h2(key, 1.0, s) * TAU;
            let (mut x, mut y) = (v.x + cos(an) * v.r * 0.3, v.y + sin(an) * v.r * 0.3);
            let len = 60 + (80.0 * h2(key, 2.0, s)) as usize;
            let mut wv = 0.03;
            let mut path = Vec::with_capacity(len);
            let hd = 0.02;
            for st in 0..len {
                let gx = (e(x + hd, y) - e(x - hd, y)) / (2.0 * hd);
                let gy = (e(x, y + hd) - e(x, y - hd)) / (2.0 * hd);
                let gl = hypot(gx, gy).max(1e-9);
                // a flow on a smooth cone would run ruler-straight down the slope: it meanders
                // and spreads in lobes
                let wob =
                    2.2 * (fbm(st as f64 / 9.0, fi as f64 * 3.7, s + 2.0 + vi as f64, 2) - 0.5);
                let (ddx, ddy) = (-gx / gl, -gy / gl);
                let (c2, s2) = (cos(wob), sin(wob));
                x += 0.02 * (ddx * c2 - ddy * s2);
                y += 0.02 * (ddx * s2 + ddy * c2);
                if x < 0.0 || y < 0.0 || x > size_km || y > size_km || sea(x, y) {
                    break;
                }
                path.push([x, y, wv]);
                wv = (wv + 0.00125).min(0.15);
            }
            if path.len() > 1 {
                out.push(path);
            }
        }
    }
    out
}

/// What the volcanoes give one 20 m point after erosion: the lava's thickness (km) and
/// whether the ground is fresh lava (a flow, or the young vent's top).
pub fn lava(vo: &Volc, x: f64, y: f64, sd: f64) -> (f64, bool) {
    let mut th = 0.0f64;
    for (fl, b) in vo.flows.iter().zip(&vo.boxes) {
        if x < b[0] || y < b[1] || x > b[2] || y > b[3] {
            continue;
        }
        for p in fl {
            if (p[0] - x).abs() > 0.25 || (p[1] - y).abs() > 0.25 {
                continue;
            }
            let r2 = p[2] * (0.8 + 0.5 * fbm(p[0] / 0.075, p[1] / 0.075, sd + 1363.0, 2));
            let d = hypot(x - p[0], y - p[1]);
            if d < r2 {
                th = th.max(0.0035 * (1.0 - (d / r2).powi(2)));
            }
        }
    }
    let mut fresh = th > 0.0015;
    if !fresh {
        for v in &vo.vents {
            if v.age > 1
                || !matches!(
                    v.kind,
                    Kind::Strato | Kind::Cone | Kind::Shield | Kind::Caldera
                )
            {
                continue;
            }
            // a ragged edge (user, 6 Dec: not a circle): lobes of a few km, a wobble of a few
            // hundred metres, and a speckled fringe where lava and the ground around it mix
            let r0 = v.r * if v.age == 0 { 0.4 } else { 0.22 };
            let rr = r0
                * (1.0
                    + 0.8 * (fbm(x / (0.5 * r0), y / (0.5 * r0), sd + 1365.0, 3) - 0.5)
                    + 0.3 * (fbm(x / 0.35, y / 0.35, sd + 1366.0, 3) - 0.5)
                    + 0.2 * (fbm(x / 0.1, y / 0.1, sd + 1364.0, 2) - 0.5));
            let p = smoothc(rr * 1.25, rr * 0.8, hypot(x - v.x, y - v.y));
            if p > 0.0 && fbm(x / 0.025, y / 0.025, sd + 1367.0, 2) < 0.15 + 0.9 * p {
                fresh = true;
                break;
            }
        }
    }
    (th, fresh)
}

/// Ash flats around an active vent (Atlas ~3928): flat ground (slope under 0.1) between 0.55
/// and 1.7 radii of an active stratovolcano, caldera or shield, in patches. Returns the mask
/// (bare above 0).
pub fn ash_m(vo: &Volc, x: f64, y: f64, slope: f64, sd: f64) -> f64 {
    let mut b = -1.0f64;
    for v in &vo.vents {
        if v.age != 0 || !matches!(v.kind, Kind::Strato | Kind::Caldera | Kind::Shield) {
            continue;
        }
        let u = hypot(x - v.x, y - v.y) / v.r;
        if u > 0.55 && u < 1.7 {
            b = b.max(
                ((0.1 - slope) / 0.02).min((fbm(x / 0.45, y / 0.45, sd + 1365.0, 3) - 0.48) / 0.04),
            );
        }
    }
    b
}

/// The vents whose lahars run down their valleys: young and dormant stratovolcanoes,
/// calderas and shields.
pub fn lahar_vents(vo: &Volc) -> impl Iterator<Item = &Vent> {
    vo.vents
        .iter()
        .filter(|v| v.age <= 1 && matches!(v.kind, Kind::Strato | Kind::Caldera | Kind::Shield))
}

/// Lahar floors (Atlas ~3924): below a young or dormant stratovolcano, caldera or shield,
/// every valley cell draining 0.3 km² or more between 0.3 and 2.2 radii stamps a floor of grey
/// volcanic sand whose width grows downstream (60 to 180 m, less on a dormant volcano); never
/// on slopes over 0.3. `a` is the drainage area in cells of the detail routing. Sets the
/// cells' lahar flag.
pub fn lahar(vo: &Volc, cells: &mut [super::tile::CellOut], blk: super::detail::Area, a: &[f32]) {
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
    use super::tile::{CELL_KM, DRY};
    let lv: Vec<&Vent> = lahar_vents(vo).collect();
    if lv.is_empty() {
        return;
    }
    let ck = CELL_KM;
    let pos = |k: usize| {
        (
            (cx0 + k % nx) as f64 * ck + ck / 2.0,
            (cy0 + k / nx) as f64 * ck + ck / 2.0,
        )
    };
    let mut lag = vec![0f32; nx * ny];
    for (k, &ar) in a.iter().enumerate().take(nx * ny) {
        let ak = f64::from(ar) * ck * ck;
        if ak < 0.3 {
            continue;
        }
        let (x, y) = pos(k);
        for v in &lv {
            let u = hypot(x - v.x, y - v.y) / v.r;
            if !(0.3..=2.2).contains(&u) {
                continue;
            }
            let wv = if v.age == 0 { 1.0 } else { 0.7 }
                * (0.06 + 0.12 * ((1.0 + ak).log10() / 1.2).min(1.0))
                * smoothc(0.3, 0.7, u)
                * smoothc(2.2, 1.6, u);
            let rc = (wv / ck).ceil() as i64;
            let (ci, cj) = ((k % nx) as i64, (k / nx) as i64);
            for dj in -rc..=rc {
                for di in -rc..=rc {
                    let (ii, jj) = (ci + di, cj + dj);
                    if ii < 0 || jj < 0 || ii >= nx as i64 || jj >= ny as i64 {
                        continue;
                    }
                    let dd = hypot(di as f64, dj as f64) * ck;
                    let val = ((wv - dd) / 0.015) as f32;
                    let k2 = jj as usize * nx + ii as usize;
                    if val > lag[k2] {
                        lag[k2] = val;
                    }
                }
            }
        }
    }
    for k in 0..nx * ny {
        if lag[k] <= 0.5 || cells[k].water != DRY {
            continue;
        }
        let (i, j) = (k % nx, k / nx);
        if i == 0 || j == 0 || i + 1 >= nx || j + 1 >= ny {
            continue;
        }
        let e = |q: usize| f64::from(cells[q].e);
        let sx = (e(k + 1) - e(k - 1)) / (2.0 * ck);
        let sy = (e(k + nx) - e(k - nx)) / (2.0 * ck);
        let steep = if hypot(sx, sy) > 0.3 { 2.0 } else { 0.0 };
        if f64::from(lag[k]) - 0.5 - steep > 0.0 {
            cells[k].lahar = true;
        }
    }
}
