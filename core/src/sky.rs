//! The sun, the moon and the light of an hour, and the snow and ice of a year (SE3 to SE5, NL1
//! to NL5), ported from the Sun and Season prototype. Numbers in `data/source/sky`. Everything
//! follows from the world's code and the date, so the same day always looks the same.

use crate::worldgen::world::{Season, WorldSettings};
use serde_json::Value;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::path::Path;

const D2R: f64 = PI / 180.0;

pub struct Sight {
    pub id: String,
    pub name: String,
    pub least: f64,
    /// the light the ranges are for
    pub typical: f64,
    pub ranges: Ranges,
    pub detail_m: f64,
}

/// How far one makes out big shapes, map detail and every symbol, m.
pub type Ranges = [f64; 3];

pub struct Weather {
    pub id: String,
    pub light: f64,
    pub shadows: bool,
    pub ranges: Ranges,
    pub veil: f64,
    /// the same over ground the explorer has already seen, on their own map
    pub veil_known: f64,
    /// what it does to the flow of the rivers, times that of the season
    pub flow: f64,
    /// share of the distance a walk slides off its line in it (core/src/drift.rs)
    pub drift: f64,
}

pub struct Sky {
    rules: HashMap<String, f64>,
    /// Warmth at sea level, latitude, swing of the year; coldest first.
    lats: Vec<[f64; 3]>,
    /// Lightest first.
    pub sights: Vec<Sight>,
    pub weathers: Vec<Weather>,
}

/// What a world's code says of its climate.
#[derive(Clone, Copy, Debug)]
pub struct Climate {
    pub lat: f64,
    /// Warmest day above the yearly mean, °C.
    pub swing: f64,
    /// Rain and snow of a year, mm.
    pub rain: f64,
}

/// The sun or the moon in the sky: height and compass bearing (from the north, clockwise), degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub height: f64,
    pub bearing: f64,
}

fn read(root: &Path, table: &str) -> Result<Vec<Value>, String> {
    let p = root.join("data/game/sky").join(table);
    let s = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
}

fn num(v: &Value, key: &str) -> Result<f64, String> {
    v[key].as_f64().ok_or_else(|| format!("no {key} in {v}"))
}

fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or("").to_string()
}

fn ranges(v: &Value) -> Result<Ranges, String> {
    Ok([
        num(v, "big_shapes")?,
        num(v, "map_detail")?,
        num(v, "every_symbol")?,
    ])
}

fn smooth(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A number from 0 to 1 fixed for a whole number of a named stream.
fn hash(stream: u32, i: i64) -> f64 {
    let mut h = (i as u64)
        .wrapping_mul(0x9e37_79b9_7f4a_7c15)
        .wrapping_add(u64::from(stream).wrapping_mul(0xd1b5_4a32_d192_ed03));
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((h ^ (h >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// Smooth noise over the days, -1 to 1, that joins 31 December to 1 January.
fn wave(stream: u32, day: f64, every: f64) -> f64 {
    let n = (365.0 / every).round() as i64;
    let x = day.rem_euclid(365.0) / 365.0 * n as f64;
    let (i, f) = (x.floor() as i64, x - x.floor());
    let t = f * f * (3.0 - 2.0 * f);
    let (a, b) = (hash(stream, i % n), hash(stream, (i + 1) % n));
    (a + (b - a) * t) * 2.0 - 1.0
}

/// Snow and ice through the year, on cells of `CELL_M`.
pub struct Year {
    /// Cells a side.
    pub n: usize,
    /// Day by day from 1 January, row by row: 10 × the square root of the depth in cm.
    pub snow: Vec<u8>,
    /// The ice a lake would carry there, cm.
    pub ice: Vec<u8>,
    /// The flow of the rivers each day, against its mean of the year.
    pub flow: Vec<f32>,
}

/// Side of a cell of `Year`, m.
pub const CELL_M: f64 = 40.0;
/// Days in the year.
pub const DAYS: usize = 365;
/// Days over which the sun's path is taken as the same, for the shadows on the snow.
const SUN_DAYS: usize = 10;

/// The ground a year of snow falls on.
pub struct Ground<'a> {
    /// Cells of 20 m a side, height in km, yearly mean (°C) and forest at each.
    pub n: usize,
    pub e: &'a [f32],
    pub mean: &'a [f64],
    pub forest: &'a [bool],
    /// Glacier: its ice goes on melting once the snow is gone.
    pub glacier: &'a [bool],
}

impl Sky {
    pub fn load(root: &Path) -> Result<Sky, String> {
        let mut rules = HashMap::new();
        for v in read(root, "sky_rules.json")? {
            rules.insert(text(&v, "id"), num(&v, "value")?);
        }
        let mut lats = Vec::new();
        for v in read(root, "latitudes.json")? {
            lats.push([
                num(&v, "warmth_at_sea_level")?,
                num(&v, "latitude")?,
                num(&v, "swing_of_the_year")?,
            ]);
        }
        lats.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut sights = Vec::new();
        for v in read(root, "sight.json")? {
            sights.push(Sight {
                id: text(&v, "id"),
                name: text(&v, "name"),
                least: num(&v, "least_light")?,
                typical: num(&v, "typical_light")?,
                ranges: ranges(&v)?,
                detail_m: num(&v, "sight_on_a_detail_map")?,
            });
        }
        sights.sort_by(|a, b| b.least.total_cmp(&a.least));
        let mut weathers = Vec::new();
        for v in read(root, "weather.json")? {
            weathers.push(Weather {
                id: text(&v, "id"),
                light: num(&v, "light_left")?,
                shadows: v["sun_shadows"].as_bool().unwrap_or(false),
                ranges: ranges(&v)?,
                veil: num(&v, "veil_beyond_it")?,
                veil_known: num(&v, "veil_over_known_ground")?,
                flow: num(&v, "river_flow")?,
                drift: num(&v, "drift")?,
            });
        }
        if lats.len() < 2 || sights.is_empty() || weathers.is_empty() {
            return Err("data/game/sky: a table is empty".into());
        }
        Ok(Sky {
            rules,
            lats,
            sights,
            weathers,
        })
    }

    /// A number of `sky_rules.csv`.
    pub fn rule(&self, id: &str) -> f64 {
        *self
            .rules
            .get(id)
            .unwrap_or_else(|| panic!("sky_rules.csv has no {id}"))
    }

    pub fn weather(&self, id: &str) -> Result<&Weather, String> {
        self.weathers
            .iter()
            .find(|w| w.id == id)
            .ok_or_else(|| format!("no weather {id}"))
    }

    /// The climate of a world code: its fields T (°C at sea level) and P (mm).
    pub fn climate(&self, code: &str) -> Result<Climate, String> {
        let field = |c: char| {
            code.split('_')
                .find_map(|f| f.strip_prefix(c)?.parse::<f64>().ok())
                .ok_or_else(|| format!("{code}: no field {c}"))
        };
        let t = field('T')?;
        let l = &self.lats;
        let i = l.partition_point(|r| r[0] <= t).clamp(1, l.len() - 1);
        let f = ((t - l[i - 1][0]) / (l[i][0] - l[i - 1][0])).clamp(0.0, 1.0);
        let at = |c: usize| l[i - 1][c] + (l[i][c] - l[i - 1][c]) * f;
        Ok(Climate {
            lat: at(1),
            swing: at(2),
            rain: field('P')?,
        })
    }

    /// Where a world's prevailing wind comes from on a day, degrees clockwise from the north: the
    /// strongest of its winds (code field F) that blow in that season, or the west wind. The wind
    /// of the hour comes with the simulated weather.
    pub fn wind_from(code: &str, day: f64) -> Result<f64, String> {
        // the seasons start on 1 March, June, September and December (SE1)
        let season = match day {
            d if d < 60.0 => Season::Winter,
            d if d < 152.0 => Season::Spring,
            d if d < 244.0 => Season::Summer,
            d if d < 335.0 => Season::Autumn,
            _ => Season::Winter,
        };
        let fronts = WorldSettings::parse(code)?.fronts;
        let mut best: Option<(f64, f64)> = None;
        for f in &fronts {
            let on = f.seasons.is_empty() || f.seasons.contains(&season);
            if on && best.is_none_or(|b| f.share > b.0) {
                best = Some((f.share, f.from_deg));
            }
        }
        Ok(best.map_or(270.0, |b| b.1))
    }

    /// The angle between the sun and the equator, radians.
    fn declination(&self, day: f64) -> f64 {
        self.rule("axis_tilt") * (2.0 * PI * (day - 81.0) / 365.0).sin() * D2R
    }

    fn body(lat: f64, dl: f64, from_noon: f64) -> Body {
        let (phi, ha) = (lat * D2R, from_noon * 15.0 * D2R);
        let s = phi.sin() * dl.sin() + phi.cos() * dl.cos() * ha.cos();
        let az = (-ha.sin()).atan2(dl.tan() * phi.cos() - phi.sin() * ha.cos());
        Body {
            height: s.clamp(-1.0, 1.0).asin() / D2R,
            bearing: (az / D2R).rem_euclid(360.0),
        }
    }

    pub fn sun(&self, lat: f64, day: f64, hour: f64) -> Body {
        Self::body(lat, self.declination(day), hour - 12.0)
    }

    /// Hours of daylight, 0 to 24; the sun stands highest at 12.
    pub fn day_length(&self, lat: f64, day: f64) -> f64 {
        let x = -(lat * D2R).tan() * self.declination(day).tan();
        2.0 * x.clamp(-1.0, 1.0).acos() / D2R / 15.0
    }

    /// Where the moon is in its cycle, 0 to 1: new at 0, full at 0.5.
    pub fn moon_phase(&self, day: f64) -> f64 {
        let m = self.rule("moon_days");
        ((day + self.rule("moon_start")) / m).rem_euclid(1.0)
    }

    /// The moon, and the lit share of its face.
    pub fn moon(&self, lat: f64, day: f64, hour: f64) -> (Body, f64) {
        let p = self.moon_phase(day);
        // the full moon stands where the sun is half a year away
        let dl = self.declination(day + 365.0 * p);
        let b = Self::body(lat, dl, hour - 12.0 - 24.0 * p);
        (b, (1.0 - (2.0 * PI * p).cos()) / 2.0)
    }

    /// Mean temperature of a day where the year averages `mean`, °C.
    pub fn air(&self, c: &Climate, mean: f64, day: f64) -> f64 {
        mean + c.swing * (2.0 * PI * (day - self.rule("warmest_day")) / 365.0).cos()
            + self.rule("spell_swing") * wave(1, day, 5.0)
            + self.rule("day_swing") * wave(2, day, 1.3)
    }

    /// The sun's light on open ground by its height: full day from 6° up, night from 12° under.
    pub fn sun_light(height: f64) -> f64 {
        match height {
            h if h >= 6.0 => 1.0,
            h if h >= 0.0 => 0.5 + 0.5 * h / 6.0,
            h if h >= -6.0 => 0.12 + 0.38 * (h + 6.0) / 6.0,
            h if h >= -12.0 => 0.02 + 0.10 * (h + 12.0) / 6.0,
            _ => 0.0,
        }
    }

    /// The light at a place, 0 to 1 (NL3).
    pub fn light(
        &self,
        sun: Body,
        moon: (Body, f64),
        w: &Weather,
        shaded: bool,
        forest: bool,
        snow_cm: f64,
    ) -> f64 {
        let up = (1.5 * (moon.0.height * D2R).sin()).clamp(0.0, 1.0);
        let night = (self.rule("moon_light") * moon.1 * up).max(self.rule("star_light"));
        let shade = if shaded && sun.height > 0.0 {
            self.rule("shadow_light")
        } else {
            1.0
        };
        let mut l = (Self::sun_light(sun.height) * shade).max(night) * w.light;
        if forest {
            l *= self.rule("canopy_light");
        }
        if sun.height < -6.0 && snow_cm > 5.0 {
            l = (l * self.rule("snow_glow")).min(1.0);
        }
        l
    }

    /// The name of this light (NL5).
    pub fn sight(&self, light: f64) -> &Sight {
        let s = &self.sights;
        s.iter()
            .find(|t| light >= t.least)
            .unwrap_or(&s[s.len() - 1])
    }

    /// How far one sees in this light and this weather, in the open: the shortest of both; the
    /// ranges slide between the rows of the table (user, 23 Dec, TRANSMISSION 516).
    pub fn ranges(&self, light: f64, w: &Weather) -> Ranges {
        self.ranges_through(light, w, 1.0)
    }

    /// The same, the weather letting one see so many times farther.
    pub fn ranges_through(&self, light: f64, w: &Weather, times: f64) -> Ranges {
        let s = &self.sights;
        let i = s
            .iter()
            .position(|t| light >= t.typical)
            .unwrap_or(s.len() - 1)
            .max(1);
        let (a, b) = (&s[i - 1], &s[i]);
        let t = ((light.max(1e-6) / b.typical).ln() / (a.typical / b.typical).ln()).clamp(0.0, 1.0);
        std::array::from_fn(|q| {
            (b.ranges[q] * (a.ranges[q] / b.ranges[q]).powf(t)).min(w.ranges[q] * times)
        })
    }

    /// The share of the day's direct sun each cell gets, against open flat ground, by period of
    /// `SUN_DAYS` days: the mountains around keep the rest away. `h`: heights in m, `side` cells
    /// a row, `cell` m wide.
    fn sunshine(&self, lat: f64, h: &[f64], side: usize, cell: f64) -> Vec<Vec<f32>> {
        const WAYS: usize = 32;
        // the sun of each period: direction, tangent of its height, weight
        let suns: Vec<Vec<(usize, f64, f64)>> = (0..DAYS.div_ceil(SUN_DAYS))
            .map(|p| {
                let day = ((p as f64 + 0.5) * SUN_DAYS as f64).min(DAYS as f64);
                (0..48)
                    .map(|i| self.sun(lat, day, (f64::from(i) + 0.5) / 2.0))
                    .filter(|b| b.height > 0.0)
                    .map(|b| {
                        let way = (b.bearing / 360.0 * WAYS as f64).round() as usize % WAYS;
                        let el = b.height * D2R;
                        (way, el.tan(), el.sin())
                    })
                    .collect()
            })
            .collect();
        // steps that lengthen with the distance
        let mut steps = vec![1.5f64];
        while let Some(&s) = steps.last().filter(|&&s| s < side as f64) {
            steps.push((s * 1.12).max(s + 1.0));
        }
        let cells: Vec<usize> = (0..side * side).collect();
        crate::sites::par::par_map(&cells, |&q| {
            let (x, y) = ((q % side) as f64, (q / side) as f64);
            let horizon: [f64; WAYS] = std::array::from_fn(|w| {
                let (sin, cos) = (w as f64 / WAYS as f64 * 2.0 * PI).sin_cos();
                let mut most = 0.0f64;
                for s in &steps {
                    let (a, b) = ((x + s * sin).round(), (y - s * cos).round());
                    if a < 0.0 || b < 0.0 || a >= side as f64 || b >= side as f64 {
                        break;
                    }
                    most = most.max((h[b as usize * side + a as usize] - h[q]) / (s * cell));
                }
                most
            });
            suns.iter()
                .map(|sun| {
                    let all: f64 = sun.iter().map(|s| s.2).sum();
                    let lit: f64 = sun.iter().filter(|s| s.1 > horizon[s.0]).map(|s| s.2).sum();
                    if all > 0.0 { (lit / all) as f32 } else { 1.0 }
                })
                .collect()
        })
    }

    /// The snowpack and the lake ice of every day of the year (SE4, SE5).
    pub fn year(&self, c: &Climate, g: &Ground) -> Year {
        let r = |id: &str| self.rule(id);
        let n = g.n / 2;
        // each cell: mean warmth, height, share of the snow it holds, how fast it melts
        let low = g.e.iter().copied().fold(f32::MAX, f32::min);
        let h = |i: usize, j: usize| f64::from(g.e[j.min(g.n - 1) * g.n + i.min(g.n - 1)]) * 1000.0;
        let cells: Vec<usize> = (0..n * n).collect();
        // (read once: a rule asked for by its name at every step took most of the time)
        let (full, none) = (r("snow_slope_full"), r("snow_slope_none"));
        let (height_gain, lee_gain) = (r("snow_height_gain"), r("snow_lee"));
        let (melt, melt_sun, melt_cast) = (r("snow_melt"), r("melt_sun"), r("melt_cast"));
        let (melt_shade, melt_forest) = (r("melt_shade"), r("melt_forest"));
        let (snow_below, density) = (r("snow_below"), r("snow_density"));
        let (ice_melt, ice_growth) = (r("ice_melt"), r("ice_growth"));
        let (bare, thaw_from) = (r("bare_day") as usize - 1, r("thaw_from") - 1.0);
        let days: Vec<(f64, f64)> = (0..DAYS)
            .map(|d| {
                let wet = hash(3, d as i64) < r("wet_days");
                let mean = c.rain / (DAYS as f64 * r("wet_days"));
                let mm = if wet {
                    mean * (0.45 + 1.1 * hash(4, d as i64))
                } else {
                    0.0
                };
                (self.air(c, 0.0, d as f64 + 1.0), mm)
            })
            .collect();
        let heights: Vec<f64> = cells.iter().map(|&q| h(2 * (q % n), 2 * (q / n))).collect();
        let sunshine = self.sunshine(c.lat, &heights, n, 40.0);
        let series = crate::sites::par::par_map(&cells, |&q| {
            let (i, j) = (2 * (q % n), 2 * (q / n));
            let k = j * g.n + i;
            let mean = (g.mean[k] + g.mean[k + 1] + g.mean[k + g.n] + g.mean[k + g.n + 1]) / 4.0;
            let wood = [k, k + 1, k + g.n, k + g.n + 1]
                .iter()
                .filter(|&&q| g.forest[q])
                .count()
                >= 2;
            // over 80 m
            let gx = (h(i + 2, j) - h(i.saturating_sub(2), j)) / 80.0;
            let gy = (h(i, j + 2) - h(i, j.saturating_sub(2))) / 80.0;
            let s = gx.hypot(gy);
            let steep = (s / 0.35).min(1.0);
            // 1 faces south; 1 faces east, away from the west wind
            let (south, lee) = if s > 0.0 {
                (-gy / s * steep, -gx / s * steep)
            } else {
                (0.0, 0.0)
            };
            let hold = 1.0 - smooth(full, none, s.atan() / D2R);
            let gain = (1.0 + height_gain * (h(i, j) / 1000.0 - f64::from(low)))
                * (1.0 + lee_gain * lee)
                * hold;
            // sunny slopes melt faster while the sun reaches them; slopes facing away, and
            // ground in the shadow of the mountains, slower (the stronger of the two)
            let away = melt_shade * (-south).max(0.0);
            let melts: Vec<f64> = sunshine[q]
                .iter()
                .map(|&l| {
                    let l = f64::from(l);
                    melt * (1.0 + melt_sun * south.max(0.0) * l - away.max(melt_cast * (1.0 - l)))
                        * if wood { melt_forest } else { 1.0 }
                })
                .collect();
            let (mut water, mut frost, mut ice) = (0.0f64, 0.0f64, 0.0f64);
            let mut out = vec![0u8; 2 * DAYS];
            // from the bare day, twice round for the ice (the high lakes keep theirs); the snow
            // of a year starts from nothing there: what is older is the map's own firn
            let mut depth = vec![0.0f64; DAYS];
            // the rain and the melt of each day, mm
            let mut runs = vec![0f32; DAYS];
            let glacier = g.glacier[k];
            for step in 0..2 * DAYS {
                let d = (bare + step) % DAYS;
                if d == bare {
                    water = 0.0;
                }
                let t = days[d].0 + mean;
                let mut run = 0.0;
                if t < snow_below {
                    water += days[d].1 * gain;
                } else {
                    run += days[d].1;
                }
                if t > 0.0 {
                    let melt = melts[d / SUN_DAYS] * t;
                    run += if glacier { melt } else { melt.min(water) };
                    water = (water - melt).max(0.0);
                    ice = (ice - ice_melt * t).max(0.0);
                    frost = (ice / ice_growth).powi(2);
                } else {
                    frost -= t;
                    ice = ice_growth * frost.sqrt();
                }
                depth[d] = water;
                runs[d] = run as f32;
                out[DAYS + d] = ice.round().min(255.0) as u8;
            }
            // what the summer would not melt thins away before the bare day comes again
            let left = water;
            for (d, w) in depth.iter().enumerate() {
                let thaw = if d < bare {
                    ((d as f64 - thaw_from) / (bare as f64 - 1.0 - thaw_from)).max(0.0)
                } else {
                    0.0
                };
                let cm = (w - left * thaw).max(0.0) / (10.0 * density);
                out[d] = (10.0 * cm.sqrt()).round().min(255.0) as u8;
            }
            // (one cell in four is enough for the mean of the map)
            (
                out,
                if i % 4 == 0 && j % 4 == 0 {
                    runs
                } else {
                    Vec::new()
                },
            )
        });
        let mut y = Year {
            n,
            snow: vec![0; DAYS * n * n],
            ice: vec![0; DAYS * n * n],
            flow: self.flow(series.iter().map(|s| &s.1[..])),
        };
        for (q, (s, _)) in series.iter().enumerate() {
            for d in 0..DAYS {
                y.snow[d * n * n + q] = s[d];
                y.ice[d * n * n + q] = s[DAYS + d];
            }
        }
        y
    }
}

impl Sky {
    /// The flow of the rivers each day against its mean of the year, from the water (rain and
    /// melt, mm) that leaves each place each day: a part runs off fast, the rest seeps.
    fn flow<'a>(&self, places: impl Iterator<Item = &'a [f32]>) -> Vec<f32> {
        let r = |id: &str| self.rule(id);
        let mut all = vec![0.0f64; DAYS];
        for p in places {
            for (a, v) in all.iter_mut().zip(p) {
                *a += f64::from(*v);
            }
        }
        let stores = [
            (r("flow_quick"), r("flow_quick_days")),
            (1.0 - r("flow_quick"), r("flow_slow_days")),
        ];
        let mut flow = vec![0.0f64; DAYS];
        for (share, days) in stores {
            // (three times round the year: the stores forget how they started)
            let mut held = 0.0;
            for d in 0..3 * DAYS {
                held += share * all[d % DAYS];
                let out = held / days;
                held -= out;
                if d >= 2 * DAYS {
                    flow[d - 2 * DAYS] += out;
                }
            }
        }
        let mean = flow.iter().sum::<f64>() / DAYS as f64;
        flow.iter()
            .map(|v| (v / mean.max(1e-9)).clamp(r("flow_least"), r("flow_most")) as f32)
            .collect()
    }
}

/// Depth in cm from a byte of `Year::snow`.
pub fn snow_cm(v: u8) -> f64 {
    (f64::from(v) / 10.0).powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sky() -> Sky {
        Sky::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).unwrap()
    }

    fn code(t: i32) -> String {
        format!("G8_S100_R3_T{t}_P900_C1_W1_Acollision_D0.6_Y0.5")
    }

    #[test]
    fn the_wind_follows_the_code_and_the_season() {
        let from = |fronts: &str, day: f64| Sky::wind_from(&(code(10) + fronts), day).unwrap();
        assert_eq!(from("", 196.0), 270.0);
        let two = "_FNE60+S80w";
        assert_eq!(from(two, 196.0), 45.0);
        assert_eq!(from(two, 10.0), 180.0);
        assert_eq!(from(two, 360.0), 180.0);
    }

    #[test]
    fn warm_worlds_are_near_the_equator() {
        let s = sky();
        let l: Vec<f64> = [-8, 0, 8, 14, 20, 27]
            .iter()
            .map(|&t| s.climate(&code(t)).unwrap().lat)
            .collect();
        assert!(l.windows(2).all(|w| w[0] > w[1]), "{l:?}");
        // NL1: about an hour in the tropics, some hours at mid-latitudes
        let long = |t: i32| s.day_length(s.climate(&code(t)).unwrap().lat, 172.0);
        assert!((12.0..13.2).contains(&long(27)), "{}", long(27));
        assert!((14.5..16.5).contains(&long(14)), "{}", long(14));
        assert_eq!(long(-8), 24.0);
    }

    #[test]
    fn the_sun_rises_in_the_east_and_stands_south_at_noon() {
        let s = sky();
        let (m, n, e) = (
            s.sun(50.0, 81.0, 7.0),
            s.sun(50.0, 81.0, 12.0),
            s.sun(50.0, 81.0, 17.0),
        );
        assert!(
            m.height > 0.0 && (80.0..120.0).contains(&m.bearing),
            "{m:?}"
        );
        assert!(
            (n.height - 40.0).abs() < 0.5 && (n.bearing - 180.0).abs() < 0.5,
            "{n:?}"
        );
        assert!((240.0..280.0).contains(&e.bearing), "{e:?}");
        let half = s.day_length(50.0, 120.0) / 2.0;
        assert!(s.sun(50.0, 120.0, 12.0 - half).height.abs() < 0.01);
    }

    #[test]
    fn a_full_moon_is_up_at_midnight() {
        let s = sky();
        let full = (1..60)
            .find(|&d| (s.moon_phase(f64::from(d)) - 0.5).abs() < 0.02)
            .unwrap();
        let (b, lit) = s.moon(50.0, f64::from(full), 0.0);
        assert!(b.height > 20.0 && lit > 0.99, "{b:?} {lit}");
        assert!(s.moon(50.0, f64::from(full), 12.0).0.height < 0.0);
    }

    #[test]
    fn light_and_sight_fall_with_the_night() {
        let s = sky();
        let clear = s.weather("clear").unwrap();
        let body = |height: f64| Body {
            height,
            bearing: 0.0,
        };
        let l = |sun: f64, moon: f64, lit: f64, snow: f64| {
            s.light(body(sun), (body(moon), lit), clear, false, false, snow)
        };
        assert_eq!(s.sight(l(30.0, -10.0, 0.0, 0.0)).id, "day");
        assert_eq!(s.sight(l(-3.0, -10.0, 0.0, 0.0)).id, "dusk");
        assert_eq!(s.sight(l(-30.0, 60.0, 1.0, 0.0)).id, "full_moon");
        assert_eq!(s.sight(l(-30.0, -10.0, 0.0, 0.0)).id, "stars");
        assert_eq!(s.sight(l(-30.0, -10.0, 0.0, 30.0)).id, "half_moon");
        let fog = s.weather("fog").unwrap();
        assert!(s.light(body(30.0), (body(-9.0), 0.0), fog, false, false, 0.0) < 0.6);
    }

    #[test]
    fn sight_slides_with_the_light_and_stops_at_the_weather() {
        let s = sky();
        let clear = s.weather("clear").unwrap();
        for t in &s.sights {
            let r = s.ranges(t.typical, clear);
            assert!((0..3).all(|q| (r[q] - t.ranges[q]).abs() < 1.0), "{}", t.id);
        }
        // no step anywhere: a hundredth of the light changes a range by less than a tenth
        let mut last = s.ranges(1.0, clear);
        let mut l = 1.0;
        while l > 0.001 {
            l *= 0.99;
            let r = s.ranges(l, clear);
            assert!(
                (0..3).all(|q| r[q] <= last[q] && r[q] > 0.9 * last[q]),
                "{l}"
            );
            last = r;
        }
        let fog = s.weather("fog").unwrap();
        assert_eq!(s.ranges(1.0, fog), fog.ranges);
        assert_eq!(s.ranges(0.0, fog), s.ranges(0.0, clear));
    }

    /// Flat ground at the foot of a high wall to its south keeps its snow longer than the same
    /// ground with the wall to its north.
    #[test]
    fn mountain_shadows_keep_the_snow() {
        let s = sky();
        let c = s.climate(&code(8)).unwrap();
        let n = 80;
        let days = |wall: std::ops::Range<usize>| {
            let e: Vec<f32> = (0..n * n)
                .map(|k| if wall.contains(&(k / n)) { 1.6 } else { 1.0 })
                .collect();
            let (mean, forest) = (vec![1.0; n * n], vec![false; n * n]);
            let y = s.year(
                &c,
                &Ground {
                    n,
                    e: &e,
                    mean: &mean,
                    forest: &forest,
                    glacier: &vec![false; forest.len()],
                },
            );
            (0..DAYS)
                .filter(|d| snow_cm(y.snow[d * y.n * y.n + 20 * y.n + 20]) > 2.0)
                .count()
        };
        let (south, open, north) = (days(50..60), days(0..0), days(20..30));
        assert!(
            south > open + 5,
            "{south} days in the shadow, {open} in the open"
        );
        assert_eq!(north, open);
    }

    #[test]
    fn snow_lies_longer_higher_up_and_never_on_cliffs() {
        let s = sky();
        let c = s.climate(&code(8)).unwrap();
        // four strips of flat ground, 10, 4, -2 and -14 °C on average, and a cliff in the last
        let n = 80;
        let mean: Vec<f64> = (0..n * n)
            .map(|k| [10.0, 4.0, -2.0, -14.0][k % n / 20])
            .collect();
        let mut e = vec![1.0f32; n * n];
        for (k, v) in e.iter_mut().enumerate() {
            *v += [0.0, 0.0, 0.0, 0.06 * (k % n).saturating_sub(70) as f32][k % n / 20];
        }
        let forest = vec![false; n * n];
        let y = s.year(
            &c,
            &Ground {
                n,
                e: &e,
                mean: &mean,
                forest: &forest,
                glacier: &vec![false; forest.len()],
            },
        );
        let days = |i: usize| {
            (0..DAYS)
                .filter(|d| snow_cm(y.snow[d * y.n * y.n + 10 * y.n + i]) > 2.0)
                .count()
        };
        let (a, b, c2, top) = (days(5), days(15), days(25), days(32));
        assert!(a < b && b < c2 && c2 < top, "{a} {b} {c2} {top}");
        // even the highest ground is as the map draws it on the bare day
        let bare = s.rule("bare_day") as usize - 2;
        assert!((0..y.n).all(|i| y.snow[bare * y.n * y.n + 10 * y.n + i] == 0));
        assert_eq!(days(38), 0, "snow on a cliff");
        // a lake at 10 °C is open in July, one at -2 °C carries a walker in January
        let ice = |d: usize, i: usize| f64::from(y.ice[d * y.n * y.n + 10 * y.n + i]);
        assert_eq!(ice(196, 5), 0.0);
        assert!(ice(20, 25) > s.rule("ice_walk"));
    }
}
