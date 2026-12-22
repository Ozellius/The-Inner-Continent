//! The height belts of the cold, in one place, so forest, glaciers and the valleys of the old
//! ice always agree (user, 17 Dec: geo-climatic coherence). From the valley up: forest, alpine
//! pasture, thin tundra and rock, then today's snow. Everything within some 1,200 m under
//! today's snow line lay under ice in the last cold age.
//!
//! All temperatures are yearly means, °C, at the ground's real height. Values Proposed.

use super::js::smoothc;

/// How much colder the last cold age was, °C (snow lines about 1,200 m lower, as in the Alps).
pub const COLD_AGE: f64 = 8.0;
/// How deep the alpine pasture is above the trees, °C (some 450 m).
pub const PASTURE: f64 = 3.0;
/// The most that shade, hollows that gather snow and a regional swing warm the snow line, °C
/// each: together some 300 to 500 m, as on real mountains.
pub const SHADE: f64 = 1.1;
pub const HOLLOW: f64 = 1.2;
pub const SWING: f64 = 1.0;

/// How warm a land is, 0 (cold) to 1, by its temperature at sea level: this tells a cold land
/// from a high mountain in a temperate one.
pub fn warm_land(t_sea: f64) -> f64 {
    smoothc(0.0, 4.4, t_sea)
}

/// Yearly evaporation the warmth allows, mm (the runoff's own measure).
pub fn evaporation(t: f64) -> f64 {
    (300.0 + 35.0 * t).max(300.0)
}

/// The rain as the ground feels it, mm (generator v8; user, 22 Dec: dry or wet was judged from
/// the rain alone, so cold lands, where little evaporates, counted as dry). From 10 °C up it is
/// the rain itself, the measure every rule was tuned with; at 0 °C and colder the same rain
/// counts for a little over twice as much. A cold desert (under about 150 mm) stays one.
pub fn effective_rain(p: f64, t: f64) -> f64 {
    p * (evaporation(10.0) / evaporation(t)).max(1.0)
}

/// The rain a closed forest needs, mm, at the mean temperature `t`: 630 at 10 °C and 28 more for
/// each degree above; under it, the same effective rain (v8: about 290 at 0 °C, as the taiga).
pub fn forest_rain(t: f64) -> f64 {
    let need = 350.0 + 28.0 * t.max(10.0);
    need * (evaporation(t) / evaporation(10.0)).min(1.0)
}

/// The tree line: +1.3 °C on the mountains of temperate and warm lands, -4.5 °C in cold lands,
/// whose short summers are warm (taiga).
pub fn tree_line(t_sea: f64) -> f64 {
    -4.5 + 5.8 * warm_land(t_sea)
}

/// The snow line for the rain and snow of a year (mm): the more falls, the milder the place
/// where it outlasts the summer.
pub fn snow_line(p: f64) -> f64 {
    const AT: [(f64, f64); 7] = [
        (200.0, -14.0),
        (300.0, -12.5),
        (600.0, -9.5),
        (1000.0, -7.0),
        (1500.0, -4.5),
        (2000.0, -3.0),
        (3000.0, -1.0),
    ];
    let mut at = AT[0];
    for q in AT {
        if p < q.0 {
            let w = ((p - at.0) / (q.0 - at.0).max(1e-9)).clamp(0.0, 1.0);
            return at.1 + (q.1 - at.1) * w;
        }
        at = q;
    }
    at.1
}

/// How far snow gathered to ice in the last cold age, 0 to 1, where that age's yearly mean was
/// `ta`: from -2 to -6 °C, up to 4 °C colder (600 m higher) where little snow falls.
pub fn old_ice(ta: f64, p: f64) -> f64 {
    let dry = 4.0 * smoothc(600.0, 200.0, p);
    smoothc(-2.0 - dry, -6.0 - dry, ta)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From the valley up: trees, then pasture, then snow; a glacier among the woods needs the
    /// heavy snow of a rain coast (over about 2,000 mm).
    #[test]
    fn belts_in_order() {
        let most = SHADE + HOLLOW + SWING;
        for t_sea in [4.0, 8.0, 12.0, 20.0, 28.0] {
            let tl = tree_line(t_sea);
            for p in (200..=3000).step_by(50).map(f64::from) {
                assert!(snow_line(p) < tl - 2.0, "snow line in the woods, {p} mm");
                if p <= 1500.0 {
                    assert!(
                        snow_line(p) + most < tl - 2.0,
                        "the lowest ice under the tree line, {p} mm"
                    );
                }
            }
        }
    }

    /// The taiga: lowlands stay well below the tree line in every land down to -1 °C.
    #[test]
    fn cold_lowlands_keep_their_forest() {
        for k in -4..=100 {
            let t = k as f64 * 0.25;
            assert!(t - tree_line(t) > 2.5, "thin lowland forest at {t} °C");
        }
    }

    /// Wherever snow outlasts the summer today, the cold age laid ice, and well below it too.
    #[test]
    fn old_ice_reached_lower_than_todays() {
        let most = SHADE + HOLLOW + SWING;
        for p in (200..=3000).step_by(50).map(f64::from) {
            let t = (snow_line(p) + most).min(0.0);
            assert!(old_ice(t - COLD_AGE, p) > 0.9, "{p} mm, {t} °C");
        }
    }

    /// Effective rain: the rain itself from 10 °C up, more in the cold, never a jump.
    #[test]
    fn effective_rain_only_helps_the_cold() {
        for p in [100.0, 400.0, 900.0, 2400.0] {
            for t in [10.0, 12.0, 20.0, 28.0] {
                assert!((effective_rain(p, t) - p).abs() < 1e-9, "{p} mm, {t} °C");
            }
            let mut last = effective_rain(p, 12.0);
            for k in 0..200 {
                let v = effective_rain(p, 12.0 - 0.1 * k as f64);
                // (steepest just above 0 °C: 650 × 35 / 300² = 0.25 a degree)
                assert!(v >= last - 1e-9 && v - last < 0.026 * p, "{p} mm: a jump");
                last = v;
            }
        }
        assert!(
            effective_rain(700.0, 0.0) > 1400.0,
            "700 mm at 0 °C is a wet land"
        );
        assert!(
            effective_rain(130.0, 0.0) < 300.0,
            "a cold desert stays dry"
        );
    }

    #[test]
    fn more_snow_lowers_the_snow_line() {
        for p in (200..3000).step_by(50).map(f64::from) {
            assert!(snow_line(p + 50.0) > snow_line(p));
        }
    }
}
