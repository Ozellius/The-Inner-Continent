//! World generation (M1). Step 1, the world sheet, is a port of the Biome Atlas prototype.
//! Rules: .claude/rules/worldgen.md. Parity with the prototype: tools/parity/.

// The Atlas writes 6.28, 6.2832 and 3.14 where TAU or PI would be expected. The port keeps
// its literals: the exact constants would change every world.
#![allow(clippy::approx_constant)]

pub mod badlands;
pub mod biomes;
pub mod coast;
pub mod cold;
pub mod cover;
pub mod detail;
pub mod dissect;
pub mod dry;
pub mod dump;
pub mod falls;
pub mod geology;
pub mod glacial;
pub mod global;
pub mod ground;
pub mod js;
pub mod karst;
pub mod landforms;
pub mod midmtn;
pub mod noise;
pub mod rivers;
pub mod rugged;
pub mod savanna;
pub mod scree;
pub mod stands;
pub mod tile;
pub mod tropical;
pub mod units;
pub mod v2;
pub mod valleys;
pub mod volcano;
pub mod wetlands;
pub mod world;

/// Version of the world generator. Part of every world code (GM3): any change to what the
/// generator makes raises it, and old versions stay available so old codes rebuild old worlds.
/// Version 1 is the Atlas v71 port.
pub const GENERATOR_VERSION: u32 = 3;
