//! `src/systems/decor/decorInteriorDoors.js`'s pure part: a room's swing door's saved name, read back, and which doors
//! may be taken out. The draws and colliders it drops are the host's.

use serde_json::Value;

use super::val::{get, is_num, safe_num, str_to_number, truthy};

pub const INTERIOR_DOOR_PREFIX: &str = "intdoor:";

/// `interiorDoorKey(index)`.
pub fn interior_door_key(index: f64) -> String {
    format!("{INTERIOR_DOOR_PREFIX}{}", super::val::num_str(index))
}
/// `interiorDoorIndex(key)`: the record index a saved name is (0 to 499), or None.
pub fn interior_door_index(key: Option<&Value>) -> Option<f64> {
    let rest = key?.as_str()?.strip_prefix(INTERIOR_DOOR_PREFIX)?;
    let n = str_to_number(rest);
    (safe_num(n) && (0.0..500.0).contains(&n)).then_some(n)
}
/// `interiorDoorKeys(list)`: the room-door names in `list`, once each, in order (a string lists its characters).
pub fn interior_door_keys(list: Option<&Value>) -> Vec<String> {
    let items: Vec<Value> = match list {
        Some(Value::Array(a)) => a.clone(),
        Some(Value::String(s)) => s.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => Vec::new(),
    };
    let mut seen: Vec<f64> = Vec::new();
    let mut out = Vec::new();
    for k in &items {
        let Some(i) = interior_door_index(Some(k)) else { continue };
        if seen.contains(&i) {
            continue;
        }
        seen.push(i);
        out.push(interior_door_key(i));
    }
    out
}
/// `x ?? d === want` for a numeric field.
fn field_is(o: Option<&Value>, k: &str, d: f64, want: f64) -> bool {
    match get(o, k) {
        None | Some(Value::Null) => d == want,
        v => is_num(v, want),
    }
}
/// `isRemovableInteriorDoor(object)`: a swing door with no record of its own (no quest, teleport or sealed door).
pub fn is_removable_interior_door(object: Option<&Value>) -> bool {
    truthy(object)
        && super::val::is_str(get(object, "kind"), "door")
        && !truthy(get(object, "special"))
        && !truthy(get(object, "sealed"))
        && field_is(object, "actionFlag", 0.0, 0.0)
        && field_is(object, "loadID", 0.0, 0.0)
        && field_is(object, "triggerFlag", 0.0, 0.0)
        && field_is(object, "nextKey", -1.0, -1.0)
        && get(object, "key").and_then(Value::as_str).is_some_and(|k| k.starts_with("door:"))
}
