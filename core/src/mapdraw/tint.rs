//! The plants' colours of every day of the year, as a table: how the ground of each kind of cell
//! differs from the undated map on a day. The client recolours a map drawn on another day with
//! it at once (test map, live panel), while the exact picture of the day is drawn.
//! The same rules as `Drawer::seasonal`, cell by cell instead of pixel by pixel.

use super::draw::{V_FOREST, V_GRASS, V_KRUMM, V_RAIN, V_SCRUB, V_SWAMP};
use super::input::Cover;
use super::js::{fbm, round};
use super::season::Season;

/// Delays the table holds, days: from `-LATE_FROM` on.
pub const LATES: usize = 112;
const LATE_FROM: f64 = 52.0;
/// The table's units: the colour added is in 1/32, the share of the undated colour in 1/8192.
const ADD: f64 = 32.0;
const SHARE: f64 = 8192.0;
/// How much of a cell's own colour the finished map keeps: under trees; in the open, where the
/// drawing blends the ground around in (measured between pictures of day 196 and day 264).
const KEPT: [f64; 2] = [0.8, 0.42];

pub struct Tints {
    /// each cell's kind of ground (0: its colour never changes) and its delay's place in the table
    pub kind: Vec<u8>,
    pub late: Vec<u8>,
    /// how many kinds there are, 0 included
    pub kinds: usize,
    /// days x kinds x `LATES` x (red, green, blue added; share kept)
    pub table: Vec<i16>,
}

pub fn tints(cv: &Cover, ssn: &mut Season, days: usize) -> Option<Tints> {
    let (stand, temp) = (cv.stand.as_ref()?, cv.temp.as_ref()?);
    let n = cv.n;
    let warm = |k: usize| f64::from(temp[k]) / 4.0 - 30.0;
    let meadow = |k: usize| warm(k) < ssn.rule.grass_warmth_max;
    // (what it is: 1 forest, 2 grass, 3 shrubs, 4 shrubs in grass; its stand)
    let mut kinds: Vec<(u8, u8)> = vec![(0, 0)];
    let mut kind = vec![0u8; n * n];
    let mut late = vec![0u8; n * n];
    for k in 0..n * n {
        let open_marsh = cv.wet.as_ref().is_some_and(|w| w[k] & 3 == 3);
        let shrub = cv.shrub.as_ref().map_or(0, |s| s[k]);
        let what = if [V_FOREST, V_RAIN, V_KRUMM, V_SWAMP].contains(&cv.v[k]) && !open_marsh {
            if stand[k] == 0 {
                continue;
            }
            (1, stand[k])
        } else if cv.v[k] == V_GRASS && meadow(k) {
            (2, 0)
        } else if shrub != 0 {
            (
                if cv.v[k] != V_SCRUB && meadow(k) {
                    4
                } else {
                    3
                },
                shrub,
            )
        } else {
            continue;
        };
        let at = kinds.iter().position(|w| *w == what).unwrap_or_else(|| {
            kinds.push(what);
            kinds.len() - 1
        });
        kind[k] = at as u8;
        let (i, j) = (k % n, k / n);
        let place = |c: usize| (c as f64 + 0.5) * 0.02 / 0.25;
        let d = cv.delay_of(ssn, temp, k)
            + ssn.rule.days_place * (fbm(place(i), place(j), 171.0, 3) - 0.5);
        late[k] = (round(d) + LATE_FROM).clamp(0.0, LATES as f64 - 1.0) as u8;
    }
    let mut table = Vec::with_capacity(days * kinds.len() * LATES * 4);
    for day in 1..=days {
        ssn.set_day(day as f64);
        for &(what, st) in &kinds {
            for l in 0..LATES {
                let d = l as f64 - LATE_FROM;
                let (add, share) = match what {
                    1 => (ssn.under(st, d), 1.0),
                    2 => (ssn.grass(d).map(|v| v * ssn.rule.share_grass), 1.0),
                    3 | 4 => {
                        let (c, u) = ssn.scrub(st, d);
                        let g = if what == 4 { ssn.grass(d) } else { [0.0; 3] };
                        let t = ssn.rule.share_tussock;
                        let add = |q: usize| g[q] * t * (1.0 - u) + c[q] * u;
                        ([add(0), add(1), add(2)], 1.0 - u)
                    }
                    _ => ([0.0; 3], 1.0),
                };
                let kept = KEPT[usize::from(what != 1)];
                let (add, share) = (add.map(|v| v * kept), 1.0 - (1.0 - share) * kept);
                table.extend(add.map(|v| (v * ADD).round() as i16));
                table.push((share * SHARE).round() as i16);
            }
        }
    }
    Some(Tints {
        kind,
        late,
        kinds: kinds.len(),
        table,
    })
}
