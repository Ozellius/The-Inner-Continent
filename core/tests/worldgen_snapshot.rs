//! Fixed-seed snapshots of the world sheet, generator versions 1 and 2.
//!
//! Each world's grids are hashed; the hash must never change. If one does, the generator's
//! output changed: either it is a bug to fix, or a deliberate change that raises
//! GENERATOR_VERSION (old versions must keep rebuilding old worlds). Never update a hash
//! without that decision. The same hashes must come out on Windows and Linux.

use game_core::worldgen::{GENERATOR_VERSION, biomes, world};

/// FNV-1a over all the bytes of a world's grids. `v2` adds the grids version 2 fills
/// (version 1 hashes stay as they were).
fn world_hash(w: &world::World, v2: bool) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |bytes: &[u8]| {
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    for grid in [&w.e, &w.t, &w.p, &w.asp, &w.acc, &w.vh, &w.w] {
        for v in grid.iter() {
            eat(&v.to_le_bytes());
        }
    }
    eat(&w.sea);
    eat(&w.lith);
    for v in &w.down {
        eat(&v.to_le_bytes());
    }
    if v2 {
        eat(&w.lake);
        for grid in [&w.grain, &w.grain_k, &w.age, &w.ice] {
            for v in grid.iter() {
                eat(&v.to_le_bytes());
            }
        }
    }
    h
}

fn check(list: &[(&str, u64)], v2: bool) {
    let table = biomes::load_default().expect("atlas biome table");
    let mut changed = Vec::new();
    for (code, expected) in list {
        let w = world::generate(&world::WorldSettings::parse(code).unwrap(), &table);
        let got = world_hash(&w, v2);
        if got != *expected {
            changed.push(format!(
                "{code}: hash {got:#018x}, expected {expected:#018x}"
            ));
        }
    }
    assert!(
        changed.is_empty(),
        "world sheet output changed (generator v{GENERATOR_VERSION}):
{}",
        changed.join(
            "
"
        )
    );
}

#[test]
fn world_sheet_snapshots_v1() {
    check(SNAPSHOTS, false);
}

#[test]
fn world_sheet_snapshots_v2() {
    check(SNAPSHOTS_V2, true);
}

/// Version 2, frozen 4 Dec (TRANSMISSION 233): the baseline (R3, D Varied, Y0.5, temperate)
/// in each setting, and a cold world (glaciers, lakes).
const SNAPSHOTS_V2: &[(&str, u64)] = &[
    (
        "G2_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5",
        0x1e23_9982_38a5_f3f3,
    ),
    (
        "G2_S100_R3_T10_P900_C1_W2_Asubduction_D0.6_Y0.5",
        0x3460_3930_e824_64ad,
    ),
    (
        "G2_S100_R3_T10_P900_C1_W3_Arift_D0.6_Y0.5",
        0x00c1_048e_9014_c46e,
    ),
    (
        "G2_S100_R3_T10_P900_C1_W4_Astable_D0.6_Y0.5",
        0xc14d_562e_ac4c_1c88,
    ),
    (
        "G2_S100_R3_T4_P1200_C0_W5_Aauto_D0.6_Y1",
        0x229d_b8b6_a22a_6d5c,
    ),
];

const SNAPSHOTS: &[(&str, u64)] = &[
    (
        "S100_R3_T10_P900_C1_W1_Acollision_D0.85",
        0xa211_fa00_f7f1_916a,
    ),
    (
        "S50_R4_T4_P300_C0_W7_Acollision_D0.3",
        0xd1d6_e435_dcbb_290a,
    ),
    ("S100_R3_T-3_P450_C1_W5_Arift_D0.85", 0x27b9_dc56_94ca_f805),
    ("S100_R1_T6_P480_C0_W4_Astable_D0.85", 0x0732_9fdb_4d3d_8842),
    (
        "S100_R2_T16_P600_C1_W3_Asubduction_D0.6",
        0xa96f_18a2_d984_96ac,
    ),
];
