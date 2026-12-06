//! The geology model's coherence (user, 6 Dec, TRANSMISSION 279): landforms follow the rock and
//! what lies on it. On worlds with volcanoes, soft basins and limestone, every 100 m cell is
//! checked against the rules: no badlands under a volcanic apron or off soft beds, no doline
//! off limestone or near the water table, no tower karst off limestone or under an apron.

use game_core::worldgen::{biomes, geology, global, karst, landforms, rivers, world};

fn check(code: &str) {
    let ws = world::WorldSettings::parse(code).unwrap();
    let w = world::generate(&ws, &biomes::load_default().unwrap());
    let sd = ws.seed * 101.0;
    let g = global::build(&w, ws.size_km, sd, global::Fabric::Strike);
    let mut net = rivers::trace(&g, sd);
    let lf = landforms::place(&g, &mut net, sd);
    let gk = g.m / 1000.0;
    for j in (0..g.n).step_by(3) {
        for i in (0..g.n).step_by(3) {
            let k = j * g.n + i;
            if g.sea[k] != 0 {
                continue;
            }
            let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
            let s = g.geo.at(x, y);
            let bk = game_core::worldgen::dry::badland_k(&lf.dry, &g, x, y);
            if bk > 0.0 {
                assert!(
                    s.ash < 0.6,
                    "{code}: badlands under a volcanic apron at ({x:.2}, {y:.2})"
                );
                assert!(
                    s.soft > 0.0,
                    "{code}: badlands off soft beds at ({x:.2}, {y:.2})"
                );
            }
            if karst::tower_k(&g, x, y) > 0.0 {
                assert!(
                    s.limestone > 0.0,
                    "{code}: tower karst off limestone at ({x:.2}, {y:.2})"
                );
                assert!(
                    s.ash < 0.6,
                    "{code}: tower karst under an apron at ({x:.2}, {y:.2})"
                );
            }
        }
    }
    // doline candidates: limestone, the water table at least 12 m down
    let mut bad = 0usize;
    let step = karst::DOLINE_STEP;
    let m = (ws.size_km / step) as i64;
    for j in 0..m {
        for i in 0..m {
            if let Some((x, y, _)) = karst::doline_at(&g, i as f64, j as f64, sd) {
                let s = g.geo.at(x, y);
                assert!(
                    s.limestone > 0.0,
                    "{code}: doline off limestone at ({x:.2}, {y:.2})"
                );
                assert!(
                    s.hand >= 0.012,
                    "{code}: doline {:.0} m above the base level at ({x:.2}, {y:.2})",
                    s.hand * 1000.0
                );
                bad += usize::from(geology::allow(geology::Feature::Doline, &s) <= 0.0);
            }
        }
    }
    assert_eq!(bad, 0, "{code}: dolines the rules forbid");
}

#[test]
fn landforms_follow_the_geology() {
    // a rift field with many vents, and a subduction coast with stratovolcanoes and soft basins
    check("G2_S100_R3_T20_P900_C1_W3_Arift_D0.6_Y0.5");
    check("G2_S107_R3_T20_P900_C1_W1_Asubduction_D0.6_Y0.5");
}
