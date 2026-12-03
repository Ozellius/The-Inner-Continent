//! Game core: simulation, world generation and server.
//!
//! M0 only holds the crate in place so CI can build and test it.
//! World generation arrives in M1 (see docs/design/build_roadmap.md).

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
