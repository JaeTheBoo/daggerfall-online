//! `src/world/ships/carrackModel.js`: the carrack's parts built on the bench alone (her guns' platforms and her rope
//! ladders), at her measurements. She wears the galleon's pictures under their numbers (`src/world/ships/carrackArt.js` TEX), in
//! her own archive. Her hull, houses and shutters come out of the Come Sail Away bake, which this does not read.

use super::bench::{box_, rope, BoxOpts, Geometry, MeshBench};
use super::galleon::{tex, tile};

/// CARRACK_ARCHIVE.
pub const CARRACK_ARCHIVE: u32 = 38141;

/// MEASURED: her measurements in the boat's frame (metres), the ones these parts read.
pub mod measured {
    pub const GUN_DECK_Y: f64 = 1.9576;
    pub const HULL_OUTER_X: f64 = 6.6951;
    pub const KNUCKLE_Y: f64 = 3.5587;
    pub const THROAT_X: f64 = 5.8417;
    pub const PORT_Z: [f64; 5] = [-9.2435, -5.6075, -1.3762, 2.6505, 6.8825];
    /// gangway: sillY, innerX, outerX.
    pub const GANGWAY_SILL_Y: f64 = 7.9378;
    pub const GANGWAY_INNER_X: f64 = 5.8085;
    pub const GANGWAY_OUTER_X: f64 = 6.0858;
}

/// PLATFORM_RISE: a gun platform's top over her gun deck.
const PLATFORM_RISE: f64 = 0.38;
/// GUN.platformY.
pub const GUN_PLATFORM_Y: f64 = measured::GUN_DECK_Y + PLATFORM_RISE;
/// PLATFORM: x0 (its inboard edge) and halfZ.
pub const PLATFORM_X0: f64 = 2.95;
pub const PLATFORM_HALF_Z: f64 = 0.85;
/// LADDER_Z: where her rope ladders hang along her.
pub const LADDER_Z: f64 = 0.35;

/// `platformGeometry`: a gun's platform on side `s` at station `z`, a planked step from her inner planking in.
pub fn platform_geometry(s: f64, z: f64) -> Option<Geometry> {
    let mut b = MeshBench::new(CARRACK_ARCHIVE);
    let (x0, x1, y0, y1) = (PLATFORM_X0, measured::THROAT_X - 0.01, measured::GUN_DECK_Y, GUN_PLATFORM_Y);
    let c = [(s * (x0 + x1)) / 2.0, (y0 + y1) / 2.0, z];
    let h = [(x1 - x0) / 2.0, (y1 - y0) / 2.0, PLATFORM_HALF_Z];
    box_(&mut b, tex::DECK, c, h, &BoxOpts { tile: tile::DECK, skip: &[0, 1, 4, 5], ..BoxOpts::default() });
    box_(&mut b, tex::TRIM, c, h, &BoxOpts { tile: tile::TRIM, skip: &[2, 3], ..BoxOpts::default() });
    b.finish()
}

/// `ropeLadderGeometry`: a rope ladder on side `s` from her entry port down her planking to her knuckle, plumb from
/// it to the water, and the rungs between.
pub fn rope_ladder_geometry(s: f64) -> Option<Geometry> {
    let mut b = MeshBench::new(CARRACK_ARCHIVE);
    let (sill, inner, outer) = (measured::GANGWAY_SILL_Y, measured::GANGWAY_INNER_X, measured::GANGWAY_OUTER_X);
    let (k, xk) = (measured::KNUCKLE_Y, measured::HULL_OUTER_X + 0.03);
    for dz in [-0.24, 0.24] {
        let z = LADDER_Z + dz;
        let path = [
            [s * (inner + 0.1), sill + 0.15, z],
            [s * (outer + 0.03), sill - 0.05, z],
            [s * xk, k, z],
            [s * xk, 0.05, z],
        ];
        rope(&mut b, tex::ROPE, &path, 0.03);
    }
    let x_at = |y: f64| {
        if y > k {
            outer + 0.03 + ((sill - 0.05 - y) / (sill - 0.05 - k)) * (xk - outer - 0.03)
        } else {
            xk
        }
    };
    let mut y = 0.35;
    while y < sill - 0.3 {
        let o = BoxOpts { tile: tile::TRIM, ..BoxOpts::default() };
        box_(&mut b, tex::TRIM, [s * (x_at(y) + 0.04), y, LADDER_Z], [0.03, 0.025, 0.25], &o);
        y += 0.34;
    }
    b.finish()
}
