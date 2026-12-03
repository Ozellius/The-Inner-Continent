//! Fixed-seed snapshots of the world sheet (generator version 1).
//!
//! Each world's grids are hashed; the hash must never change. If one does, the generator's
//! output changed: either it is a bug to fix, or a deliberate change that raises
//! GENERATOR_VERSION (old versions must keep rebuilding old worlds). Never update a hash
//! without that decision. The same hashes must come out on Windows and Linux.

use game_core::worldgen::{GENERATOR_VERSION, biomes, world};

/// FNV-1a over all the bytes of a world's grids.
fn world_hash(w: &world::World) -> u64 {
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
    h
}

#[test]
fn world_sheet_snapshots_v1() {
    let table = biomes::load_default().expect("atlas biome table");
    let mut changed = Vec::new();
    for (code, expected) in SNAPSHOTS {
        let w = world::generate(&world::WorldSettings::parse(code).unwrap(), &table);
        let got = world_hash(&w);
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
