//! The Atlas landscape biomes, read from the game data (data/game/world/atlas_biomes.json,
//! made by tools/data/export.py from data/source/world/atlas_biomes.csv).

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct Biome {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub t_min: f64,
    pub t_max: f64,
    pub p_min: f64,
    pub p_max: f64,
    pub patch_min: f64,
    pub patch_max: f64,
    /// Relief biomes: the height (km) a world's relief must reach for them to exist.
    pub rise: Option<f64>,
    pub map_colour: String,
    /// 20 m ground texture (user, 4 Dec): share of the land with no noise, balanced and
    /// slope-weighted (percent), and the bump height peak to trough on steep ground (m).
    pub texture_none: f64,
    pub texture_balanced: f64,
    pub texture_slope: f64,
    pub texture_max: f64,
}

impl Biome {
    /// Rain range on a log scale (log10 of mm), as the Atlas compares it.
    pub fn lp(&self) -> (f64, f64) {
        (libm::log10(self.p_min), libm::log10(self.p_max))
    }
    /// Middle of the temperature range.
    pub fn tc(&self) -> f64 {
        (self.t_min + self.t_max) / 2.0
    }
    /// Middle of the log rain range.
    pub fn pc(&self) -> f64 {
        let (a, b) = self.lp();
        (a + b) / 2.0
    }
    /// The map colour as (r, g, b).
    pub fn rgb(&self) -> [u8; 3] {
        let h = self.map_colour.trim_start_matches('#');
        let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
        [c(0), c(2), c(4)]
    }
}

/// Reads the biome table from its JSON file.
pub fn load(path: &std::path::Path) -> Result<Vec<Biome>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The table at its place in the repository, for tests and tools run from the workspace.
pub fn load_default() -> Result<Vec<Biome>, String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    load(&root.join("data/game/world/atlas_biomes.json"))
}
