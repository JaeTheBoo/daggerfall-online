//! Where the map and compass mark the player's other boats (`src/ui/boatMarks.js`): a boat in the scene where it
//! floats, else the middle of its map pixel, with a live body kept if it is still within its pixel's slack.

use serde_json::Value;

use crate::js::{int_v, num_v};

pub const BOAT_MARK_NEAR_M: f64 = 12.0;
pub const BOAT_PIXEL_SLACK_M: f64 = 120.0;

/// `boatMarkAt(boat, world, terrainSize)`: the boat's [x, z], None where it has neither a live body nor a whole
/// map pixel. `translate` is the world's `pixelTranslation(X, Y)` ([x, y, z] of the pixel's corner). The boat is the
/// JS record: `GameObject { position, activeSelf }`, `inside`, `MapPixel { X, Y }`.
pub fn boat_mark_at(boat: &Value, translate: &dyn Fn(f64, f64) -> [f64; 3], terrain_size: f64) -> Option<[f64; 2]> {
    let go = boat.get("GameObject");
    let p = go.and_then(|g| g.get("position"));
    let at = |i: usize| p.and_then(|p| num_v(p.get(i)));
    let pos = match (at(0), at(2)) {
        (Some(x), Some(z)) if x.is_finite() && z.is_finite() => Some((x, z)),
        _ => None,
    };
    let inside = crate::js::truthy(boat.get("inside"));
    if crate::js::truthy(go.and_then(|g| g.get("activeSelf"))) && !inside {
        return pos.map(|(x, z)| [x, z]);
    }
    let px = boat.get("MapPixel");
    let (Some(x), Some(y)) = (int_v(px.and_then(|m| m.get("X"))), int_v(px.and_then(|m| m.get("Y")))) else {
        return None;
    };
    let t = translate(x, y);
    let (x0, z0) = (t[0], t[2]);
    if let Some((bx, bz)) = pos {
        let s = BOAT_PIXEL_SLACK_M;
        if !inside && bx >= x0 - s && bx <= x0 + terrain_size + s && bz >= z0 - s && bz <= z0 + terrain_size + s {
            return Some([bx, bz]);
        }
    }
    Some([x0 + terrain_size / 2.0, z0 + terrain_size / 2.0])
}

/// `boatCompassPoints(boats, current, feet, world, terrainSize)`: every other boat's mark at least 12 m from the
/// player's feet, None where none. `current` is the index of the boat the player is on, if any.
pub fn boat_compass_points(
    boats: &[Value],
    current: Option<usize>,
    feet: Option<[f64; 3]>,
    translate: &dyn Fn(f64, f64) -> [f64; 3],
    terrain_size: f64,
) -> Option<Vec<[f64; 2]>> {
    let feet = feet?;
    let pts: Vec<[f64; 2]> = boats
        .iter()
        .enumerate()
        .filter(|(i, b)| Some(*i) != current && crate::js::truthy(Some(b)))
        .filter_map(|(_, b)| boat_mark_at(b, translate, terrain_size))
        // a NaN distance is kept: the JS skips a boat only when it is under 12 m
        .filter(|p| {
            let d = crate::js::jsmath::hypot2(p[0] - feet[0], p[1] - feet[2]);
            d.is_nan() || d >= BOAT_MARK_NEAR_M
        })
        .collect();
    (!pts.is_empty()).then_some(pts)
}
