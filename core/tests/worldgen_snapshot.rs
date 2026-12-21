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

/// Versions 3 to 5 (added 21 Dec, before generator G6 and its tectonic provinces): every
/// grid, the strike included, so G6 can be built beside them without moving them.
#[test]
fn world_sheet_snapshots_g3_to_g5() {
    let table = biomes::load_default().expect("atlas biome table");
    let mut changed = Vec::new();
    for (code, expected) in SNAPSHOTS_G3_G5 {
        let w = world::generate(&world::WorldSettings::parse(code).unwrap(), &table);
        let mut h = world_hash(&w, true);
        for grid in [&w.strike, &w.strike_k, &w.vh] {
            for v in grid.iter() {
                for b in v.to_le_bytes() {
                    h ^= u64::from(b);
                    h = h.wrapping_mul(0x0100_0000_01b3);
                }
            }
        }
        if h != *expected {
            changed.push(format!("{code}: hash {h:#018x}, expected {expected:#018x}"));
        }
    }
    assert!(
        changed.is_empty(),
        "world sheet output changed:\n{}",
        changed.join("\n")
    );
}

const SNAPSHOTS_G3_G5: &[(&str, u64)] = &[
    (
        "G3_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5",
        0x7187_e232_1503_9eae,
    ),
    (
        "G3_S100_R1_T25_P2400_C1_W6_Astable_D0.6_Y0.5",
        0xb05d_1038_2a49_8a1e,
    ),
    (
        "G4_S100_R3_T10_P900_CNW_W2_Asubduction_D0.6_Y0.5",
        0x61e6_b2c6_60f5_0179,
    ),
    (
        "G4_S60_R4_T0_P700_C0_W3_Arift_D0.8_Y0.7",
        0x0786_34ac_0757_f8d4,
    ),
    (
        "G5_S100_R3_T25_P200_C1_W3_Acollision_D0.6_Y0.5",
        0x3884_7fa7_fed6_08f0,
    ),
    (
        "G5_S100_R5_T12_P1100_C1_W1_Acollision_D0.6_Y0.5",
        0x1376_1c57_b239_1dd0,
    ),
    (
        "G5_S30_R3_T10_P900_CW_W4_Aauto_D0.6_Y0.5_FW70+S30wp",
        0x212d_db15_0ef4_d3dc,
    ),
    (
        "G5_S250_R3_T15_P1200_CSE_W5_Arift_D0.4_Y0.3",
        0x805d_7ae3_5844_a930,
    ),
    (
        "G5_S100_R2_T5_P600_C0_W7_Astable_D0.9_Y0.9",
        0x52af_686a_38d7_de65,
    ),
];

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
