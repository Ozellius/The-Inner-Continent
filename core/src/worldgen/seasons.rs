//! The seasons of the rain (generator v8, user 22 Dec; design SE3; values Proposed). One number
//! says it all: the share of the year's rain that falls in the warm half of the year, 0.5 where
//! it falls evenly. It comes from the warmth of the land at sea level, the sea (how near, and
//! whether the wind blows from it) and the mountains facing the wind; where the player's own
//! winds carry seasons, these decide. The terrain, the sandbox layer and its reasons all read
//! the same number, so they cannot disagree.

use super::js::{exp, smoothc};
use super::noise::fbm;
use super::world::{Front, Season};

/// How the rain of a year falls at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regime {
    Even,
    DrySummer,
    DryWinter,
    SnowyWinter,
}

impl Regime {
    pub const ALL: [Regime; 4] = [
        Regime::Even,
        Regime::DrySummer,
        Regime::DryWinter,
        Regime::SnowyWinter,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Regime::Even => "Even rain",
            Regime::DrySummer => "Dry summer",
            Regime::DryWinter => "Dry winter",
            Regime::SnowyWinter => "Snowy winter",
        }
    }
}

/// The seasons of a world sheet, one value a cell.
#[derive(Clone, Debug, Default)]
pub struct Seasons {
    /// Share of the year's rain in the warm half of the year, 0 to 1.
    pub warm: Vec<f32>,
    /// What the rain counts for as snow: over 1 with snowy winters, under 1 with dry ones.
    pub snow: Vec<f32>,
    /// Distance to the sea, km (over 1000: none).
    pub sea_km: Vec<f32>,
    /// How far the wind blows from the sea here, 0 to 1.
    pub facing: Vec<f32>,
    /// How far the place is a mountainside the wind climbs, 0 to 1.
    pub windward: Vec<f32>,
    /// How much warmer the land would be at sea level, °C.
    pub lapse: Vec<f32>,
    /// The seasons set on the world's winds decide.
    pub set: bool,
}

/// What the seasons are read from, one value a cell of the sheet.
pub struct Sheet<'a> {
    pub n: usize,
    pub kmpp: f64,
    pub e: &'a [f32],
    pub sea: &'a [u8],
    pub t: &'a [f32],
    pub p: &'a [f32],
    pub dsea: &'a [f32],
    /// The rain the wind brings (1 the world's own).
    pub lift: &'a [f64],
    pub sd: f64,
}

/// How far the wind reaches in from the sea, km.
const REACH: f64 = 70.0;

/// The share of a front's rain in the warm half-year: 80 % of it in the seasons it is set to.
fn front_warm(f: &Front) -> Option<f64> {
    if f.seasons.is_empty() {
        return None;
    }
    let v = |s: &Season| match s {
        Season::Winter => 0.0,
        Season::Spring | Season::Autumn => 0.5,
        Season::Summer => 1.0,
    };
    let mean = f.seasons.iter().map(v).sum::<f64>() / f.seasons.len() as f64;
    Some(0.8 * mean + 0.1)
}

/// The share of the rain in the warm half-year a land has by itself: `ts` its temperature at
/// sea level, `p` its rain, `mar` how far the sea rules it (0 to 1), `up` how far it is a
/// mountainside facing the wind.
pub fn natural_warm(ts: f64, p: f64, mar: f64, up: f64) -> f64 {
    let hot = smoothc(17.0, 21.0, ts);
    let mild = smoothc(10.0, 13.5, ts) * (1.0 - hot);
    let cold = smoothc(6.0, 1.0, ts);
    let temperate = (1.0 - hot - mild - cold).max(0.0);
    // hot lands: a wet and a dry season, but for the wettest, where it rains all year
    0.5 + hot * (0.34 - 0.08 * mar) * (1.0 - 0.75 * smoothc(1500.0, 2300.0, p))
        // warm coasts under the sea wind: dry summers
        + mild * (0.06 * (1.0 - mar) - 0.36 * mar)
        + temperate * (0.08 * (1.0 - mar) - 0.07 * mar)
        // cold lands: dry, still winters inland, snow from the sea near the coast
        + cold * (0.24 * (1.0 - mar) - 0.26 * mar)
        - 0.18 * up * (1.0 - hot)
}

pub fn build(s: &Sheet, fronts: &[Front], front_rain: impl Fn(&Front) -> Vec<f64>) -> Seasons {
    let (n, nn) = (s.n, s.n * s.n);
    let west = [Front {
        from_deg: 270.0,
        share: 1.0,
        seasons: Vec::new(),
    }];
    let winds = if fronts.is_empty() { &west[..] } else { fronts };
    // how far upwind the sea lies
    let mut facing = vec![0f32; nn];
    for f in winds {
        let b = f.from_deg.to_radians();
        let (ux, uy) = (b.sin(), -b.cos());
        let steps = (1.6 * REACH / s.kmpp).ceil() as usize;
        for (k, fk) in facing.iter_mut().enumerate() {
            let (x, y) = ((k % n) as f64, (k / n) as f64);
            let hit = (0..=steps).find(|&q| {
                let (i, j) = (x + ux * q as f64, y + uy * q as f64);
                let inside = i > -0.5 && j > -0.5 && i < n as f64 - 0.5 && j < n as f64 - 0.5;
                inside && s.sea[j.round() as usize * n + i.round() as usize] != 0
            });
            if let Some(q) = hit {
                *fk += (f.share * smoothc(1.6 * REACH, 0.2 * REACH, q as f64 * s.kmpp)) as f32;
            }
        }
    }
    let windward: Vec<f32> = (0..nn)
        .map(|k| (smoothc(1.15, 1.6, s.lift[k]) * smoothc(0.5, 1.1, f64::from(s.e[k]))) as f32)
        .collect();
    let mut warm: Vec<f32> = (0..nn)
        .map(|k| {
            let ts = f64::from(s.t[k]) + 6.5 * f64::from(s.e[k]).max(0.0);
            let near = exp(-f64::from(s.dsea[k]).max(0.0) / REACH);
            let mar = near * (0.4 + 0.6 * f64::from(facing[k]));
            let (x, y) = ((k % n) as f64 * s.kmpp, (k / n) as f64 * s.kmpp);
            let sway = 0.12 * (fbm(x / 40.0, y / 40.0, s.sd + 3800.0, 3) - 0.5);
            let w = natural_warm(ts, f64::from(s.p[k]), mar, f64::from(windward[k]));
            (w + sway).clamp(0.08, 0.92) as f32
        })
        .collect();
    // the seasons set on the winds: each front brings its rain in its own seasons, a front
    // without any in the land's own
    let set = fronts.iter().any(|f| !f.seasons.is_empty());
    if set {
        let (mut a, mut b) = (vec![0f64; nn], vec![0f64; nn]);
        for f in fronts {
            let rain = front_rain(f);
            for k in 0..nn {
                let r = f.share * rain[k];
                a[k] += r * front_warm(f).unwrap_or(f64::from(warm[k]));
                b[k] += r;
            }
        }
        for k in 0..nn {
            if b[k] > 1e-9 {
                warm[k] = (a[k] / b[k]) as f32;
            }
        }
    }
    // snow: a high tropical mountain gets its snow in the wet season, whatever its winter
    let snow = (0..nn)
        .map(|k| {
            let ts = f64::from(s.t[k]) + 6.5 * f64::from(s.e[k]).max(0.0);
            let cool = 1.0 - smoothc(15.0, 20.0, ts);
            (1.0 + 0.9 * cool * (0.5 - f64::from(warm[k]))) as f32
        })
        .collect();
    Seasons {
        warm,
        snow,
        sea_km: s.dsea.to_vec(),
        facing,
        windward,
        lapse: s.e.iter().map(|&e| 6.5 * e.max(0.0)).collect(),
        set,
    }
}

/// How long and dry the summer is, 0 to 1: its rain, in a land warm enough (`t`, °C) for the
/// drought to bite.
pub fn dry_summer(warm: f64, t: f64) -> f64 {
    smoothc(0.42, 0.28, warm) * smoothc(6.0, 10.0, t)
}

/// How far the year has a dry season at all, whichever: 0 with even rain (a hot land then
/// grows forest or bush, not savanna).
pub fn has_dry_season(warm: f64) -> f64 {
    smoothc(0.55, 0.63, warm).max(smoothc(0.45, 0.37, warm))
}

/// The regime of a place from the share of its rain in the warm half-year and its mean
/// temperature, °C.
pub fn regime(warm: f64, t: f64) -> Regime {
    if warm < 0.42 && t < 3.0 {
        Regime::SnowyWinter
    } else if warm < 0.38 && t >= 6.0 {
        Regime::DrySummer
    } else if warm > 0.64 {
        Regime::DryWinter
    } else {
        Regime::Even
    }
}

const POINTS: [&str; 8] = [
    "north",
    "north-east",
    "east",
    "south-east",
    "south",
    "south-west",
    "west",
    "north-west",
];

impl Seasons {
    /// The regime of cell `k` of the sheet and why it has it, in plain words.
    pub fn why(&self, k: usize, t: f64, fronts: &[Front]) -> (Regime, String) {
        let r = regime(f64::from(self.warm[k]), t);
        let mut why = vec![format!("{:.0} °C", t.round() + 0.0)];
        let sea = f64::from(self.sea_km[k]);
        why.push(if sea > 1000.0 {
            "no sea near".into()
        } else if sea < 3.0 {
            "by the sea".into()
        } else {
            // (by steps of 5 km: the reasons are few enough to store as a table)
            format!(
                "{:.0} km from the sea",
                ((sea / 5.0).round() * 5.0).max(5.0)
            )
        });
        let main = fronts
            .iter()
            .max_by(|a, b| a.share.total_cmp(&b.share))
            .map_or(270.0, |f| f.from_deg);
        let from = POINTS[(main / 45.0).round() as usize % 8];
        why.push(if self.windward[k] > 0.5 {
            format!("a mountainside facing the {from} wind")
        } else if self.facing[k] > 0.4 && sea < 1000.0 {
            format!("{from} wind off the sea")
        } else {
            format!("{from} wind over land")
        });
        let ts = t + f64::from(self.lapse[k]);
        let cause = if self.set {
            "the winds bring their rain in the seasons set on them"
        } else {
            match r {
                Regime::DrySummer => "the sea wind brings its rain in winter",
                Regime::DryWinter if ts >= 15.0 => {
                    "hot land, where the rain comes in the hot season"
                }
                Regime::DryWinter => "inland, where the cold winter air is dry",
                Regime::SnowyWinter if self.windward[k] > 0.5 => {
                    "winter storms climb the mountains"
                }
                Regime::SnowyWinter => "winter storms come in from the sea",
                Regime::Even if ts >= 17.0 => "so wet that it rains all year",
                Regime::Even => "neither the sea nor the inland air rules the year",
            }
        };
        (r, format!("{}: {} ({cause})", r.name(), why.join(", ")))
    }
}

/// The season layer of a world for the sandbox: the kinds' names, and for each land cell of the
/// sheet its kind (-1 the sea) and its reason (index into `why`). None before v8.
pub fn layer(w: &super::world::World, fronts: &[Front]) -> Option<String> {
    let s = w.seasons.as_ref()?;
    let mut table: Vec<String> = Vec::new();
    let mut at: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let (mut kind, mut why) = (Vec::new(), Vec::new());
    for k in 0..w.n * w.n {
        if w.sea[k] != 0 {
            kind.push("-1".to_string());
            why.push("-1".to_string());
            continue;
        }
        let (r, text) = s.why(k, f64::from(w.t[k]), fronts);
        let i = *at.entry(text.clone()).or_insert_with(|| {
            table.push(text);
            table.len() - 1
        });
        kind.push((r as usize).to_string());
        why.push(i.to_string());
    }
    // (the names and reasons hold no quotes or backslashes)
    let quoted = |v: &[String]| {
        v.iter()
            .map(|s| format!("\"{s}\""))
            .collect::<Vec<_>>()
            .join(",")
    };
    let names: Vec<String> = Regime::ALL.iter().map(|r| r.name().to_string()).collect();
    Some(format!(
        "{{\"n\":{},\"cell_km\":{},\"names\":[{}],\"reasons\":[{}],\"kind\":[{}],\"why\":[{}]}}\n",
        w.n,
        w.kmpp,
        quoted(&names),
        quoted(&table),
        kind.join(","),
        why.join(",")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The four regimes stand where the design puts them.
    #[test]
    fn regimes_follow_warmth_and_sea() {
        let r =
            |ts: f64, t: f64, p: f64, mar: f64, up: f64| regime(natural_warm(ts, p, mar, up), t);
        assert_eq!(
            r(15.0, 15.0, 600.0, 0.9, 0.0),
            Regime::DrySummer,
            "warm coast"
        );
        assert_eq!(r(15.0, 15.0, 600.0, 0.0, 0.0), Regime::Even, "warm inland");
        assert_eq!(
            r(25.0, 25.0, 900.0, 0.0, 0.0),
            Regime::DryWinter,
            "savanna inland"
        );
        assert_eq!(
            r(25.0, 25.0, 900.0, 1.0, 0.0),
            Regime::DryWinter,
            "savanna coast"
        );
        assert_eq!(r(26.0, 26.0, 2600.0, 0.5, 0.0), Regime::Even, "rainforest");
        assert_eq!(
            r(0.0, 0.0, 500.0, 0.0, 0.0),
            Regime::DryWinter,
            "cold inland"
        );
        assert_eq!(
            r(0.0, 0.0, 900.0, 0.9, 0.0),
            Regime::SnowyWinter,
            "cold coast"
        );
        assert_eq!(r(9.0, 9.0, 900.0, 0.5, 0.0), Regime::Even, "temperate");
        assert_eq!(
            r(9.0, 0.0, 1500.0, 0.6, 1.0),
            Regime::SnowyWinter,
            "windward mountain"
        );
    }

    /// The savannas the user approved keep their dry season wherever the land is hot.
    #[test]
    fn savannas_keep_their_dry_season() {
        for ts in [21.0, 24.0, 28.0] {
            for p in [450.0, 900.0, 1400.0] {
                for mar in [0.0, 0.5, 1.0] {
                    let w = natural_warm(ts, p, mar, 1.0);
                    assert!(
                        has_dry_season(w - 0.06) > 0.99,
                        "{ts} °C, {p} mm, sea {mar}: {w}"
                    );
                }
            }
        }
    }
}
