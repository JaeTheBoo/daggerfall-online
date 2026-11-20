//! `src/systems/compassWords.js`: the eight compass ways in the scene's frame (+x east, +z north).

use crate::js::{jsmath, round};

/// The eight ways, clockwise from north.
pub const COMPASS_WORDS: [&str; 8] =
    ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"];

/// `sceneCompassWord(dx, dz)`: the way from one place to another; None where the JS reads `undefined` (a NaN).
pub fn scene_compass_word(dx: f64, dz: f64) -> Option<&'static str> {
    let i = ((round(jsmath::atan2(dx, dz) * 180.0 / std::f64::consts::PI / 45.0) % 8.0) + 8.0) % 8.0;
    if i.is_finite() {
        COMPASS_WORDS.get(i as usize).copied()
    } else {
        None
    }
}
