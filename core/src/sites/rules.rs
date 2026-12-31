//! The rules of the land index, read from `data/game/sites/land_index.json` (Proposed values;
//! see the `_about` notes there). That folder is outside the terrain stamp, so changing a rule
//! keeps the saved worlds and bakes.

use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Clone, Debug)]
pub struct Rules {
    pub border: Border,
    pub summit: Summit,
    pub col: Col,
    pub ridge: Ridge,
    pub cliff: Cliff,
    pub wall: Wall,
    pub rapid: Rapid,
    pub fall: Fall,
    pub lake: Lake,
    pub records: Records,
    pub cave: Cave,
    pub canyon: Canyon,
    pub glacier: Glacier,
    pub geothermal: Geothermal,
    pub access: Access,
}

/// Where the explorer can get, and what must be reached (user, 31 Dec).
#[derive(Deserialize, Clone, Debug)]
pub struct Access {
    pub near_m: f64,
    pub near_up_m: f64,
    pub bank_m: f64,
    pub scramble_m: f64,
    pub rope_m: f64,
    pub canyon_in_m: f64,
    pub canyon_out_m: f64,
    pub any_height: Vec<String>,
    pub only_walked: Vec<String>,
    pub only_seen: Vec<String>,
}

/// The ring of map-edge tiles that cannot be entered (user, 18 Dec).
#[derive(Deserialize, Clone, Debug)]
pub struct Border {
    pub km: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Summit {
    pub min_prominence: f64,
    pub notable_prominence: f64,
    pub major_prominence: f64,
    pub max_dune: f64,
    pub cluster: f64,
    pub valley_drop: f64,
    pub wide_cluster: f64,
    pub wide_biomes: Vec<String>,
    pub wide_karst: f64,
    pub jungle_karst_cluster: f64,
    pub low_relief_biomes: Vec<String>,
    pub low_relief: f64,
    pub level_radius: f64,
    pub level_drop: f64,
    pub level_share: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Col {
    pub min_rise: f64,
    pub min_drop: f64,
    pub cluster: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Ridge {
    pub divide_area_km2: f64,
    pub side_dist: f64,
    pub side_drop: f64,
    pub grow: f64,
    pub prune_rise: f64,
    pub min_length: f64,
    pub near_node: f64,
    pub notch_drop: f64,
    pub walk_slope: f64,
    pub plain_area_km2: f64,
    pub biome_factor: BTreeMap<String, f64>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Cliff {
    pub slope: f64,
    pub slope_high: f64,
    pub cap_slope: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Wall {
    pub join: f64,
    pub min_height: f64,
    pub steep_min: f64,
    pub easy_foot_slope: f64,
    pub lesser_steep_min: f64,
    pub lesser_foot_slope: f64,
    pub lesser_max_height: f64,
    pub max_height: f64,
    pub tall: Vec<(f64, f64)>,
    pub turn_deg: f64,
    pub height_ratio: f64,
    pub km_per_way: f64,
    pub cap: f64,
    pub cap_per_km_height: f64,
    pub crag_ways: [usize; 2],
    pub crag_min_lines: usize,
    pub crag_share: f64,
    pub crag_spacing: f64,
    pub long_from: f64,
    pub face_route_reach: f64,
    pub rock_weight: BTreeMap<String, f64>,
    pub round_easy: f64,
    pub round_long: f64,
    pub round_easy_weight: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Rapid {
    pub min_width: f64,
    pub min_flow: f64,
    pub window: f64,
    pub grades: [f64; 4],
    pub min_length: f64,
    pub torrent_slope: f64,
    pub join: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Lake {
    pub min_area: f64,
    pub island_min_area: f64,
    pub island_min_width: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Fall {
    pub min_height: f64,
    pub min_flow: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Records {
    pub sea_gap: f64,
}

/// Caves, springs, lava tubes and shelters (slice 2; PL3, PL4a, WS2).
#[derive(Deserialize, Clone, Debug)]
pub struct Cave {
    pub per_km2: f64,
    pub min_hand: f64,
    pub min_gap: f64,
    pub river_area_km2: f64,
    pub sink_min_drop: f64,
    pub reach_km: f64,
    pub reach_ease_km: f64,
    pub shaft_min_drop: f64,
    pub join_drop: f64,
    pub join_share: f64,
    pub blind_km: f64,
    pub blind_share: f64,
    pub spring_enter: f64,
    pub extent_m: f64,
    pub extent_spread: f64,
    pub extent_depth: [f64; 2],
    pub rare_extent: f64,
    pub floor_drop: f64,
    pub max_floors: f64,
    pub floor_gain: f64,
    pub way_span: f64,
    pub max_ways: f64,
    pub way_gain: f64,
    pub maze_share: f64,
    pub maze_factor: f64,
    pub maze_spread: f64,
    pub maze_max: f64,
    pub maze_spread_m: f64,
    pub tortuosity: [f64; 2],
    pub link_share: f64,
    pub mix_ref: [f64; 3],
    pub mix_power: f64,
    pub mix_spread: f64,
    pub depth_scale: f64,
    pub rare_rock: [f64; 3],
    pub shelter_biomes: Vec<String>,
    pub tube_slope: [f64; 2],
    pub tube_km: f64,
    pub tube_spread: f64,
    pub skylight_m: [f64; 2],
}

/// Canyons and gorges (slice 2; PL5, CN2, CN9).
#[derive(Deserialize, Clone, Debug)]
pub struct Canyon {
    pub bank_m: f64,
    pub top_m: f64,
    pub min_wall: f64,
    pub min_length: f64,
    pub join: f64,
    pub open_max: f64,
    pub merge_gap: f64,
    pub step_slope: f64,
    pub step_min: f64,
    pub step_max: f64,
    pub max_bed_slope: f64,
    pub drop_grades: [f64; 5],
    pub strong_width: f64,
    pub downclimb_m: f64,
    pub commit_km: f64,
    pub wash_width: f64,
    pub dry_biomes: Vec<String>,
    pub gorge_reach_m: f64,
    pub gorge_top_m: f64,
    pub gorge_wall: f64,
    pub gorge_min_length: f64,
    pub gorge_cut: f64,
    pub gorge_rise: f64,
    pub gorge_slope: f64,
}

/// Glaciers, places of their own (user: they are played).
#[derive(Deserialize, Clone, Debug)]
pub struct Glacier {
    pub min_area_ha: f64,
    pub snout_join_m: f64,
    pub merge_below_ha: f64,
}

/// Geothermal spots (slice 3; GT1, GT2, PL6).
#[derive(Deserialize, Clone, Debug)]
pub struct Geothermal {
    pub active_spots: [f64; 2],
    pub dormant_spots: [f64; 2],
    pub ref_radius_km: f64,
    pub extinct_share: f64,
    pub reach_r: f64,
    pub class_dist: [f64; 3],
    pub acid_share: f64,
    pub dormant_shift: u8,
    pub dormant_max_class: u8,
    pub basin_search_r: f64,
    pub fault_front_km: f64,
    pub fault_min_width: f64,
    pub fault_share: f64,
    pub fault_hot_share: f64,
    pub rift_factor: f64,
    pub fault_world_none: f64,
    pub fault_world_factor: [f64; 2],
    pub big_share: f64,
    pub huge_world_share: f64,
    pub huge_search_m: f64,
    pub huge_ring_m: f64,
    pub huge_ring_rise_m: f64,
    pub huge_min_flat: f64,
    pub floor_search_m: f64,
    pub ice_edge_m: f64,
    pub min_gap_m: f64,
    pub size_m: [[f64; 2]; 4],
    pub small_share: [f64; 5],
    pub fill: [f64; 4],
    pub patch_m: [f64; 2],
    pub wide_rise_m: [f64; 2],
    pub flat_slope: f64,
    pub patch_slope: [f64; 2],
    pub floor_rise_m: [f64; 5],
    pub compact: f64,
    pub temp: [[f64; 2]; 5],
    pub pools_per_ha: f64,
    pub mud_per_ha: f64,
    pub fumaroles_per_ha: f64,
    pub geysers_max: usize,
    pub warm_min_width: f64,
    pub warm_until: f64,
    pub cool_per_km: f64,
}

/// The rules built into the program.
pub fn load() -> Result<Rules, String> {
    serde_json::from_str(include_str!("../../../data/game/sites/land_index.json"))
        .map_err(|e| format!("data/game/sites/land_index.json: {e}"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn rules_load() {
        let r = super::load().unwrap();
        assert!(r.summit.min_prominence > 0.0);
        assert!(r.rapid.grades.windows(2).all(|w| w[0] < w[1]));
    }
}
