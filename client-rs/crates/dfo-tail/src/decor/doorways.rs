//! `src/systems/decor/decorDoorways.js`'s pure part: which doorways are free, the one the eye looks at, a door fitted
//! to one, and its mark. The finder that casts rays over a room (`createDecorDoorways`) is the host's.

use dfo_motor::jsmath::{atan2, cos, hypot2, hypot3, max, min, sin};
use serde_json::Value;

use super::law::{DECOR_SCALE_MAX, DECOR_SCALE_MIN};
use super::val::{get, safe_int, truthy};

pub const DOORWAY_WIDTH_MIN: f64 = 0.6;
pub const DOORWAY_WIDTH_MAX: f64 = 2.4;
pub const DOORWAY_HEIGHT_MIN: f64 = 1.8;
pub const DOORWAY_HEIGHT_MAX: f64 = 4.0;
pub const DOORWAY_DEPTH_MAX: f64 = 1.2;
pub const DOORWAY_OPENS: f64 = 0.3;
pub const DOORWAY_STEP: f64 = 0.1;
pub const DOORWAY_WAIST: f64 = 1.0;
pub const DOORWAY_SAME: f64 = 0.5;
pub const DOORWAY_NEAR_DOOR: f64 = 1.5;
pub const DOORWAY_AIM: f64 = 1.2;
pub const DOORWAY_LINTEL_SIDE: f64 = 0.05;
pub const DOORWAY_RAYS_A_STEP: f64 = 400.0;
pub const DOOR_FIT_GAP: f64 = 0.02;
pub const DOOR_FILL_SLACK: f64 = 0.2;
pub const DOORWAY_MARK_HIGH: f64 = 2.4;
/// `src/world/interior/interiorLayout.js` DOOR_MODEL_BASE_ID and DOOR_MODEL_COUNT: the five doors DaggerfallInterior hangs.
pub const DOOR_MODEL_BASE_ID: f64 = 9000.0;
pub const DOOR_MODEL_COUNT: f64 = 5.0;

/// `isDoorModel(model)`.
pub fn is_door_model(model: Option<&Value>) -> bool {
    safe_int(model).is_some_and(|m| (DOOR_MODEL_BASE_ID..DOOR_MODEL_BASE_ID + DOOR_MODEL_COUNT).contains(&m))
}
/// `decorIsDoor(piece)`: a catalogue door, never one's own item.
pub fn decor_is_door(piece: Option<&Value>) -> bool {
    truthy(piece) && !truthy(get(piece, "item")) && is_door_model(get(piece, "model"))
}

/// A doorway the finder found: its floor between the jambs, the way through, its width and height.
#[derive(Debug, Clone, PartialEq)]
pub struct Doorway {
    pub center: [f64; 3],
    pub normal: [f64; 3],
    pub width: f64,
    pub height: f64,
}

/// `decorDoorwaysFree(doorways, doors)`: the doorways no door stands in (`doors` the points doors stand at; one with
/// fewer than three numbers is no point).
pub fn decor_doorways_free<'a>(doorways: &'a [Doorway], doors: &[Vec<f64>]) -> Vec<&'a Doorway> {
    let at: Vec<&Vec<f64>> = doors.iter().filter(|d| d.len() >= 3).collect();
    doorways
        .iter()
        .filter(|w| {
            !at.iter().any(|d| {
                hypot2(d[0] - w.center[0], d[2] - w.center[2]) < DOORWAY_NEAR_DOOR
                    && (d[1] - w.center[1]).abs() < DOORWAY_HEIGHT_MIN
            })
        })
        .collect()
}

/// `decorDoorwayAimed(doorways, eye, dir, reach, seen)`: the index of the doorway the eye looks at, or None. `seen(mid,
/// dist)` answers whether the eye sees that middle.
pub fn decor_doorway_aimed(
    doorways: &[Doorway],
    eye: [f64; 3],
    dir: [f64; 3],
    reach: f64,
    seen: Option<&dyn Fn([f64; 3], f64) -> bool>,
) -> Option<usize> {
    let mut best = None;
    let mut best_d = f64::INFINITY;
    for (i, w) in doorways.iter().enumerate() {
        let m = [w.center[0], w.center[1] + min(w.height, DOORWAY_MARK_HIGH) / 2.0, w.center[2]];
        let v = [m[0] - eye[0], m[1] - eye[1], m[2] - eye[2]];
        let t = v[0] * dir[0] + v[1] * dir[1] + v[2] * dir[2];
        if !(t > 0.0) || t > reach {
            continue;
        }
        let off = hypot3(v[0] - dir[0] * t, v[1] - dir[1] * t, v[2] - dir[2] * t);
        if off > max(DOORWAY_AIM, w.width / 2.0) || off >= best_d {
            continue;
        }
        if let Some(seen) = seen {
            if !seen(m, hypot3(v[0], v[1], v[2])) {
                continue;
            }
        }
        best_d = off;
        best = Some(i);
    }
    best
}

/// A door fitted to a doorway: the model's origin, its turn in degrees, its scale, and whether it closes the opening.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorFit {
    pub pos: [f64; 3],
    pub yaw: f64,
    pub scale: f64,
    pub fills: bool,
}
/// `decorDoorFit(doorway, box, flip)`: `bx` the model's local box `[x0, y0, z0, x1, y1, z1]`; None for one that is no
/// door's.
pub fn decor_door_fit(doorway: &Doorway, bx: &[f64], flip: bool) -> Option<DoorFit> {
    let &[x0, y0, z0, x1, y1, z1, ..] = bx else { return None };
    let (wx, wz, high) = (x1 - x0, z1 - z0, y1 - y0);
    if !(high > 0.0) || !(max(wx, wz) > 0.0) {
        return None;
    }
    let n = doorway.normal;
    let along_x = wx >= wz;
    let mut yaw = if along_x { atan2(n[0], n[2]) } else { atan2(-n[2], n[0]) };
    if flip {
        yaw += std::f64::consts::PI;
    }
    let wide = if along_x { wx } else { wz };
    let fit = min(doorway.width / wide, (doorway.height - DOOR_FIT_GAP) / high);
    let scale = min(DECOR_SCALE_MAX, max(DECOR_SCALE_MIN, fit));
    let mx = ((x0 + x1) / 2.0) * scale;
    let mz = ((z0 + z1) / 2.0) * scale;
    let c = cos(yaw);
    let s = sin(yaw);
    let mut deg = (yaw * 180.0) / std::f64::consts::PI;
    while deg > 180.0 {
        deg -= 360.0;
    }
    while deg <= -180.0 {
        deg += 360.0;
    }
    Some(DoorFit {
        pos: [
            doorway.center[0] - (c * mx + s * mz),
            doorway.center[1] - y0 * scale,
            doorway.center[2] - (-s * mx + c * mz),
        ],
        yaw: crate::js::round(deg * 10.0) / 10.0 + 0.0,
        scale,
        fills: doorway.width - wide * scale <= DOOR_FILL_SLACK,
    })
}

/// A doorway's mark: the quad that fills its opening.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorwayQuad {
    pub pos: [f64; 3],
    pub size: f64,
    pub stretch: f64,
    pub right: [f64; 3],
    pub up: [f64; 3],
}
/// `decorDoorwayQuad(w)`.
pub fn decor_doorway_quad(w: &Doorway) -> DoorwayQuad {
    let high = min(w.height, DOORWAY_MARK_HIGH);
    DoorwayQuad {
        pos: [w.center[0], w.center[1] + high / 2.0, w.center[2]],
        size: high,
        stretch: w.width / high,
        right: [w.normal[2], 0.0, w.normal[0]],
        up: [0.0, 1.0, 0.0],
    }
}
