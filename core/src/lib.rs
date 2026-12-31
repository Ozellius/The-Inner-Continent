//! Game core: simulation, world generation and server.
//!
//! See docs/design/build_roadmap.md for the milestones.

pub mod atlas;
pub mod cairn;
pub mod crag;
pub mod drift;
pub mod ford;
pub mod game;
pub mod know;
pub mod land;
pub mod look;
pub mod make;
pub mod mapdraw;
pub mod names;
pub mod numbers;
pub mod paths;
pub mod play;
pub mod scenario;
pub mod see;
pub mod sites;
pub mod sky;
pub mod streams;
pub mod testmap;
pub mod voice;
pub mod walk;
pub mod worldgen;

/// Version of the core, taken from Cargo.toml.
pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_version_is_set() {
        assert!(!CORE_VERSION.is_empty());
    }
}
