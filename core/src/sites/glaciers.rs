//! Glaciers as places (slice 2; user, 19 Dec: glaciers are played, so they are counted).
//!
//! An ice cap drains through many glaciers, so the ice is split by where it flows: each ice cell
//! follows the steepest way down over the ice to the last ice cell before open ground (its
//! snout), and ice reaching snouts closer than `snout_join_m` is one glacier.

use super::land::Land;
use crate::worldgen::tile::CELL_KM;

pub struct Glacier {
    pub cells: Vec<usize>,
    /// Its lowest ice (the snout) and highest ice.
    pub snout: usize,
    pub top: usize,
    pub area_ha: f64,
    /// From the snout to the farthest ice, km.
    pub length_km: f64,
}

fn find(p: &mut [u32], mut a: u32) -> u32 {
    while p[a as usize] != a {
        p[a as usize] = p[p[a as usize] as usize];
        a = p[a as usize];
    }
    a
}

pub fn find_all(l: &Land, r: &super::rules::Glacier) -> Vec<Glacier> {
    split(l.side, &l.e, |k| l.ground[k] == 3, r)
}

/// The glaciers of a square of `n` cells a side, of heights `e`, whose ice is where `ice` says.
pub fn split(
    n: usize,
    e: &[f32],
    ice: impl Fn(usize) -> bool,
    r: &super::rules::Glacier,
) -> Vec<Glacier> {
    // each ice cell's next cell down over the ice (itself at a snout or a hollow)
    let down: Vec<u32> = (0..n * n)
        .map(|k| {
            if !ice(k) {
                return u32::MAX;
            }
            let (x, y) = (k % n, k / n);
            let mut best = k;
            for b in y.saturating_sub(1)..=(y + 1).min(n - 1) {
                for a in x.saturating_sub(1)..=(x + 1).min(n - 1) {
                    let q = b * n + a;
                    if ice(q) && e[q] < e[best] {
                        best = q;
                    }
                }
            }
            best as u32
        })
        .collect();
    // the snout each ice cell drains to
    let mut snout = vec![u32::MAX; n * n];
    let mut path = Vec::new();
    for k in 0..n * n {
        if down[k] == u32::MAX || snout[k] != u32::MAX {
            continue;
        }
        path.clear();
        let mut c = k;
        while snout[c] == u32::MAX && down[c] as usize != c {
            path.push(c);
            c = down[c] as usize;
        }
        let s = if snout[c] != u32::MAX {
            snout[c]
        } else {
            c as u32
        };
        snout[c] = s;
        for &q in &path {
            snout[q] = s;
        }
    }
    // snouts closer than snout_join_m are one glacier's
    let mut snouts: Vec<usize> = (0..n * n).filter(|&k| snout[k] == k as u32).collect();
    snouts.sort_unstable();
    let rad = ((r.snout_join_m / 1000.0 / CELL_KM).ceil() as usize).max(1);
    let mut parent: Vec<u32> = (0..snouts.len() as u32).collect();
    let mut grid: std::collections::HashMap<(usize, usize), Vec<usize>> = Default::default();
    for (i, &k) in snouts.iter().enumerate() {
        grid.entry(((k % n) / rad, (k / n) / rad))
            .or_default()
            .push(i);
    }
    for (i, &k) in snouts.iter().enumerate() {
        let (gx, gy) = ((k % n) / rad, (k / n) / rad);
        for by in gy.saturating_sub(1)..=gy + 1 {
            for bx in gx.saturating_sub(1)..=gx + 1 {
                for &j in grid.get(&(bx, by)).map_or(&[][..], |v| &v[..]) {
                    let q = snouts[j];
                    let d = ((k % n) as f64 - (q % n) as f64)
                        .hypot((k / n) as f64 - (q / n) as f64)
                        * CELL_KM
                        * 1000.0;
                    if j != i && d <= r.snout_join_m {
                        let (a, b) = (find(&mut parent, i as u32), find(&mut parent, j as u32));
                        if a != b {
                            parent[a.max(b) as usize] = a.min(b);
                        }
                    }
                }
            }
        }
    }
    let mut group: std::collections::BTreeMap<u32, Vec<usize>> = Default::default();
    let idx: std::collections::HashMap<usize, u32> = snouts
        .iter()
        .enumerate()
        .map(|(i, &k)| (k, i as u32))
        .collect();
    for k in 0..n * n {
        if snout[k] != u32::MAX {
            let g = find(&mut parent, idx[&(snout[k] as usize)]);
            group.entry(g).or_default().push(k);
        }
    }
    let ha = CELL_KM * CELL_KM * 100.0;
    // slivers of an ice cap (under merge_below_ha) join the glacier they share the longest edge
    // with, smallest first; a small glacier standing alone stays
    let mut groups: Vec<Vec<usize>> = group.into_values().collect();
    let mut lab = vec![u32::MAX; n * n];
    for (g, cells) in groups.iter().enumerate() {
        for &k in cells {
            lab[k] = g as u32;
        }
    }
    let mut gp: Vec<u32> = (0..groups.len() as u32).collect();
    let mut size: Vec<usize> = groups.iter().map(|c| c.len()).collect();
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by_key(|&g| (groups[g].len(), g));
    let small = (r.merge_below_ha / ha) as usize;
    for g in order {
        let root = find(&mut gp, g as u32) as usize;
        if size[root] >= small {
            continue;
        }
        let mut edge: std::collections::BTreeMap<u32, usize> = Default::default();
        for &k in &groups[g] {
            let (x, y) = (k % n, k / n);
            for q in [
                (x > 0).then(|| k - 1),
                (x + 1 < n).then(|| k + 1),
                (y > 0).then(|| k - n),
                (y + 1 < n).then(|| k + n),
            ]
            .into_iter()
            .flatten()
            {
                if lab[q] != u32::MAX {
                    let o = find(&mut gp, lab[q]);
                    if o as usize != root {
                        *edge.entry(o).or_default() += 1;
                    }
                }
            }
        }
        if let Some((&o, _)) = edge.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))) {
            gp[root] = o;
            size[o as usize] += size[root];
        }
    }
    let mut merged: std::collections::BTreeMap<u32, Vec<usize>> = Default::default();
    for (g, cells) in groups.iter_mut().enumerate() {
        let o = find(&mut gp, g as u32);
        merged.entry(o).or_default().extend(std::mem::take(cells));
    }
    merged
        .into_values()
        .filter_map(|cells| {
            let area_ha = cells.len() as f64 * ha;
            if area_ha < r.min_area_ha {
                return None;
            }
            let low = *cells
                .iter()
                .min_by(|&&a, &&c| e[a].total_cmp(&e[c]).then(a.cmp(&c)))
                .unwrap();
            let top = *cells
                .iter()
                .max_by(|&&a, &&c| e[a].total_cmp(&e[c]).then(c.cmp(&a)))
                .unwrap();
            let pos = |k: usize| {
                let c = |v: usize| (v as f64 + 0.5) * CELL_KM;
                (c(k % n), c(k / n))
            };
            let (lx, ly) = pos(low);
            let length_km = cells
                .iter()
                .map(|&k| {
                    let (x, y) = pos(k);
                    (x - lx).hypot(y - ly)
                })
                .fold(0.0, f64::max);
            Some(Glacier {
                cells,
                snout: low,
                top,
                area_ha,
                length_km,
            })
        })
        .collect()
}
