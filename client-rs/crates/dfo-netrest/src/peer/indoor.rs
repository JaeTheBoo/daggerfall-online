//! `src/net/peer/indoorFloor.js`: a pose indoors carries its room's floor (`fy`), so a reader draws the peer as high
//! over its own room as the sender stood over theirs.

use serde_json::Value;

use super::util::{finite, get, jnum, num};
use crate::js::round;

/// src/net/peer/indoorFloor.js `indoorFloorOf`: the room's origin height in the wire's frame, or None outdoors. `parent_y` is the
/// height of the interior's parent origin (`ctx.parentPt(0, 0, 0)[1]`), None with no room or no such point.
pub fn indoor_floor_of(parent_y: Option<f64>, comp: f64) -> Option<f64> {
    parent_y.filter(|y| y.is_finite()).map(|y| y - comp)
}

/// src/net/peer/indoorFloor.js `withIndoorFloor`: the `fy` the pose carries (the floor to the centimetre), or None to leave the
/// pose as it is outdoors.
pub fn with_indoor_floor(parent_y: Option<f64>, comp: f64) -> Option<f64> {
    indoor_floor_of(parent_y, comp).map(|f| round(f * 100.0) / 100.0)
}

/// src/net/peer/indoorFloor.js `keepIndoorFloor`: a body's mark `o` with the pose's `fy` added when the pose said a finite one.
pub fn keep_indoor_floor(o: &Value, pose: Option<&Value>) -> Value {
    match (finite(get(pose, "fy")), o) {
        (Some(fy), Value::Object(m)) => {
            let mut m = m.clone();
            m.insert("fy".into(), jnum(fy));
            Value::Object(m)
        }
        (Some(fy), _) => serde_json::json!({ "fy": jnum(fy) }),
        (None, _) => o.clone(),
    }
}

/// src/net/peer/indoorFloor.js `indoorSceneY`: a peer pose's height in this scene - over this room's floor as far as over the
/// sender's where both say one, else the wire's height shed of the floating origin. `p.y` is read as JS adds it.
pub fn indoor_scene_y(p: Option<&Value>, parent_y: Option<f64>, comp: f64) -> f64 {
    let y = num(get(p, "y")); // a string `y` would concatenate in the JS; poses carry numbers
    match (finite(get(p, "fy")), indoor_floor_of(parent_y, comp)) {
        (Some(fy), Some(f)) => y - fy + f + comp,
        _ => y + comp,
    }
}
