//! Structured ground (trial, user idea of 4 Dec): the inner ground varies at every scale, so
//! erosion stops cutting evenly spaced parallel gullies ("comb valleys").
//!
//! Design, Terrain generation steps 1 to 3: structure (faults, straight valleys, folds), layered
//! rocks folded and tilted, and erosion by hardness. This module gives the 100 m pass a hardness
//! field made of three parts:
//!
//! 1. **Patches** at six sizes (8 km down to 250 m), scattered over the whole surface: soft-edged
//!    ellipses, each harder or softer than the ground around (intrusions, lenses, resistant beds).
//!    Streams bend around hard ones and gather in soft ones.
//! 2. **Beds** along the structural grain where it is clear: alternating hard and soft bands,
//!    warped, so valleys run parallel along the soft bands, then divide and join where the beds
//!    pinch out (trellis drainage).
//! 3. **Joints**: rare straight weak lines in two sets, one across the grain: straight valley
//!    segments and cross valleys.
//!
//! Every random value is a hash of position and seed (no random stream), so the field is the
//! same whatever order cells are read in, and a tile can read it again later.

use super::js::{cos, sin, sqrt};
use super::noise::{fbm, h2, steer};

/// Patch sizes, km, and how much each counts.
const SCALES: [(f64, f64); 6] = [
    (8.0, 0.9),
    (4.0, 0.85),
    (2.0, 0.8),
    (1.0, 0.7),
    (0.5, 0.55),
    (0.25, 0.4),
];

/// Hardness anomaly at (x, y) km: about -1.5 to 1.5, positive is harder.
/// `grain` is the direction ridges run (radians), `clear` how clear it is (0 to 1).
pub fn hardness(x: f64, y: f64, sd: f64, grain: f64, clear: f64) -> f64 {
    let mut h = 0.0;
    // 1. patches
    for (si, &(l, wgt)) in SCALES.iter().enumerate() {
        let s = sd + 600.0 + si as f64 * 13.0;
        let (pi, pj) = ((x / l).floor(), (y / l).floor());
        for dj in -1..=1 {
            for di in -1..=1 {
                let (ci, cj) = (pi + f64::from(di), pj + f64::from(dj));
                if h2(ci, cj, s + 1.0) > 0.85 {
                    continue; // some gaps: coverage is uneven
                }
                let cx = (ci + h2(ci, cj, s + 2.0)) * l;
                let cy = (cj + h2(ci, cj, s + 3.0)) * l;
                let a = l * (0.5 + 0.4 * h2(ci, cj, s + 4.0));
                let b = a * (0.3 + 0.7 * h2(ci, cj, s + 5.0));
                // long patches follow the grain where it is clear, else any direction
                let ang = if h2(ci, cj, s + 6.0) < clear {
                    grain + (h2(ci, cj, s + 7.0) - 0.5) * 0.8
                } else {
                    h2(ci, cj, s + 7.0) * 3.14159
                };
                let (dx, dy) = (x - cx, y - cy);
                let (u, v) = (
                    dx * cos(ang) + dy * sin(ang),
                    -dx * sin(ang) + dy * cos(ang),
                );
                let r2 = (u / a) * (u / a) + (v / b) * (v / b);
                if r2 < 1.0 {
                    let f = (1.0 - r2) * (1.0 - r2);
                    h += wgt * f * (h2(ci, cj, s + 8.0) - 0.5) * 2.0;
                }
            }
        }
    }
    // 2. beds along the grain
    if clear > 0.05 {
        let beds = steer(grain, 0.0, |c, s| {
            let (u, v) = (x * c + y * s, -x * s + y * c);
            let warp = 1.5 * (fbm(u / 6.0, v / 3.0, sd + 620.0, 3) - 0.5);
            let thick = 0.9 + 0.8 * fbm(u / 9.0, v / 9.0, sd + 621.0, 2); // bed spacing, km
            let s1 = sin(6.28318 * (v / thick + warp));
            let s2 = sin(6.28318 * (v / (thick * 0.37) + 1.7 * warp));
            let bed = s1.signum() * sqrt(s1.abs()) * 0.7 + 0.12 * s2;
            // beds pinch out along strike
            let keep = (fbm(u / 4.0, v / 2.0, sd + 622.0, 2) - 0.35).clamp(0.0, 0.3) / 0.3;
            keep * bed
        });
        // kept weak: strong beds draw long swirling bands (user review, 4 Dec)
        h += 0.4 * clear * beds;
    }
    // 3. joints: straight weak lines, 5 km lattice, two sets
    let l = 5.0;
    let s = sd + 640.0;
    let set_a = grain + 1.5708; // across the grain
    let set_b = h2(0.0, 0.0, s) * 3.14159; // a regional set
    let (pi, pj) = ((x / l).floor(), (y / l).floor());
    for dj in -1..=1 {
        for di in -1..=1 {
            let (ci, cj) = (pi + f64::from(di), pj + f64::from(dj));
            if h2(ci, cj, s + 1.0) > 0.45 {
                continue;
            }
            let cx = (ci + h2(ci, cj, s + 2.0)) * l;
            let cy = (cj + h2(ci, cj, s + 3.0)) * l;
            let half = l * (0.25 + 0.6 * h2(ci, cj, s + 4.0));
            let ang = if h2(ci, cj, s + 5.0) < 0.5 {
                set_a
            } else {
                set_b
            } + (h2(ci, cj, s + 6.0) - 0.5) * 0.3;
            let (dx, dy) = (x - cx, y - cy);
            let along = dx * cos(ang) + dy * sin(ang);
            let across = (-dx * sin(ang) + dy * cos(ang)).abs();
            let width = 0.15;
            if along.abs() < half && across < width {
                let end = ((half - along.abs()) / 0.8).min(1.0); // fades at the tips
                h -= 1.2 * end * (1.0 - across / width);
            }
        }
    }
    h
}
