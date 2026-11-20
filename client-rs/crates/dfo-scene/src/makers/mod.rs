//! The port's own makers, native: the capitals' painted pictures and procedural meshes, the Imperial City's blocks
//! and fabric, a walled town's wall. Each module names the JS it ports; `tests/makers.rs` holds each to the JS's bake
//! (conformance/assets/placesown.mjs), texel for texel and vertex for vertex.

// The JS's own literals and comparisons, kept to the digit: 6.283 is not TAU, and `x >= w + 1` reads as the JS's.
#![allow(clippy::approx_constant, clippy::int_plus_one)]

pub mod js;
pub mod meshkit;
pub mod mournhold;
pub mod paint;
pub mod shapes;
pub mod trees;

use meshkit::{landmark, Model};

/// A capital landmark's model as the model door serves it (installCapitals: northward, at vanilla's texel density),
/// or None where no native maker answers the id yet.
pub fn capital_model(id: u32) -> Option<Model> {
    let mb = mournhold::build(id)?;
    Some(landmark(&mb))
}
