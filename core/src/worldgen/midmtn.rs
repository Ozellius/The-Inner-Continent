//! Mid-mountains (M1 step 2c-4i), ported from the Biome Atlas: folded limestone (Vercors,
//! Chartreuse, Bauges, Saou, Céüse, Dévoluy references; Atlas ~3334–3352) and worn crystalline
//! mountains (Taillefer, Ariège; Atlas `midK`, ~3224).
//!
//! **Folded limestone.** One thick hard bed, folded into long waves along the range. Where the
//! eroded ground stands above the bed's base, the bed caps it: the ground rises to the bed top
//! (at most the bed's thickness), so where erosion has cut through the bed its edge stands as a
//! cliff band over the soft marl below; where the bed still caps the ground it forms broad,
//! gently dipping plateaus; a syncline left high stands as a perched cliff-ringed basin. Below
//! the bed the ground counts as soft rock (marl combes, forested). The traced rivers drained the
//! ground before the folding and keep their way: where the bed would bar them they cut narrow
//! gorges (cluses) through it.
//!
//! The Atlas folds one sheet along its trend; here the fold axis follows the local strike (the
//! 100 m fabric), turned through `steer` so the waves bend with the range without breaking into
//! grit, and the strengths are 100 m fields (`rugged::Rugged::mid_at`), so tiles stay seamless.
//! The Atlas's plunge (a tilt across the whole sheet) becomes a slow noise, and the bed's level
//! (a sheet quantile there) follows the local relief.
//!
//! **Worn crystalline.** High crystalline ground of medium relief that was not cold: the summits
//! are rounded (the 20 m texture's bumps flattened on the upper part of the relief, as the Atlas
//! pulls its surface towards a blurred copy there), and bare rock needs a steeper face.

use super::global::Global;
use super::js::{atan2, smoothc};
use super::landforms::{Landforms, water_near};
use super::noise::{fbm, h2, steer};
use super::rivers::{Network, RPoint};
use super::v2;

/// Seed offset of this module's noises.
const SEED: f64 = 1900.0;

/// The fold waves of a world: wavelength (km), phase, and the axis' turn from the strike (rad).
/// Per world, as the Atlas draws them per sheet (380 to 800 px at 5 m).
fn waves(sd: f64) -> (f64, f64, f64) {
    let r = |i: f64| h2(i, 170.0, sd + SEED);
    (
        (380.0 + 420.0 * r(2.0)) * 0.005,
        r(3.0) * std::f64::consts::TAU,
        (r(1.0) - 0.5) * 0.8,
    )
}

/// The structural grain at (x, y): the 100 m fabric (a doubled-angle vector) averaged over about
/// 2 km, as an angle (rad).
fn grain(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    let (mut c, mut s) = (0.0, 0.0);
    for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let (fx, fy) = ((x + dx) / gk - 0.5, (y + dy) / gk - 0.5);
        c += super::global::cubic(&g.fab_c, g.n, fx, fy);
        s += super::global::cubic(&g.fab_s, g.n, fx, fy);
    }
    0.5 * atan2(s, c)
}

/// What the folded limestone does at a point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fold {
    /// The new height, km.
    pub e: f64,
    /// Strength here (0 to 1).
    pub k: f64,
    /// Inside the bed (1) or below it (0): below it, in strong folds, the ground is marl.
    pub cut: f64,
}

/// Folded limestone strength at (x, y) (Atlas `preK`, with its mesa and tower terms).
pub fn fold_k(lf: &Landforms, g: &Global, x: f64, y: f64) -> f64 {
    let (_, pre, _, _) = lf.rugged.mid_at(g, x, y);
    if pre <= 0.05 {
        return 0.0;
    }
    let (mesa, _) = super::dry::mesa_fields(&lf.dry, g, x, y);
    pre * (1.0 - (mesa * 2.0).min(1.0)) * (1.0 - super::karst::tower_k(g, x, y))
}

/// The fold's bed at (x, y): its base, its mean base and its thickness, km (`turn`, `lam`, `ph`:
/// the world's waves).
fn bed(lf: &Landforms, g: &Global, x: f64, y: f64, sd: f64) -> (f64, f64, f64) {
    let s = sd + SEED;
    let (lam, ph, turn) = waves(sd);
    let (_, _, hr, rel) = lf.rugged.mid_at(g, x, y);
    let relm = rel * 1000.0;
    // bed thickness and fold amplitude (Atlas, m), here km
    let t = (0.25 * relm + 60.0).clamp(90.0, 300.0) / 1000.0;
    let af = (0.5 * relm + 80.0).clamp(150.0, 700.0) / 1000.0;
    // the bed's mean base: a share of the way up the local relief (Atlas: a sheet quantile, 35 to
    // 65 %, minus half the bed), varying from range to range; the Atlas's plunge (a tilt across
    // the sheet) is a slow wave here
    let gk = g.m / 1000.0;
    let e0 = super::global::cubic(&g.e, g.n, x / gk - 0.5, y / gk - 0.5);
    let lo = e0 - hr * rel;
    let qf = 0.35 + 0.3 * fbm(x / 25.0, y / 25.0, s, 2);
    let plunge = 0.25 * (fbm(x / 12.0, y / 12.0, s + 1.0, 2) - 0.5);
    let hm = lo + qf * rel - 0.5 * t + plunge;
    // the waves across the axis, warped (Atlas w: 300 and 110 px), with a slow change of
    // thickness along it (Atlas: 260 px along, 900 across)
    let w = 0.18 * lam * 2.0 * (fbm(x / 1.5, y / 1.5, s + 2.0, 2) - 0.5)
        + 0.06 * lam * 2.0 * (fbm(x / 0.55, y / 0.55, s + 3.0, 2) - 0.5);
    let ax = grain(g, x, y) + turn;
    let wave = steer(ax, 0.0, |ca, sa| {
        let u = -x * sa + y * ca;
        let v = x * ca + y * sa;
        af * (std::f64::consts::TAU * (u + w) / lam + ph).cos()
            + 0.35 * t * 2.0 * (fbm(v / 1.3, u / 4.5, s + 4.0, 2) - 0.5)
    });
    (
        hm + wave + 0.03 * (fbm(x / 0.6, y / 0.6, s + 5.0, 2) - 0.5),
        hm,
        t,
    )
}

/// Does the stream run inside the bed for long around its point `i` (at least four of five
/// points within 0.3 km up and down its line)? Then it is no cluse but a valley the bed has
/// been worn back from.
fn long_run(lf: &Landforms, g: &Global, pts: &[RPoint], i: usize, sd: f64) -> bool {
    let mut arc = vec![0.0f64; pts.len()];
    for q in 1..pts.len() {
        arc[q] = arc[q - 1] + (pts[q].x - pts[q - 1].x).hypot(pts[q].y - pts[q - 1].y);
    }
    let mut inside = 0;
    for off in [-0.3, -0.15, 0.0, 0.15, 0.3] {
        let a = arc[i] + off;
        let q = arc.partition_point(|&v| v < a).min(pts.len() - 1);
        let p = &pts[q];
        if p.z > bed(lf, g, p.x, p.y, sd).0 {
            inside += 1;
        }
    }
    inside >= 4
}

/// The folded bed on the eroded height `e` (km) at (x, y), on `rock`; `riv`: the nearest traced
/// stream (distance from its line, water level, width m, reach), which cuts a cluse through the
/// bed.
#[allow(clippy::too_many_arguments)]
pub fn fold(
    lf: &Landforms,
    g: &Global,
    net: &Network,
    x: f64,
    y: f64,
    e: f64,
    rock: u8,
    riv: Option<(f64, f64, f64, u32)>,
    sd: f64,
) -> Fold {
    let none = Fold {
        e,
        k: 0.0,
        cut: 1.0,
    };
    if rock != v2::LIMESTONE {
        return none;
    }
    let pre = fold_k(lf, g, x, y);
    // the Atlas folds a sheet whose preK passes 0.25; here the strength fades in around it
    let k = smoothc(0.15, 0.35, pre) * (pre * 1.5).min(1.0);
    if k <= 0.01 || water_near(g, x, y, 0.03) || lf.cold.ice_dist(g, x, y) < 0.1 {
        return none;
    }
    let s = sd + SEED;
    let (mut hb, hm, t) = bed(lf, g, x, y, sd);
    // a stream that runs inside the bed for long: the bed is worn back from its valley, so it
    // flows between rims set back up the valley sides, not in a gorge
    let mut cluse = None;
    if let Some((d, z, wm, ri)) = riv {
        let hw = wm / 2000.0;
        if d < hw + 0.6 {
            let pts = &net.reaches[ri as usize].pts;
            let i = (0..pts.len())
                .min_by(|&a, &b| {
                    let da = (pts[a].x - x).hypot(pts[a].y - y);
                    let db = (pts[b].x - x).hypot(pts[b].y - y);
                    da.total_cmp(&db)
                })
                .unwrap_or(0);
            if long_run(lf, g, pts, i, sd) {
                let m = 0.03 + 0.04 * fbm(x / 0.4, y / 0.4, s + 7.0, 2);
                hb += (z + m - hb).max(0.0) * smoothc(hw + 0.6, hw + 0.2, d);
            } else {
                cluse = Some((d, z, hw));
            }
        }
    }
    let top = hb + t;
    // below the bed: soft marls; inside it: the cap, a broad gently dipping plateau (its top
    // follows the fold only weakly); above it, the softer cover stripped back to the bed top
    let cut = smoothc(hb - 0.004, hb + 0.004, e);
    let cap_t = hm + t + 0.22 * (hb - hm);
    let cap_s = cap_t + 0.3 * (top.min(e + t) - cap_t).max(0.0);
    let nf = if cut > 0.0 {
        let lift = e.max(cap_s.min(e + t)) - if e > cap_s { 0.65 * (e - cap_s) } else { 0.0 };
        e + (lift - e) * cut
    } else {
        e
    };
    let mut f = e + (nf - e) * k;
    // cluses (Atlas: the streams that drained the ground before the folding keep their way where
    // they cross a band): the raised bed is cut down to steep walls rising from the water (Atlas
    // 1.3 plus up to 0.6 of noise per unit of distance, beyond 4 px of the line)
    if let Some((d, z, hw)) = cluse
        && f - e > 0.002
        && d < hw + 0.18
    {
        let b = (d - hw - 0.02).max(0.0);
        let wall = z + b * (1.3 + 0.6 * fbm(x / 0.2, y / 0.2, s + 6.0, 2));
        if wall < f {
            f = f.min(wall).max(e.min(f));
        }
    }
    Fold { e: f, k, cut }
}

/// Worn crystalline mountains at (x, y) on `rock`: how much the 20 m bumps are flattened on the
/// upper part of the relief (Atlas: the surface pulled 0.75 midK of the way towards a blurred
/// copy between the 55th and 95th percentiles), and the mid-mountain strength (0 to 1), which
/// also raises the slope bare rock needs.
pub fn worn(lf: &Landforms, g: &Global, x: f64, y: f64, rock: u8) -> (f64, f64) {
    let (mid, _, hr, _) = lf.rugged.mid_at(g, x, y);
    if mid <= 0.15 || rock != v2::CRYSTALLINE {
        return (0.0, mid);
    }
    // the Atlas rounds a sheet whose midK passes 0.2: faded in around it
    (
        0.75 * mid * smoothc(0.15, 0.25, mid) * smoothc(0.55, 0.95, hr),
        mid,
    )
}
