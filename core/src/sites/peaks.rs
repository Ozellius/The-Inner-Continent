//! Summits and cols (PL2, found places): topographic prominence on the 20 m land.
//!
//! The cells are taken from the highest down, joining each to the land already taken around it.
//! Where two pieces of land meet, the lower piece's top is a summit whose prominence is its
//! height above that meeting cell, its key col. A piece that never meets a higher one (an
//! island, or the highest land) stands on the sea, or on the lowest land when there is none.

use super::land::Land;
use super::par::{key, par_map};

pub struct Peak {
    /// The top cell.
    pub k: usize,
    /// Prominence, km.
    pub prom: f32,
    /// The key col and the top of the higher land beyond it (none for the highest of a piece).
    pub col: Option<usize>,
    pub parent: Option<usize>,
    /// Distance to the nearest higher ground, km (none for the highest point).
    pub iso: Option<f64>,
}

fn find(p: &mut [u32], mut a: u32) -> u32 {
    while p[a as usize] != a {
        let g = p[p[a as usize] as usize];
        p[a as usize] = g;
        a = g;
    }
    a
}

/// Every top of at least `min_prom` km of prominence, highest first.
pub fn find_peaks(l: &Land, min_prom: f32) -> Vec<Peak> {
    let n = l.side;
    let e = &l.e;
    let mut order: Vec<u64> = (0..n * n)
        .filter(|&k| !l.sea(k))
        .map(|k| (u64::from(!key(e[k])) << 32) | k as u64)
        .collect();
    order.sort_unstable();
    let base = if l.water.contains(&crate::worldgen::tile::SEA) {
        0.0
    } else {
        order.last().map_or(0.0, |&o| e[(o & 0xffff_ffff) as usize])
    };
    const NONE: u32 = u32::MAX;
    let mut parent = vec![NONE; n * n];
    let mut top = vec![NONE; n * n];
    let mut peaks = Vec::new();
    let higher = |a: u32, b: u32| {
        (e[a as usize], std::cmp::Reverse(a)) > (e[b as usize], std::cmp::Reverse(b))
    };
    for &o in &order {
        let c = (o & 0xffff_ffff) as u32;
        let (cx, cy) = (c as usize % n, c as usize / n);
        let mut roots: Vec<u32> = Vec::with_capacity(8);
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                let (x, y) = (cx as i64 + dx, cy as i64 + dy);
                if (dx, dy) == (0, 0) || x < 0 || y < 0 || x >= n as i64 || y >= n as i64 {
                    continue;
                }
                let k = y as usize * n + x as usize;
                if parent[k] == NONE {
                    continue;
                }
                let r = find(&mut parent, k as u32);
                if !roots.contains(&r) {
                    roots.push(r);
                }
            }
        }
        if roots.is_empty() {
            parent[c as usize] = c;
            top[c as usize] = c;
            continue;
        }
        // the piece with the highest top goes on; the others end here, at their key col
        let mut best = roots[0];
        for &r in &roots[1..] {
            if higher(top[r as usize], top[best as usize]) {
                best = r;
            }
        }
        for &r in &roots {
            if r == best {
                continue;
            }
            let t = top[r as usize] as usize;
            let prom = e[t] - e[c as usize];
            if prom >= min_prom {
                peaks.push(Peak {
                    k: t,
                    prom,
                    col: Some(c as usize),
                    parent: Some(top[best as usize] as usize),
                    iso: None,
                });
            }
            parent[r as usize] = best;
        }
        parent[c as usize] = best;
    }
    for k in 0..n * n {
        if parent[k] == k as u32 {
            let t = top[k] as usize;
            let prom = e[t] - base;
            if prom >= min_prom {
                peaks.push(Peak {
                    k: t,
                    prom,
                    col: None,
                    parent: None,
                    iso: None,
                });
            }
        }
    }
    peaks.sort_by(|a, b| e[b.k].total_cmp(&e[a.k]).then(a.k.cmp(&b.k)));
    isolation(l, &mut peaks);
    peaks
}

/// Distance from each top to the nearest higher cell, searched block by block outward.
fn isolation(l: &Land, peaks: &mut [Peak]) {
    const B: usize = 25;
    let n = l.side;
    let nb = n.div_ceil(B);
    let mut bmax = vec![f32::MIN; nb * nb];
    for (k, &h) in l.e.iter().enumerate() {
        let b = (k / n / B) * nb + (k % n) / B;
        bmax[b] = bmax[b].max(h);
    }
    let isos = par_map(peaks, |p| {
        let h = l.e[p.k];
        let (px, py) = (p.k % n, p.k / n);
        let (bx, by) = ((px / B) as i64, (py / B) as i64);
        let mut best = f64::MAX;
        for r in 0..nb as i64 {
            let lower = ((r - 1).max(0) as usize * B) as f64;
            if lower * lower > best {
                break;
            }
            for j in by - r..=by + r {
                for i in bx - r..=bx + r {
                    if (j - by).abs() != r && (i - bx).abs() != r {
                        continue;
                    }
                    if i < 0 || j < 0 || i >= nb as i64 || j >= nb as i64 {
                        continue;
                    }
                    if bmax[j as usize * nb + i as usize] <= h {
                        continue;
                    }
                    for y in j as usize * B..((j as usize + 1) * B).min(n) {
                        for x in i as usize * B..((i as usize + 1) * B).min(n) {
                            if l.e[y * n + x] > h {
                                let d =
                                    (x as f64 - px as f64).powi(2) + (y as f64 - py as f64).powi(2);
                                best = best.min(d);
                            }
                        }
                    }
                }
            }
        }
        (best < f64::MAX).then(|| best.sqrt() * crate::worldgen::tile::CELL_KM)
    });
    for (p, i) in peaks.iter_mut().zip(isos) {
        p.iso = i;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_tops_and_their_col() {
        // two cones, 1000 m and 800 m, slopes 0.5, meeting at 500 m (2.2 km across), in a 4 km
        // square
        let cone = |x: f64, y: f64, cx: f64, h: f64| h - 0.5 * ((x - cx).hypot(y - 2.0));
        let l = Land::test(200, |x, y| {
            cone(x, y, 1.2, 1.0).max(cone(x, y, 2.8, 0.8)).max(0.1)
        });
        let p = find_peaks(&l, 0.03);
        assert_eq!(p.len(), 2, "two summits");
        assert!(
            (p[0].prom - 0.9).abs() < 0.01,
            "the highest stands on the lowest land"
        );
        assert!(
            (p[1].prom - 0.3).abs() < 0.02,
            "800 m top over a 500 m col: {}",
            p[1].prom
        );
        let c = p[1].col.unwrap();
        let (cx, _) = l.pos(c);
        assert!(
            (cx - 2.2).abs() < 0.1,
            "the col sits where the cones meet: {cx}"
        );
        assert_eq!(p[1].parent, Some(p[0].k));
        // ground higher than the 800 m top starts 0.4 km from the big top, 1.2 km away
        assert!(
            (p[1].iso.unwrap() - 1.2).abs() < 0.1,
            "isolation {:?}",
            p[1].iso
        );
    }
}
