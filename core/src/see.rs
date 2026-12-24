//! What the explorer sees from where they stand (design: Viewshed, Real vision; a port of the
//! prototype's `walkView`): rays all round from eye height, the relief hides what lies behind
//! it, and plants dim the view below their height (density x dimming a metre). Only the ground
//! counts here, neither the light nor the weather: they shorten the distances afterwards.

use crate::mapdraw::Cover;
use crate::mapdraw::js::fbm;
use crate::sites::par::par_map;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;

/// Metres of a cell.
const CELL: f64 = 20.0;
/// Rays advance by this share of a cell.
const STEP: f64 = 0.5;

pub struct Seen {
    /// Each cell: 0 hidden, else how clearly it shows, 1 to 255 (255: nothing in between).
    pub clear: Vec<u8>,
    /// How much farther a cell seems than it is, so the zones of sight never form circles:
    /// 0 to 255 for x 0.75 to 1.25.
    pub stretch: Vec<u8>,
}

/// Mean height of the trees of each stand, m, by its row in `forest_stands.csv`: the middle of
/// each species' usual heights (`tree_heights.csv`), weighed by its share of the stand.
pub fn stand_heights(root: &Path) -> Result<Vec<f64>, String> {
    let read = |f: &str| -> Result<Vec<Value>, String> {
        let p = root.join("data/game").join(f);
        let s = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        serde_json::from_str(&s).map_err(|e| format!("{f}: {e}"))
    };
    let mut tall = HashMap::new();
    for t in read("sky/tree_heights.json")? {
        let (id, a, b) = (t["id"].as_str(), t["from"].as_f64(), t["to"].as_f64());
        let (Some(id), Some(a), Some(b)) = (id, a, b) else {
            return Err(format!("tree_heights.json: {t}"));
        };
        tall.insert(id.to_string(), (a + b) / 2.0);
    }
    read("world/forest_stands.json")?
        .iter()
        .map(|s| {
            let (mut sum, mut all) = (0.0, 0.0);
            for part in s["species_mix"].as_str().unwrap_or("").split(';') {
                let Some((id, share)) = part.trim().split_once(':') else {
                    continue;
                };
                let share: f64 = share.parse().map_err(|_| format!("species mix: {part}"))?;
                let h = tall
                    .get(id)
                    .ok_or(format!("tree_heights.csv has no {id}"))?;
                sum += h * share;
                all += share;
            }
            Ok(if all > 0.0 { sum / all } else { 0.0 })
        })
        .collect()
}

/// Height (m) and dimming (a metre) of what stands on each cell, smoothed over about 60 m: a
/// forest is a zone, not single trees.
fn screens(root: &Path, cv: &Cover) -> Result<(Vec<f64>, Vec<f64>), String> {
    let table = |f: &str, h: &str| -> Result<Vec<(f64, f64)>, String> {
        let p = root.join("data/game/world").join(f);
        let s = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let v: Vec<Value> = serde_json::from_str(&s).map_err(|e| format!("{f}: {e}"))?;
        let num = |t: &Value, k: &str| t[k].as_f64().unwrap_or(0.0);
        Ok(v.iter()
            .map(|t| (num(t, h), num(t, "sight_dimming")))
            .collect())
    };
    let plants = table("vegetation_types.json", "canopy")?;
    let grounds = table("ground_types.json", "obstacle_height")?;
    let of = |t: &[(f64, f64)], k: u8| t.get(k as usize).copied().unwrap_or((0.0, 0.0));
    let stands = stand_heights(root)?;
    let (mut h, mut dim) = (Vec::new(), Vec::new());
    for k in 0..cv.n * cv.n {
        let d = f64::from(cv.vd[k]) / 255.0;
        let ((ch, cd), (gh, gd)) = (of(&plants, cv.v[k]), of(&grounds, cv.g[k]));
        // trees are as tall as their stand
        let stand = cv.stand.as_ref().map_or(0, |s| s[k] as usize);
        let ch = match stands.get(stand) {
            Some(&s) if s > 0.0 && crate::testmap::trees(cv.v[k]) => s,
            _ => ch,
        };
        h.push((ch * (d / 0.25).min(1.0)).max(gh));
        dim.push(cd * d + gd);
    }
    Ok((blur(&h, cv.n, 3), blur(&dim, cv.n, 3)))
}

/// Means over 3 x 3 cells, `times` over.
fn blur(v: &[f64], n: usize, times: usize) -> Vec<f64> {
    let mut a = v.to_vec();
    for _ in 0..times {
        let b = a.clone();
        for (k, o) in a.iter_mut().enumerate() {
            let (i, j) = (k % n, k / n);
            let (mut t, mut c) = (0.0, 0.0);
            for y in j.saturating_sub(1)..(j + 2).min(n) {
                for x in i.saturating_sub(1)..(i + 2).min(n) {
                    t += b[y * n + x];
                    c += 1.0;
                }
            }
            *o = t / c;
        }
    }
    a
}

/// What shows from the point (`x`, `y`), km from the square's corner, up to `far` m away.
pub fn from(
    root: &Path,
    cv: &Cover,
    x: f64,
    y: f64,
    far: f64,
    eye: f64,
    most: f64,
) -> Result<Seen, String> {
    let (tall, dim) = screens(root, cv)?;
    Ok(look((cv.n, &cv.e, &tall, &dim), (x, y), far, eye, most))
}

/// `from`, over a square of cells: its side, their heights (km), the height (m) of what stands
/// on them and its dimming (a metre). A line runs from the eye to each place: it shows when no
/// ground crosses the line, dimmed by the plants whose tops the line passes under.
fn look(
    (n, e, tall, dim): (usize, &[f32], &[f64], &[f64]),
    (x, y): (f64, f64),
    far: f64,
    eye: f64,
    most: f64,
) -> Seen {
    let (x0, y0) = (x * 1000.0 / CELL - 0.5, y * 1000.0 / CELL - 0.5);
    let ground = |x: f64, y: f64| {
        let (x, y) = (
            x.clamp(0.0, n as f64 - 1.001),
            y.clamp(0.0, n as f64 - 1.001),
        );
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f64, y - j as f64);
        let h = |a: usize, b: usize| f64::from(e[b * n + a]) * 1000.0;
        (h(i, j) * (1.0 - fx) + h(i + 1, j) * fx) * (1.0 - fy)
            + (h(i, j + 1) * (1.0 - fx) + h(i + 1, j + 1) * fx) * fy
    };
    let z0 = ground(x0, y0) + eye;
    // no farther than the square's farthest corner
    let c = n as f64;
    let reach = (far / CELL).min(x0.max(c - x0).hypot(y0.max(c - y0)));
    let rays = ((std::f64::consts::TAU * reach * 1.2).ceil() as usize).max(360);
    let one = |a: &usize| -> Vec<(usize, f32)> {
        let (dy, dx) = (*a as f64 / rays as f64 * std::f64::consts::TAU).sin_cos();
        let mut out = Vec::new();
        // the steps behind: distance, top of the plants, their dimming (only where there is any)
        let mut screen: Vec<(f64, f64, f64)> = Vec::new();
        let mut horizon = f64::MIN;
        let mut r = STEP;
        while r <= reach {
            let (x, y) = (x0 + dx * r, y0 + dy * r);
            if x < 0.0 || y < 0.0 || x > c - 1.0 || y > c - 1.0 {
                break;
            }
            let k = y.round() as usize * n + x.round() as usize;
            let (g, m) = (ground(x, y), r * CELL);
            let rise = (g + tall[k].max(0.3) - z0) / m;
            if rise >= horizon {
                let mut dimmed = 0.0;
                for &(d, top, by) in &screen {
                    if z0 + rise * d < top {
                        dimmed += by * STEP * CELL;
                        if dimmed > most {
                            break;
                        }
                    }
                }
                if dimmed <= most {
                    out.push((k, (1.0 - 0.6 * dimmed / most) as f32));
                }
            }
            horizon = horizon.max((g - z0) / m);
            if dim[k] > 1e-5 {
                screen.push((m, g + tall[k], dim[k]));
            }
            r += STEP;
        }
        out
    };
    let mut best = vec![0.0f64; n * n];
    for (k, v) in par_map(&(0..rays).collect::<Vec<_>>(), one)
        .into_iter()
        .flatten()
    {
        best[k] = best[k].max(f64::from(v));
    }
    // the ground round one's feet
    for (k, v) in best.iter_mut().enumerate() {
        if ((k % n) as f64 - x0).hypot((k / n) as f64 - y0) <= 2.3 {
            *v = 1.0;
        }
    }
    // a cell missed between seen ones is filled, a lone one is kept
    let soft = blur(&best, n, 1);
    let clear = (0..n * n)
        .map(|k| {
            let v = if best[k] > 0.0 {
                best[k]
            } else if soft[k] > 0.3 {
                soft[k].max(0.4)
            } else {
                0.0
            };
            (v * 255.0).round() as u8
        })
        .collect();
    let stretch = (0..n * n)
        .map(|k| {
            (fbm((k % n) as f64 / 14.0, (k / n) as f64 / 14.0, 4561.0, 3).clamp(0.0, 1.0) * 255.0)
                as u8
        })
        .collect();
    Seen { clear, stretch }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat plain, a wood 20 m high across it, and the explorer on a knoll of each height: what
    /// shows of the treetops, and how far behind the wood the ground shows again.
    #[test]
    fn one_sees_over_a_wood_from_higher_up() {
        let n = 200;
        let wood = |i: usize| (40..60).contains(&i);
        let at = |v: f64| {
            (0..n * n)
                .map(|k| if wood(k % n) { v } else { 0.0 })
                .collect()
        };
        let (tall, dim): (Vec<f64>, Vec<f64>) = (at(20.0), at(0.05));
        // the knoll stands 600 m before the wood; shares of the cells seen on the middle row
        let sees = |knoll: f32| {
            let mut e = vec![0.0f32; n * n];
            for (k, h) in e.iter_mut().enumerate() {
                if (k % n).abs_diff(10) <= 1 && (k / n).abs_diff(100) <= 1 {
                    *h = knoll / 1000.0;
                }
            }
            let s = look((n, &e, &tall, &dim), (0.21, 2.01), 4000.0, 2.0, 2.3);
            let row = |i: &usize| s.clear[100 * n + i] > 0;
            let tops = (43..60).filter(row).count() as f64 / 17.0;
            // the ground shows again this far behind the wood, m
            let behind = (62..n).find(row).map(|i| (i - 60) as f64 * CELL);
            (tops, behind)
        };
        // the eye below the tops: the front of the wood only
        assert_eq!(sees(17.0), (0.0, None));
        // the eye a metre over the tops: the treetops, not the ground behind (20 km of it hidden)
        let (tops, behind) = sees(19.0);
        assert!(tops > 0.9 && behind.is_none(), "{tops} {behind:?}");
        // from higher the ground shows again: trees 20 m high, whose far edge is 1 km away, hide
        // 1 km x 20 / (eye - 20) of it, a little less through the thin tops
        for (knoll, hidden) in [(28.0, 2000.0), (38.0, 1000.0), (78.0, 333.0)] {
            let (tops, behind) = sees(knoll);
            let m = behind.unwrap();
            assert!(
                tops > 0.9 && m <= hidden + 20.0 && m > 0.7 * hidden,
                "{knoll}: {m}"
            );
        }
    }

    #[test]
    fn stands_have_their_own_heights() {
        let h = stand_heights(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).unwrap();
        assert_eq!((h.len(), h[0]), (27, 0.0));
        // crawling pine to flooded forest
        assert!(h[1..].iter().all(|v| (1.0..45.0).contains(v)), "{h:?}");
        let mut m: Vec<i64> = h[1..].iter().map(|v| (v / 3.0) as i64).collect();
        m.sort_unstable();
        m.dedup();
        assert!(m.len() >= 8, "{h:?}");
    }
}
