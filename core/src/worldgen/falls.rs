//! Waterfalls (M1 2c, after the coasts; design reference "Waterfall type", Atlas ~642 to ~672).
//!
//! A fall is a run of near-vertical steps along a stream: the water level drops more than
//! `FALL_SLOPE` (1.6, about 58 degrees) over a step, and the run carries on over steps steeper
//! than 0.75 of that, a gentler step between two such steps starting a new tier (two gentle
//! steps end the run). A run dropping at least `FALL_MIN` m is a fall, typed as the Atlas does:
//! a dry fall on a seasonal stream; tiered with more than one tier or over 250 m; a free fall
//! (plunge) where its steepest step passes 2.6; a cascade otherwise. A tall run that is not
//! near-vertical overall is a stretch of cascades down a torrent: drawn, not labelled.

use super::rivers::RPoint;

/// Steeper than this (drop over run) a step is a fall, about 58 degrees.
pub const FALL_SLOPE: f64 = 1.6;
/// The least drop of a fall, m.
pub const FALL_MIN: f64 = 12.0;
/// Two falls closer than this (km, lip to lip) keep only the taller.
pub const FALL_GAP: f64 = 0.15;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plunge,
    Tiered,
    Cascade,
    Dry,
}

#[derive(Clone, Copy, Debug)]
pub struct Fall {
    /// Lip and foot, km.
    pub lip: (f64, f64),
    pub foot: (f64, f64),
    /// Height, m.
    pub h: f64,
    pub tiers: u32,
    pub kind: Kind,
    /// Channel width at the lip, m.
    pub w: f64,
    /// Labelled with its height (not a long cascading torrent).
    pub label: bool,
}

impl Kind {
    pub fn code(self) -> u8 {
        match self {
            Kind::Plunge => 0,
            Kind::Tiered => 1,
            Kind::Cascade => 2,
            Kind::Dry => 3,
        }
    }
    pub fn from_code(c: u8) -> Kind {
        match c {
            0 => Kind::Plunge,
            1 => Kind::Tiered,
            2 => Kind::Cascade,
            _ => Kind::Dry,
        }
    }
}

impl Fall {
    /// lip x, lip y, foot x, foot y, height, tiers, kind code, width, labelled.
    pub fn row(&self) -> [f64; 9] {
        [
            self.lip.0,
            self.lip.1,
            self.foot.0,
            self.foot.1,
            self.h,
            f64::from(self.tiers),
            f64::from(self.kind.code()),
            self.w,
            f64::from(u8::from(self.label)),
        ]
    }
    pub fn from_row(r: &[f64]) -> Fall {
        Fall {
            lip: (r[0], r[1]),
            foot: (r[2], r[3]),
            h: r[4],
            tiers: r[5] as u32,
            kind: Kind::from_code(r[6] as u8),
            w: r[7],
            label: r[8] > 0.5,
        }
    }
}

/// Falls from two sources, at least `FALL_GAP` apart, tallest first within each: the first
/// source wins over the second.
/// Checks every fall against the stream it sits on (review, user, 15 Dec: a fall on a stream
/// that only runs part of the year looked like water coming from nowhere). A fall is a water
/// fall only where the stream runs all year over the last 300 m above its lip; otherwise it is
/// a dry fall. A fall less than 120 m below its stream's source has no water to fall and is
/// left out, and so is a fall with no stream line within 30 m of its lip (its stream was turned
/// into a dry valley above a resurgence).
pub fn settle<'a>(falls: Vec<Fall>, lines: impl IntoIterator<Item = &'a [RPoint]>) -> Vec<Fall> {
    let lines: Vec<&[RPoint]> = lines.into_iter().collect();
    falls
        .into_iter()
        .filter_map(|mut f| {
            // the nearest point of any line, km
            let mut best: Option<(f64, usize, usize)> = None;
            for (li, l) in lines.iter().enumerate() {
                for (pi, p) in l.iter().enumerate() {
                    let d = (p.x - f.lip.0).hypot(p.y - f.lip.1);
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, li, pi));
                    }
                }
            }
            let (d, li, pi) = best?;
            if d > 0.03 {
                return None;
            }
            let l = lines[li];
            let (mut up, mut seasonal) = (0.0, l[pi].intermittent());
            for k in (0..pi).rev() {
                up += (l[k + 1].x - l[k].x).hypot(l[k + 1].y - l[k].y);
                if up <= 0.3 && l[k].intermittent() {
                    seasonal = true;
                }
            }
            if up < 0.12 {
                return None;
            }
            if seasonal {
                f.kind = Kind::Dry;
            }
            Some(f)
        })
        .collect()
}

pub fn merge(mut first: Vec<Fall>, mut second: Vec<Fall>) -> Vec<Fall> {
    first.sort_by(|a, b| b.h.total_cmp(&a.h));
    second.sort_by(|a, b| b.h.total_cmp(&a.h));
    let mut out: Vec<Fall> = Vec::new();
    for f in first.into_iter().chain(second) {
        if out
            .iter()
            .all(|g| (g.lip.0 - f.lip.0).hypot(g.lip.1 - f.lip.1) >= FALL_GAP)
        {
            out.push(f);
        }
    }
    out
}

/// The falls along the given lines (points ordered downstream, water level in km), tallest
/// first, at least `FALL_GAP` apart.
pub fn find<'a>(lines: impl IntoIterator<Item = &'a [RPoint]>) -> Vec<Fall> {
    let mut cand = Vec::new();
    for line in lines {
        // points closer than 5 m (a line's joins) count as one
        let mut pts: Vec<RPoint> = Vec::with_capacity(line.len());
        for &p in line {
            match pts.last_mut() {
                Some(q) if (p.x - q.x).hypot(p.y - q.y) < 0.005 => q.z = q.z.min(p.z),
                _ => pts.push(p),
            }
        }
        let step = |a: usize| {
            let (p, q) = (pts[a], pts[a + 1]);
            let run = (q.x - p.x).hypot(q.y - p.y) * 1000.0;
            ((p.z - q.z) * 1000.0, run.max(1.0))
        };
        let mut i = 0;
        while i + 1 < pts.len() {
            let (d, r) = step(i);
            if d / r <= FALL_SLOPE {
                i += 1;
                continue;
            }
            let (mut j, mut tiers, mut gap, mut last) = (i, 1u32, 0, i);
            let (mut maxs, mut drop) = (0.0f64, 0.0);
            while j + 1 < pts.len() {
                let (d, r) = step(j);
                if d / r > FALL_SLOPE * 0.75 {
                    if gap > 0 {
                        tiers += 1;
                    }
                    gap = 0;
                    last = j + 1;
                    maxs = maxs.max(d / r);
                    drop += d;
                } else {
                    gap += 1;
                    if gap > 1 {
                        break;
                    }
                }
                j += 1;
            }
            let hz: f64 = (i..last).map(|a| step(a).1).sum();
            if drop >= FALL_MIN {
                let seasonal = pts[i].intermittent();
                let kind = if seasonal {
                    Kind::Dry
                } else if tiers > 1 || drop > 250.0 {
                    Kind::Tiered
                } else if maxs > 2.6 {
                    Kind::Plunge
                } else {
                    Kind::Cascade
                };
                if kind == Kind::Tiered && tiers < 2 {
                    tiers = (drop / 120.0).ceil().min(4.0) as u32;
                }
                cand.push(Fall {
                    lip: (pts[i].x, pts[i].y),
                    foot: (pts[last].x, pts[last].y),
                    h: drop,
                    tiers,
                    kind,
                    w: pts[i].w,
                    label: !(drop > 150.0 && drop / hz.max(1.0) < 2.5),
                });
            }
            i = last + 1;
        }
    }
    merge(Vec::new(), cand)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(zs: &[f64]) -> Vec<RPoint> {
        zs.iter()
            .enumerate()
            .map(|(i, &z)| RPoint {
                x: i as f64 * 0.02,
                y: 0.0,
                z: z / 1000.0,
                w: 3.0,
                f: 1.0,
            })
            .collect()
    }

    #[test]
    fn a_ledge_is_a_fall_and_a_steep_slope_is_not() {
        // 40 m over one 20 m step (slope 2): a fall; 25 m per step (1.25): a torrent
        let ledge = line(&[100.0, 99.0, 59.0, 58.0]);
        let f = find([ledge.as_slice()]);
        assert_eq!(f.len(), 1);
        assert!((f[0].h - 40.0).abs() < 1e-9);
        assert_eq!(f[0].kind, Kind::Cascade);
        let steep = line(&[200.0, 175.0, 150.0, 125.0, 100.0]);
        assert!(find([steep.as_slice()]).is_empty());
    }

    #[test]
    fn two_ledges_make_a_tiered_fall() {
        let l = line(&[300.0, 240.0, 238.0, 180.0, 179.0]);
        let f = find([l.as_slice()]);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].kind, Kind::Tiered);
        assert_eq!(f[0].tiers, 2);
        assert!((f[0].h - 118.0).abs() < 1e-9);
    }
}
