//! Rivers on foot (design, River crossing, 14 and 21 Nov): how deep and how fast each stream runs
//! on a day, whether it can be waded, how hard that is and how long it takes.
//!
//! The mean flow comes back from the width the generator gave the channel; the season, the
//! weather and, below a glacier, the hour change it. Depth and current follow from the flow, the
//! width and the slope (Jarrett's formula for steep mountain streams, rougher as they steepen:
//! current = 3.17 × depth^0.83 × slope^0.12). The numbers are in `data/source/move/walk_rules.csv`
//! and `river_beds.csv`.

use crate::mapdraw::Cover;
use crate::walk::{CELL, Rules};
use crate::worldgen::cover::{G_ICE, G_ICEFALL};
use serde::Serialize;

/// Water that can be waded: stream, river, seasonal stream (`worldgen::tile`).
pub fn is_stream(w: u8) -> bool {
    matches!(w, 1 | 2 | 5)
}

/// A place on a stream, whatever the day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    /// Width at the mean flow, m, and slope of the bed (fall over run).
    pub width: f64,
    pub slope: f64,
    /// It runs dry in dry weeks; it comes from a glacier.
    pub seasonal: bool,
    pub glacier: bool,
    /// How much harder its bed makes a crossing.
    pub bed: f64,
}

/// The stream there at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Ford {
    /// All in metres and metres a second; the depth is that of the deep part.
    pub width: f64,
    pub depth: f64,
    pub current: f64,
    /// 0 easy, 1 at the limit of what can be waded.
    pub difficulty: f64,
    pub minutes: f64,
    #[serde(skip)]
    pub state: State,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Nothing to wade: a dry bed, or a brook one steps over.
    Over,
    Wade,
    /// Too deep, too strong or a torrent.
    Blocked,
}

/// What changes the flow: the season with its weather, and the glacier streams' own share.
#[derive(Clone, Copy, Debug)]
pub struct Flow {
    pub season: f64,
    pub glacier: f64,
}

/// The glacier streams at an hour of a day with this mean air, against their mean of the day.
pub fn glacier_flow(r: &Rules, hour: f64, air: f64) -> f64 {
    let warm = (air / r.get("glacier_warm")).clamp(0.0, 1.0);
    let turn = (hour - r.get("glacier_peak")) / 24.0 * 2.0 * std::f64::consts::PI;
    1.0 + r.get("glacier_swing") * warm * turn.cos()
}

pub fn ford(r: &Rules, reach: &Reach, flow: Flow) -> Ford {
    let f = flow.season * if reach.glacier { flow.glacier } else { 1.0 };
    // the generator: width = 1.6 √q, q in km² × m of runoff a year; 1 of it is 0.0317 m³/s
    let q = (reach.width / 1.6).powi(2) * 1e6 / 31_557_600.0 * f;
    let width = reach.width * f.powf(r.get("river_widens"));
    let slope = reach.slope.max(0.001);
    let mean = (q / (width * 3.17 * slope.powf(0.12))).powf(1.0 / 1.83);
    let current = q / (width * mean).max(1e-9);
    let depth = mean * r.get("river_deepest");
    let push = depth * current;
    let own = r.get("wade_push_share");
    let difficulty = ((own * push / r.get("wade_push")
        + (1.0 - own) * (width / r.get("wade_wide")).min(1.0))
        * reach.bed)
        .min(1.0);
    let dry = reach.seasonal && f <= r.get("seasonal_dry");
    let state = if dry || width <= r.get("step_over") && depth <= r.get("step_deep") {
        State::Over
    } else if depth >= r.get("wade_deep")
        || push >= r.get("wade_push")
        || slope >= r.get("torrent_slope") && depth > r.get("torrent_deep")
    {
        State::Blocked
    } else {
        State::Wade
    };
    let (fast, slow) = (r.get("wade_fast"), r.get("wade_slow"));
    let kmh = fast + (slow - fast) * difficulty;
    Ford {
        width,
        depth,
        current,
        difficulty,
        minutes: match state {
            State::Over => 0.0,
            _ => r.action(r.get("ford_minutes")) + width / 1000.0 / kmh * 60.0,
        },
        state,
    }
}

/// The stream at each cell of the map that holds one.
pub fn reaches(cv: &Cover, r: &Rules) -> Vec<Option<Reach>> {
    let n = cv.n;
    let cells = |p: &[f64; 4]| [p[0] * 1000.0 / CELL, p[1] * 1000.0 / CELL];
    let cell = |p: &[f64; 4]| {
        let [x, y] = cells(p);
        (x >= 0.0 && y >= 0.0 && x < n as f64 && y < n as f64).then(|| y as usize * n + x as usize)
    };
    // from which point on each line carries water of a glacier: from the ice down, and from
    // where such a line runs into it
    let ice = |k: usize| matches!(cv.g[k], G_ICE | G_ICEFALL);
    let mut fed: Vec<usize> = cv
        .rivers
        .iter()
        .map(|l| {
            l.iter()
                .position(|p| cell(p).is_some_and(ice))
                .unwrap_or(l.len())
        })
        .collect();
    let mut open: Vec<usize> = (0..fed.len())
        .filter(|&i| fed[i] < cv.rivers[i].len())
        .collect();
    while let Some(i) = open.pop() {
        let Some(end) = cv.rivers[i].last() else {
            continue;
        };
        for (j, l) in cv.rivers.iter().enumerate() {
            let meets = |p: &[f64; 4]| (p[0] - end[0]).hypot(p[1] - end[1]) < 0.04;
            if let Some(at) = l.iter().position(meets).filter(|&at| j != i && at < fed[j]) {
                fed[j] = at;
                open.push(j);
            }
        }
    }
    let mut out: Vec<Option<(f64, Reach)>> = vec![None; n * n];
    for (l, &fed) in cv.rivers.iter().zip(&fed) {
        for (i, p) in l.iter().enumerate() {
            let Some(k0) = cell(p) else { continue };
            // the fall over some 120 m along the stream
            let (a, b) = (i.saturating_sub(3), (i + 3).min(l.len() - 1));
            let ends = [a, b].map(|q| cell(&l[q]).unwrap_or(k0));
            let run: f64 = l[a..=b]
                .windows(2)
                .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) * 1000.0)
                .sum();
            let fall = f64::from(cv.e[ends[0]] - cv.e[ends[1]]) * 1000.0;
            let slope = (fall / run.max(CELL)).max(0.0);
            let [x, y] = cells(p);
            for dj in -2..=2i64 {
                for di in -2..=2i64 {
                    let (ci, cj) = ((k0 % n) as i64 + di, (k0 / n) as i64 + dj);
                    if ci < 0 || cj < 0 || ci >= n as i64 || cj >= n as i64 {
                        continue;
                    }
                    let k = cj as usize * n + ci as usize;
                    let far = (ci as f64 + 0.5 - x).hypot(cj as f64 + 0.5 - y);
                    if is_stream(cv.w[k]) && out[k].is_none_or(|(d, _)| far < d) {
                        let reach = Reach {
                            width: p[2],
                            slope,
                            seasonal: p[3] > 0.0,
                            glacier: i >= fed,
                            bed: 1.0,
                        };
                        out[k] = Some((far, reach));
                    }
                }
            }
        }
    }
    (0..n * n)
        .map(|k| {
            if !is_stream(cv.w[k]) {
                return None;
            }
            let mut reach = out[k].map_or(
                Reach {
                    width: r.get("brook_width"),
                    slope: 0.02,
                    seasonal: cv.w[k] == 5,
                    glacier: false,
                    bed: 1.0,
                },
                |v| v.1,
            );
            reach.bed = r.bed(bank(cv, k), reach.slope);
            Some(reach)
        })
        .collect()
}

/// The ground of the nearest dry cell.
fn bank(cv: &Cover, k: usize) -> u8 {
    let n = cv.n as i64;
    let (i, j) = (k as i64 % n, k as i64 / n);
    for d in 1..=4i64 {
        for dj in -d..=d {
            for di in -d..=d {
                let (a, b) = (i + di, j + dj);
                if a >= 0 && b >= 0 && a < n && b < n && cv.w[(b * n + a) as usize] == 0 {
                    return cv.g[(b * n + a) as usize];
                }
            }
        }
    }
    cv.g[k]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn rules() -> Rules {
        Rules::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).unwrap()
    }
    fn reach(width: f64, slope: f64) -> Reach {
        Reach {
            width,
            slope,
            seasonal: false,
            glacier: false,
            bed: 1.0,
        }
    }
    fn at(season: f64) -> Flow {
        Flow {
            season,
            glacier: 1.0,
        }
    }

    #[test]
    fn a_river_grows_harder_with_its_flow_until_it_cannot_be_waded() {
        let r = rules();
        let c = reach(11.0, 0.02);
        let all: Vec<Ford> = [0.2, 1.0, 3.0, 10.0]
            .iter()
            .map(|&f| ford(&r, &c, at(f)))
            .collect();
        for w in all.windows(2) {
            assert!(w[1].depth > w[0].depth && w[1].current > w[0].current);
            assert!(w[1].width > w[0].width && w[1].difficulty >= w[0].difficulty);
            assert!(w[1].minutes > w[0].minutes);
        }
        assert_eq!(all[1].state, State::Wade);
        assert!(all[1].depth > 0.15 && all[1].depth < 0.6, "{:?}", all[1]);
        assert_eq!(all[3].state, State::Blocked);
        // the flow is what the depth, the width and the current carry
        let q = all[1].width * all[1].depth / r.get("river_deepest") * all[1].current;
        assert!((q - 1.5).abs() < 0.1, "{q}");
        // a great river never
        assert_eq!(ford(&r, &reach(60.0, 0.002), at(1.0)).state, State::Blocked);
    }

    #[test]
    fn brooks_are_stepped_over_and_seasonal_streams_run_dry() {
        let r = rules();
        let brook = ford(&r, &reach(0.8, 0.05), at(1.0));
        assert!(brook.state == State::Over && brook.minutes == 0.0);
        let wadi = Reach {
            seasonal: true,
            ..reach(6.0, 0.02)
        };
        assert_eq!(ford(&r, &wadi, at(0.3)).state, State::Over);
        assert_eq!(ford(&r, &wadi, at(1.0)).state, State::Wade);
    }

    #[test]
    fn torrents_stop_and_a_slippery_bed_is_harder() {
        let r = rules();
        let deep = |slope: f64| ford(&r, &reach(8.0, slope), at(6.0));
        assert!(deep(0.08).depth > 0.4 && deep(0.08).state == State::Blocked);
        let slabs = Reach {
            bed: 1.6,
            ..reach(8.0, 0.02)
        };
        let (a, b) = (
            ford(&r, &reach(8.0, 0.02), at(1.0)),
            ford(&r, &slabs, at(1.0)),
        );
        assert!((b.difficulty / a.difficulty - 1.6).abs() < 1e-9 && b.minutes > a.minutes);
    }

    #[test]
    fn glacier_streams_are_low_in_the_morning_and_high_in_the_afternoon() {
        let r = rules();
        let f = |h: f64, air: f64| glacier_flow(&r, h, air);
        assert!(f(17.0, 12.0) > 1.3 && f(5.0, 12.0) < 0.7);
        assert_eq!(f(17.0, -5.0), 1.0);
        // on the test map: some streams come from its glaciers, others do not
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sandbox/testmap");
        let cv = Cover::read(&dir, None).unwrap();
        let all = reaches(&cv, &r);
        let count = |g: bool| all.iter().flatten().filter(|v| v.glacier == g).count();
        assert!(count(true) > 100 && count(false) > 300, "{}", count(true));
        assert_eq!(
            all.iter().flatten().count(),
            cv.w.iter().filter(|&&w| is_stream(w)).count()
        );
    }
}
