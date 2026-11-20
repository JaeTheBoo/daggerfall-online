//! The rules of `src/scenes/deepWater/*.js` the client predicts: a point's distance past a tile's edge and the
//! swimmer held above the seafloor (or the shore's ground). The deep's spawns are dfo-worldrules `underwater`.

use dfo_sea::wire::{am_group_roll_owner, PeerFeet};

use crate::js::jsmath;

/// src/scenes/deepWater/deepWatersEncounters.js `POPULATE_RADIUS`: the mod's populate radius.
pub const POPULATE_RADIUS: f64 = 200.0;
/// src/scenes/deepWater/deepWatersHost.js `DEEP_SHARE_RADIUS`: players this near each other stand one deep.
pub const DEEP_SHARE_RADIUS: f64 = POPULATE_RADIUS;
/// `DEEP_SHARE_HYSTERESIS`: one not standing the deep takes it only once every lower id is this many radii off.
pub const DEEP_SHARE_HYSTERESIS: f64 = 1.25;

/// src/scenes/deepWater/deepWatersHost.js `standsTheDeep`: whether this player stands the sea's creatures for the players near it - the
/// lowest id among them, held while `standing` until a lower id comes within the radius.
///
/// CLIENT-DECIDES (src/scenes/deepWater/deepWatersHost.js:141): the elected client spawns the deep's foes for everyone near. The server
/// needs the players' places to elect, or to spawn the deep itself.
pub fn stands_the_deep(my_id: Option<&str>, my_feet: Option<[f64; 3]>, peers: &[PeerFeet], standing: bool) -> bool {
    let r = if standing { DEEP_SHARE_RADIUS } else { DEEP_SHARE_RADIUS * DEEP_SHARE_HYSTERESIS };
    am_group_roll_owner(my_id, my_feet, peers, r)
}

/// src/scenes/deepWater/deepWatersHost.js `deepWatersEnemySettingsNear`: the spawner's live cap `max_live` less the live deep foes other
/// players stand within the share radius.
pub fn deep_max_live_near(max_live: f64, others_near: f64) -> f64 {
    if others_near > 0.0 {
        crate::js::max(0.0, max_live - others_near)
    } else {
        max_live
    }
}

/// src/scenes/deepWater/deepWatersEncounters.js `nearestEdgeDistanceSq`: the squared distance from `p` (x, z read) to the square at
/// (`origin_x`, `origin_z`) of side `size`; 0 inside.
pub fn nearest_edge_distance_sq(p: [f64; 3], origin_x: f64, origin_z: f64, size: f64) -> f64 {
    let dx = jsmath::max(jsmath::max(origin_x - p[0], 0.0), p[0] - (origin_x + size));
    let dz = jsmath::max(jsmath::max(origin_z - p[2], 0.0), p[2] - (origin_z + size));
    dx * dx + dz * dz
}

/// `SEAFLOOR_CLEARANCE` / `MAX_TERRAIN_CLAMP_CORRECTION` (src/scenes/deepWater/deepWatersSwimMove.js, the stroke's own): how far above the
/// floor a swimmer's middle keeps, and the most a shore's ground lifts him in one step.
pub const SEAFLOOR_CLEARANCE: f64 = 0.18;
pub const MAX_TERRAIN_CLAMP_CORRECTION: f64 = 2.5;

/// src/scenes/deepWater/deepWatersSwimMove.js `clampAboveSeafloor`: the swimmer's feet height `y` (body `height`) held above the seafloor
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
