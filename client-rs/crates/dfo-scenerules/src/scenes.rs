//! The rules of `src/scenes`: one module per source folder.
// `!(x > 0.0)` is the JS's own test: it holds for NaN as the JS's does.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod deep_water;
pub mod delve;
pub mod elite_gates;
pub mod gate;
pub mod ketch;
pub mod living_world;
pub mod naval;
pub mod quest;
pub mod starfall;
pub mod super_dungeon;
pub mod top;
