//! `src/systems/caravanRoom.js`: the caravan's room - its saved anchor, the turn between the room and the wagon, and
//! the scene data turned with it. The room's block for the scene renderer is the second track's (dfo-scene).

use serde_json::{json, Map, Value};

use crate::js::jsmath;

pub const CARAVAN_BLOCK: &str = "CARAVAN [WAGONS2]";
pub const CARAVAN_ROOM_MODEL_ID: f64 = -38181.0;
/// The stands' natives and the turn they keep to.
pub const CARAVAN_STANDS_NATIVES: f64 = 80.0;
pub const CARAVAN_STANDS_TURN: f64 = 15.0;
pub const CARAVAN_LANTERN_FLAT: [f64; 2] = [210.0, 22.0];
pub const CARAVAN_SCENE_NAME: &str = "Caravan [WAGONS1]";
pub const CARAVAN_BUILDING_KEY: f64 = -2_000_000_001.0;

/// `CARAVAN_TEXT`.
pub mod text {
    pub const ENTER: &str = "Step inside";
    pub const EXIT: &str = "Step outside";
    pub const WHERE: &str = "Your caravan";
    pub const UNAVAILABLE: &str = "Your caravan is unavailable here.";
    pub const NOT_HERE: &str = "Your caravan is not here.";
    pub const OUTSIDE: &str = "You stand outside the caravan.";
}

/// `turnGap(a, b)`: the angle between two headings, 0..180.
pub fn turn_gap(a: f64, b: f64) -> f64 {
    ((((a - b) % 360.0) + 540.0) % 360.0 - 180.0).abs()
}

fn vec3(v: Option<&Value>) -> Option<[f64; 3]> {
    let a = v?.as_array().filter(|a| a.len() == 3)?;
    let mut out = [0.0; 3];
    for (o, x) in out.iter_mut().zip(a) {
        *o = x.as_f64().filter(|n| n.is_finite() && n.abs() <= 1e9)?;
    }
    Some(out)
}
fn angle(v: Option<&Value>) -> Option<f64> {
    v?.as_f64().filter(|n| n.is_finite() && n.abs() <= 1e9)
}

/// The caravan room's saved anchor.
#[derive(Debug, Clone, PartialEq)]
pub struct CaravanRoom {
    pub origin: [f64; 3],
    pub turn: f64,
    pub step: [f64; 3],
    pub yaw: f64,
}

/// `readCaravanRoom(v)`: a version 1 or 2 anchor (version 1 had no turn).
pub fn read_caravan_room(v: &Value) -> Option<CaravanRoom> {
    let ver = v.get("v").and_then(Value::as_f64)?;
    if !(ver == 1.0 || ver == 2.0) || v.get("kind").and_then(Value::as_str) != Some("caravan") {
        return None;
    }
    let (origin, step, yaw) = (vec3(v.get("origin"))?, vec3(v.get("step"))?, angle(v.get("yaw"))?);
    let turn = if ver == 2.0 { angle(v.get("turn"))? } else { 0.0 };
    Some(CaravanRoom { origin, turn, step, yaw })
}

impl CaravanRoom {
    /// The anchor as the save keeps it.
    pub fn to_value(&self) -> Value {
        json!({ "v": 2, "kind": "caravan", "origin": self.origin, "turn": self.turn, "step": self.step, "yaw": self.yaw })
    }
}

/// `isCaravanRoom(room)`.
pub fn is_caravan_room(room: &Value) -> bool {
    room.get("kind").and_then(Value::as_str) == Some("caravan")
}

/// `roomToSaved(p, turn)`: a point in the room's frame turned into the saved frame.
pub fn room_to_saved(p: [f64; 3], turn: f64) -> [f64; 3] {
    let a = (-turn * std::f64::consts::PI) / 180.0;
    let (c, s) = (jsmath::cos(a), jsmath::sin(a));
    [c * p[0] + s * p[2], p[1], -s * p[0] + c * p[2]]
}

/// `savedToRoom(p, turn)`.
pub fn saved_to_room(p: [f64; 3], turn: f64) -> [f64; 3] {
    room_to_saved(p, -turn)
}

fn wrap_yaw(d: f64) -> f64 {
    let w = ((d % 360.0) + 360.0) % 360.0;
    if w > 180.0 {
        w - 360.0
    } else {
        w
    }
}

fn p3(v: Option<&Value>, turn: f64) -> Option<Value> {
    let a = v?.as_array().filter(|a| a.len() == 3)?;
    let mut p = [0.0; 3];
    for (o, x) in p.iter_mut().zip(a) {
        *o = x.as_f64()?;
    }
    Some(json!(room_to_saved(p, turn).map(crate::js::jnum)))
}

/// Each object in a list, turned by `f`.
fn list(v: Option<&Value>, f: impl Fn(&Map<String, Value>) -> Value) -> Option<Value> {
    let v = v?;
    Some(match v.as_array() {
        Some(a) => Value::Array(a.iter().map(|d| d.as_object().map_or_else(|| d.clone(), &f)).collect()),
        None => v.clone(),
    })
}

/// `turnCaravanScene(data, turn)`: the room's piles, torches and decor turned into the saved frame.
pub fn turn_caravan_scene(data: &Value, turn: f64) -> Value {
    let Some(o) = data.as_object() else { return data.clone() };
    if turn == 0.0 || turn.is_nan() {
        return data.clone();
    }
    // a key the JS sets to `undefined` is no key in the JSON
    let with = |d: &Map<String, Value>, k: &str| {
        let mut m = d.clone();
        if let Some(v) = d.get(k) {
            m.insert(k.into(), p3(Some(v), turn).unwrap_or_else(|| v.clone()));
        }
        m
    };
    let mut out = o.clone();
    let mut put = |k: &str, v: Option<Value>| {
        if let Some(v) = v {
            out.insert(k.into(), v);
        }
    };
    put("droppedPiles", list(o.get("droppedPiles"), |d| Value::Object(with(d, "pos"))));
    put("droppedTorches", list(o.get("droppedTorches"), |d| Value::Object(with(d, "position"))));
    put(
        "decor",
        list(o.get("decor"), |d| {
            let mut m = with(d, "pos");
            if let Some(rot) = d.get("rot").and_then(Value::as_array) {
                if let Some(r0) = rot.first().and_then(Value::as_f64).filter(|x| x.is_finite()) {
                    let mut r = vec![crate::js::jnum(wrap_yaw(r0 - turn))];
                    r.extend(rot[1..].iter().cloned());
                    m.insert("rot".into(), Value::Array(r));
                }
            }
            Value::Object(m)
        }),
    );
    Value::Object(out)
}
