//! The port's own makers, native: the capitals' painted pictures and procedural meshes, the Imperial City's blocks
//! and fabric, a walled town's wall. Each module names the JS it ports; `tests/makers.rs` holds each to the JS's bake
//! (conformance/assets/placesown.mjs), texel for texel and vertex for vertex.

// The JS's own literals and comparisons, kept to the digit: 6.283 is not TAU, and `x >= w + 1` reads as the JS's.
#![allow(clippy::approx_constant, clippy::int_plus_one)]

pub mod alinor;
pub mod capital_blocks;
pub mod chest;
pub mod coffer_art;
pub mod fabric;
pub mod fabric_models;
pub mod falinesti;
pub mod helstrom;
pub mod imperial;
pub mod imperial_backyards;
pub mod imperial_blocks;
pub mod imperial_city;
pub mod imperial_homes;
pub mod imperial_windows;
pub mod imperial_yards;
pub mod js;
pub mod meshkit;
pub mod mournhold;
pub mod paint;
pub mod perlin;
pub mod pixel_kit;
pub mod sewers;
pub mod shapes;
pub mod solitude;
pub mod torval;
pub mod town_fabric;
pub mod town_pictures;
pub mod town_plan;
pub mod townwall;
pub mod trees;
pub(crate) mod trig;
pub mod window_rooms;

use meshkit::{landmark, Model};

/// A capital landmark's model as the model door serves it (installCapitals: northward, at vanilla's texel density),
/// or None where no native maker answers the id yet.
pub fn capital_model(id: u32) -> Option<Model> {
    let mb = mournhold::build(id)
        .or_else(|| solitude::build(id))
        .or_else(|| falinesti::build(id))
        .or_else(|| helstrom::build(id))
        .or_else(|| alinor::build(id))
        .or_else(|| torval::build(id))
        .or_else(|| imperial::whole(id))?;
    Some(landmark(&mb))
}

/// Any own model a native maker answers: a capital landmark whole, or an Imperial City landmark's part.
pub fn own_model(id: u32) -> Option<Model> {
    capital_model(id).or_else(|| imperial::part_model(id)).or_else(|| fabric_models::model(id))
}

/// Any own block a native maker answers by its name alone, or None.
pub fn own_block(name: &str) -> Option<dfo_assets::blocks::RmbBlock> {
    let open = crate::outline::TOWN_OUTLINE_BLOCK;
    capital_blocks::capital_block(name)
        .or_else(|| imperial_blocks::imperial_block(name))
        .or_else(|| (name == open).then(|| townwall::open_block(open)))
}
