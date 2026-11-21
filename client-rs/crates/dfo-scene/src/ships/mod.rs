//! The port's ships, native: the mesh bench (`src/world/ships/galleonMesh.js`) and the parts the galleon and the
//! carrack build on it alone. `tests/ships.rs` holds each to the JS's builder (conformance/assets/ships.mjs), vertex
//! for vertex.

// The JS's own literals and comparisons, kept to the digit.
#![allow(clippy::approx_constant)]
// `!(l > eps)`: a NaN length is no area, as the JS's own test reads.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod bench;
pub mod carrack;
pub mod carrack_art;
pub mod carrack_rig;
pub mod figurehead;
pub mod figurehead_art;
pub mod galleon;
pub mod galleon_art;
pub mod large_boat_art;
pub mod large_boat_model;
pub mod large_boat_rig;
pub mod rig;
pub mod ship_livery_art;
