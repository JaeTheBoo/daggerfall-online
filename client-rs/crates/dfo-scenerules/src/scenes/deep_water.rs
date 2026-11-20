//! The rules of `src/scenes/deepWater/*.js` the client predicts: a point's distance past a tile's edge and the
//! swimmer held above the seafloor (or the shore's ground). The deep's spawns are dfo-worldrules `underwater`.

use crate::js::jsmath;

/// deepWatersEncounters.js `nearestEdgeDistanceSq`: the squared distance from `p` (x, z read) to the square at
/// (`origin_x`, `origin_z`) of side `size`; 0 inside.
pub fn nearest_edge_distance_sq(p: [f64; 3], origin_x: f64, origin_z: f64, size: f64) -> f64 {
    let dx = jsmath::max(jsmath::max(origin_x - p[0], 0.0), p[0] - (origin_x + size));
    let dz = jsmath::max(jsmath::max(origin_z - p[2], 0.0), p[2] - (origin_z + size));
    dx * dx + dz * dz
}

/// `SEAFLOOR_CLEARANCE` / `MAX_TERRAIN_CLAMP_CORRECTION` (deepWatersSwimMove.js, the stroke's own): how far above the
/// floor a swimmer's middle keeps, and the most a shore's ground lifts him in one step.
pub const SEAFLOOR_CLEARANCE: f64 = 0.18;
pub const MAX_TERRAIN_CLAMP_CORRECTION: f64 = 2.5;

/// deepWatersSwimMove.js `clampAboveSeafloor`: the swimmer's feet height `y` (body `height`) held above the seafloor
/// (`seafloor`, where the deep has one) or, without one, above the shore's ground (`ground`) when the lift is small.
pub fn clamp_above_seafloor(y: f64, height: f64, seafloor: Option<f64>, ground: Option<f64>) -> f64 {
    let centre = y + height / 2.0;
    if let Some(floor) = seafloor {
        let min = floor + SEAFLOOR_CLEARANCE;
        return if centre < min { min - height / 2.0 } else { y };
    }
    let Some(ground) = ground else { return y };
    let min = ground + SEAFLOOR_CLEARANCE;
    if !(centre >= min) && !(min - centre > MAX_TERRAIN_CLAMP_CORRECTION) {
        min - height / 2.0
    } else {
        y
    }
}
