//! The caravan's room on the interior host's door (src/scenes/caravanRoom.js), the rule half: where a wagon record has
//! its caravan parked, whether a room stands on it, a pose's turn, the descriptor a standing caravan is entered by, and
//! whether a saved room may come back. caravanStepOut reads the street's collider through enterExit.js openGroundNear
//! (not ported): NOT REACHED. The room's entry, its pictures and the access's doors are DRAWING and WIRING.

use dfo_motor::jsmath::{atan2, hypot2};
use dfo_scene::prefab::node::quat_rotate;
use dfo_sysa::caravan_room::{read_caravan_room, turn_gap, CaravanRoom, CARAVAN_STANDS_NATIVES, CARAVAN_STANDS_TURN};
use serde_json::{json, Value};

/// WAGON_MODE.Deployed (src/systems/horse/horseCartLaw.js).
pub const WAGON_MODE_DEPLOYED: f64 = 2.0;

fn finite(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite())
}

/// parkedCaravanAt: a Horse Cart and Cargo record's parked wagon `[WorldX, WorldZ, turn]` (natives; the turn none
/// where it has no heading), or none.
pub fn parked_caravan_at(st: &Value) -> Option<[Option<f64>; 3]> {
    if st.get("Mode").and_then(Value::as_f64) != Some(WAGON_MODE_DEPLOYED) {
        return None;
    }
    let (x, z) = (finite(&st["WorldX"])?, finite(&st["WorldZ"])?);
    let turn = match (finite(&st["HeadingX"]), finite(&st["HeadingZ"])) {
        (Some(hx), Some(hz)) if hx != 0.0 || hz != 0.0 => Some((atan2(hx, hz) * 180.0) / std::f64::consts::PI),
        _ => None,
    };
    Some([Some(x), Some(z), turn])
}

/// caravanStandsAt: whether a room stands on the caravan parked at `at` (`[x, z, turn?]`): where, and which way where
/// the turn is a number.
pub fn caravan_stands_at(room: Option<&CaravanRoom>, at: Option<&[f64]>) -> bool {
    let (Some(r), Some(at)) = (room, at) else { return false };
    let get = |i: usize| at.get(i).copied().unwrap_or(f64::NAN);
    hypot2(r.origin[0] - get(0), r.origin[2] - get(1)) <= CARAVAN_STANDS_NATIVES
        && (!get(2).is_finite() || turn_gap(r.turn, get(2)) <= CARAVAN_STANDS_TURN)
}

/// caravanTurnOf: a pose's heading, degrees.
pub fn caravan_turn_of(rotation: [f64; 4]) -> f64 {
    let f = quat_rotate(rotation, [0.0, 0.0, 1.0]);
    (atan2(f[0], f[2]) * 180.0) / std::f64::consts::PI
}

/// caravanDescriptorAt: the room a caravan standing at `position` turned `rotation` (scene frame) is entered by -
/// `step` the ground behind its door, `yaw` the way out, `to_native` the host's scene-to-world law.
pub fn caravan_descriptor_at(
    position: [f64; 3],
    rotation: [f64; 4],
    step: [f64; 3],
    yaw: &Value,
    to_native: impl Fn([f64; 3]) -> [f64; 3],
) -> Option<CaravanRoom> {
    read_caravan_room(&json!({ "v": 2, "kind": "caravan", "origin": to_native(position),
        "turn": caravan_turn_of(rotation), "step": to_native(step), "yaw": yaw }))
}

/// The access's canRestore: the interior host can take a room, the save's caravan is still owned, and (where the
/// parked place is asked, `at` Some) the room stands on it.
pub fn can_restore(saved: &Value, available: bool, owns: bool, at: Option<Option<&[f64]>>) -> bool {
    let room = read_caravan_room(saved);
    available && room.is_some() && owns && at.is_none_or(|a| caravan_stands_at(room.as_ref(), a))
}
