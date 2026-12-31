//! Water places (found): lakes and their islands, falls, and rapids with their water grade
//! (KC2, KC10).

use super::land::Land;
use crate::worldgen::rivers::RPoint;
use crate::worldgen::tile::{CELL_KM, LAKE, OXBOW, POND, SEA};

pub struct Lake {
    /// Its water cells.
    pub part: Vec<usize>,
    /// The lake cell nearest its middle.
    pub k: usize,
    pub cells: usize,
    /// Kind of most of its water: lake, tarn (pond) or oxbow.
    pub kind: &'static str,
    pub level: f64,
    pub islands: Vec<Island>,
}

pub struct Island {
    /// Its land cells.
    pub part: Vec<usize>,
    pub k: usize,
    pub cells: usize,
    /// Highest point above the lake, m.
    pub rise: f64,
}

fn still(w: u8) -> bool {
    matches!(w, LAKE | POND | OXBOW)
}

fn label4(n: usize, inside: impl Fn(usize) -> bool) -> (Vec<u32>, Vec<Vec<usize>>) {
    let mut lab = vec![u32::MAX; n * n];
    let mut parts = Vec::new();
    for s in 0..n * n {
        if lab[s] != u32::MAX || !inside(s) {
            continue;
        }
        let id = parts.len() as u32;
        let mut piece = vec![s];
        lab[s] = id;
        let mut i = 0;
        while i < piece.len() {
            let k = piece[i];
            i += 1;
            let (x, y) = (k % n, k / n);
            let mut go = |j: usize| {
                if lab[j] == u32::MAX && inside(j) {
                    lab[j] = id;
                    piece.push(j);
                }
            };
            if x > 0 {
                go(k - 1);
            }
            if x + 1 < n {
                go(k + 1);
            }
            if y > 0 {
                go(k - n);
            }
            if y + 1 < n {
                go(k + n);
            }
        }
        parts.push(piece);
    }
    (lab, parts)
}

pub fn lakes(l: &Land, r: &super::rules::Lake) -> Vec<Lake> {
    let n = l.side;
    let ha = CELL_KM * CELL_KM * 100.0;
    let (llab, lparts) = label4(n, |k| still(l.water[k]));
    let mut lakes: Vec<Option<Lake>> = lparts
        .iter()
        .map(|p| {
            if (p.len() as f64) * ha < r.min_area {
                return None;
            }
            let (mut sx, mut sy) = (0.0, 0.0);
            let mut count = [0usize; 3];
            let mut level = 0.0;
            for &k in p {
                let (x, y) = l.pos(k);
                sx += x;
                sy += y;
                level += f64::from(l.e[k]);
                count[match l.water[k] {
                    POND => 1,
                    OXBOW => 2,
                    _ => 0,
                }] += 1;
            }
            let m = p.len() as f64;
            let (mx, my) = (sx / m, sy / m);
            let k = *p
                .iter()
                .min_by(|&&a, &&b| {
                    let (ax, ay) = l.pos(a);
                    let (bx, by) = l.pos(b);
                    (ax - mx)
                        .hypot(ay - my)
                        .total_cmp(&(bx - mx).hypot(by - my))
                        .then(a.cmp(&b))
                })
                .unwrap();
            let kind = match (0..3)
                .max_by_key(|&i| (count[i], std::cmp::Reverse(i)))
                .unwrap()
            {
                1 => "tarn",
                2 => "oxbow",
                _ => "lake",
            };
            Some(Lake {
                part: p.clone(),
                k,
                cells: p.len(),
                kind,
                level: level / m,
                islands: Vec::new(),
            })
        })
        .collect();
    drop(lparts);
    // islands: land not touching the map edge or the sea, ringed by one lake
    let (_, iparts) = label4(n, |k| !still(l.water[k]));
    for p in iparts {
        let mut ring = u32::MAX;
        let mut ok = true;
        let mut top = f32::MIN;
        for &k in &p {
            let (x, y) = (k % n, k / n);
            if x == 0 || y == 0 || x == n - 1 || y == n - 1 || l.water[k] == SEA {
                ok = false;
                break;
            }
            top = top.max(l.e[k]);
            for j in [k - 1, k + 1, k - n, k + n] {
                let lj = llab[j];
                if lj != u32::MAX {
                    if ring == u32::MAX {
                        ring = lj;
                    } else if ring != lj {
                        ok = false;
                    }
                }
            }
            if !ok {
                break;
            }
        }
        if !ok || ring == u32::MAX || (p.len() as f64) * ha < r.island_min_area {
            continue;
        }
        // as wide as island_min_width: a block of that side fits in it
        let w = ((r.island_min_width / 1000.0 / CELL_KM).round() as usize).max(1);
        let set: std::collections::HashSet<usize> = p.iter().copied().collect();
        let wide = p.iter().any(|&k| {
            let (x, y) = (k % n, k / n);
            x + w <= n
                && y + w <= n
                && (0..w).all(|j| (0..w).all(|i| set.contains(&((y + j) * n + x + i))))
        });
        if !wide {
            continue;
        }
        if let Some(lk) = lakes[ring as usize].as_mut() {
            let k = *p
                .iter()
                .max_by(|&&a, &&b| l.e[a].total_cmp(&l.e[b]).then(b.cmp(&a)))
                .unwrap();
            lk.islands.push(Island {
                k,
                cells: p.len(),
                part: p,
                rise: (f64::from(top) - lk.level) * 1000.0,
            });
        }
    }
    lakes.into_iter().flatten().collect()
}

pub struct Rapid {
    /// Head and foot, km.
    pub head: (f64, f64),
    pub foot: (f64, f64),
    /// The water's line from head to foot, km.
    pub pts: Vec<(f64, f64)>,
    pub length_m: f64,
    pub drop_m: f64,
    /// 2 for II, 3 for III, 4 for IV+ (portage).
    pub grade: u8,
    pub width: f64,
    /// The least year-round flow index along it (1 = never dry).
    pub flow: f64,
    /// The line it is on (index in `Land::lines`).
    pub line: usize,
    /// Its first and last points on it.
    pub span: (usize, usize),
}

/// A point of a river that runs under a glacier: no stretch holds or crosses it.
const UNDER_ICE: u8 = 9;

/// The water grade of each point of a line (0 flat, 1 to 4 for I to IV+; 0 where no boat fits).
pub fn grades(
    pts: &[RPoint],
    r: &super::rules::Rapid,
    in_fall: impl Fn(f64, f64) -> bool,
) -> Vec<u8> {
    let mut d = vec![0.0; pts.len()];
    for i in 1..pts.len() {
        d[i] = d[i - 1] + (pts[i].x - pts[i - 1].x).hypot(pts[i].y - pts[i - 1].y);
    }
    let half = r.window / 2000.0;
    let (mut lo, mut hi) = (0, 0);
    (0..pts.len())
        .map(|i| {
            while d[i] - d[lo] > half {
                lo += 1;
            }
            while hi + 1 < pts.len() && d[hi + 1] - d[i] <= half {
                hi += 1;
            }
            let p = &pts[i];
            if p.w < r.min_width
                || p.intermittent()
                || p.f < r.min_flow
                || hi == lo
                || in_fall(p.x, p.y)
            {
                return 0;
            }
            let s = ((pts[lo].z - pts[hi].z) / (d[hi] - d[lo])).max(0.0);
            if s > r.torrent_slope {
                return 0;
            }
            let power = s * (p.w / 10.0).sqrt();
            r.grades.iter().filter(|&&t| power >= t).count() as u8
        })
        .collect()
}

pub fn rapids(
    l: &Land,
    r: &super::rules::Rapid,
    under_ice: &(dyn Fn(f64, f64) -> bool + Sync),
) -> Vec<Rapid> {
    // falls are falls, not rapids: a point within 40 m of a fall's lip-to-foot line
    let near_fall = |x: f64, y: f64| {
        l.falls.iter().any(|f| {
            let (ax, ay, bx, by) = (f.lip.0, f.lip.1, f.foot.0, f.foot.1);
            let (vx, vy) = (bx - ax, by - ay);
            let t =
                (((x - ax) * vx + (y - ay) * vy) / (vx * vx + vy * vy).max(1e-12)).clamp(0.0, 1.0);
            (x - ax - t * vx).hypot(y - ay - t * vy) < 0.04
        })
    };
    let lines: Vec<usize> = (0..l.lines.len()).collect();
    let per = super::par::par_map(&lines, |&li| {
        let pts = &l.lines[li];
        if pts.len() < 2 || pts.iter().all(|p| p.w < r.min_width) {
            return Vec::new();
        }
        let mut g = grades(pts, r, near_fall);
        // (water under a glacier is no river to boat: a stretch ends where the ice begins)
        for (g, p) in g.iter_mut().zip(pts) {
            if under_ice(p.x, p.y) {
                *g = UNDER_ICE;
            }
        }
        let mut d = vec![0.0; pts.len()];
        for i in 1..pts.len() {
            d[i] = d[i - 1] + (pts[i].x - pts[i - 1].x).hypot(pts[i].y - pts[i - 1].y);
        }
        // runs of one class, joined over short gaps: rapids (II and III, from min_length) and
        // portages (IV+, one per stretch a boat cannot run, of any length, KC2)
        let runs = |keep: &dyn Fn(u8) -> bool| {
            let mut v: Vec<(usize, usize)> = Vec::new();
            for i in 0..pts.len() {
                if !keep(g[i]) {
                    continue;
                }
                match v.last_mut() {
                    Some(last)
                        if (d[i] - d[last.1]) * 1000.0 <= r.join
                            && g[last.1..=i].iter().all(|&x| x < 4 || keep(x)) =>
                    {
                        last.1 = i
                    }
                    _ => v.push((i, i)),
                }
            }
            v
        };
        let mut cut: Vec<(usize, usize)> = runs(&|x| (2..=3).contains(&x))
            .into_iter()
            .filter(|&(a, b)| (d[b] - d[a]) * 1000.0 >= r.min_length)
            .collect();
        cut.extend(runs(&|x| x == 4));
        cut.into_iter()
            .map(|(a, b)| {
                // (a steep pitch met at a single point of the line runs from the point before it
                // to the point after: a place always has a length and a drop)
                let (h, f) = if a == b {
                    (a.saturating_sub(1), (b + 1).min(pts.len() - 1))
                } else {
                    (a, b)
                };
                Rapid {
                    head: (pts[h].x, pts[h].y),
                    pts: pts[h..=f].iter().map(|q| (q.x, q.y)).collect(),
                    foot: (pts[f].x, pts[f].y),
                    length_m: (d[f] - d[h]) * 1000.0,
                    drop_m: (pts[h].z - pts[f].z) * 1000.0,
                    grade: *g[a..=b].iter().filter(|&&x| x >= 2).max().unwrap_or(&2),
                    width: pts[a].w,
                    flow: pts[a..=b].iter().map(|p| p.f).fold(f64::MAX, f64::min),
                    line: li,
                    span: (h, f),
                }
            })
            .collect::<Vec<Rapid>>()
    });
    per.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(slope: f64, w: f64) -> Vec<RPoint> {
        (0..30)
            .map(|i| RPoint {
                x: i as f64 * 0.02,
                y: 0.0,
                z: 1.0 - slope * i as f64 * 0.02,
                w,
                f: 2.0,
            })
            .collect()
    }

    #[test]
    fn grades_follow_slope_and_width() {
        let r = crate::sites::rules::load().unwrap().rapid;
        let g = |s: f64, w: f64| grades(&line(s, w), &r, |_, _| false)[15];
        assert_eq!(g(0.0005, 20.0), 0);
        assert!(g(0.01, 20.0) >= 2);
        // the same slope makes a bigger rapid on a bigger river
        assert!(g(0.012, 40.0) > g(0.012, 5.0));
        // too narrow for a boat
        assert_eq!(g(0.05, 2.0), 0);
        // a torrent, not a rapid
        assert_eq!(g(0.3, 8.0), 0);
    }

    /// A steep pitch met at one point of the river still has a length and a drop.
    #[test]
    fn a_short_portage_has_a_length() {
        let r = crate::sites::rules::load().unwrap().rapid;
        // points 60 m apart, more than half the window: a step of 5 m at one of them
        let mut l = Land::test(100, |_, _| 0.5);
        let z = |i: usize| if i < 5 { 1.0 } else { 0.996 };
        l.lines = vec![
            (0..10)
                .map(|i| RPoint {
                    x: 0.1 + i as f64 * 0.04,
                    y: 0.5,
                    z: z(i),
                    w: 12.0,
                    f: 2.0,
                })
                .collect(),
        ];
        let v = rapids(&l, &r, &|_, _| false);
        assert!(v.iter().any(|q| q.grade == 4), "no portage");
        for q in &v {
            assert!(q.length_m > 0.0 && q.drop_m > 0.0 && q.pts.len() > 1);
        }
    }

    /// A rapid ends where its river goes under a glacier, and is not joined across the ice.
    #[test]
    fn no_rapid_under_ice() {
        let r = crate::sites::rules::load().unwrap().rapid;
        let mut l = Land::test(200, |_, _| 0.5);
        l.lines = vec![
            (0..100)
                .map(|i| RPoint {
                    x: 0.1 + i as f64 * 0.02,
                    y: 0.5,
                    z: 1.0 - i as f64 * 0.02 * 0.02,
                    w: 20.0,
                    f: 2.0,
                })
                .collect(),
        ];
        assert_eq!(rapids(&l, &r, &|_, _| false).len(), 1);
        // 60 m of ice across the middle: shorter than the gap two runs are joined over
        let ice = |x: f64, _: f64| (1.0..1.06).contains(&x);
        let v = rapids(&l, &r, &ice);
        assert_eq!(v.len(), 2);
        assert!(v.iter().flat_map(|q| &q.pts).all(|&(x, y)| !ice(x, y)));
        assert!(rapids(&l, &r, &|_, _| true).is_empty());
    }
}

#[cfg(test)]
mod lake_tests {
    use super::*;

    #[test]
    fn an_island_in_a_lake() {
        let mut l = Land::test(100, |_, _| 0.5);
        for y in 20..80 {
            for x in 20..80 {
                let k = y * 100 + x;
                let inner = (45..55).contains(&x) && (45..55).contains(&y);
                if !inner {
                    l.water[k] = LAKE;
                } else {
                    l.e[k] = 0.52;
                }
            }
        }
        let r = crate::sites::rules::load().unwrap().lake;
        let lk = lakes(&l, &r);
        assert_eq!(lk.len(), 1);
        assert_eq!(lk[0].islands.len(), 1);
        assert_eq!(lk[0].islands[0].cells, 100);
        assert!((lk[0].islands[0].rise - 20.0).abs() < 0.5);
    }
}
