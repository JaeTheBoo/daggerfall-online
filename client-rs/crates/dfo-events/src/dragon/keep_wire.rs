//! My tamed dragon on the wire (`src/net/dragon/dragonKeepWire.js`, client only): the record my frame carries of
//! where it waits or flies, a peer's record read through the door, and the change key a frame sends it on.

use serde_json::{json, Map, Value};

use super::keep::{DRAGON_COME_MS, DRAGON_LEAVE_MS, DRAGON_NAME_MAX};
use crate::js::round;
use crate::raid::util::utf16_len;

/// `src/net/wire.js POSE_BOUND` (WORLD_PIXEL_BOUND pixels of PIXEL_UNITS) and `POSE_Y_BOUND`.
pub const POSE_BOUND: f64 = 8192.0 * 32768.0;
pub const POSE_Y_BOUND: f64 = 1e5;

fn r2(v: f64) -> f64 {
    round(v * 100.0) / 100.0
}
fn r4(v: f64) -> f64 {
    round(v * 10000.0) / 10000.0
}

/// `src/net/wire.js sanitizeLabel(text, max)` with the filter: printable ASCII, spaces collapsed, trimmed, cut, and '' when
/// the name filter refuses it.
pub fn sanitize_label(text: &str, max: usize) -> String {
    let kept: String = text.chars().filter(|c| (' '..='~').contains(c)).collect();
    let collapsed = kept.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    let cut: String = collapsed.chars().take(max).collect();
    let s = cut.trim_matches(' ');
    if s.is_empty() || dfo_items::namefilter::check_name(s) != dfo_items::namefilter::NameVerdict::Ok {
        return String::new();
    }
    s.to_string()
}

/// `dragonNameOnWire`: the name as the wire carries it ('' where nothing printable is left or the filter refuses it).
pub fn dragon_name_on_wire(name: &Value) -> String {
    name.as_str().map_or_else(String::new, |n| sanitize_label(n, DRAGON_NAME_MAX))
}

/// What my keep shows: its spot (scene), facing, flight ('in', 'out' or none), the flight's age (ms), look and name.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub spot: Vec<f64>,
    pub yaw: f64,
    pub kind: Option<String>,
    pub age: f64,
    pub look: f64,
    pub name: String,
}

/// `dragonKeepWireRecord`: my word `{ p, yw, fl?, lk?, n? }`, or None; `to_wire` turns a scene point to the wire's.
pub fn dragon_keep_wire_record(shown: Option<&Shown>, to_wire: &dyn Fn([f64; 3]) -> [f64; 3]) -> Option<Value> {
    let s = shown?;
    if s.spot.len() != 3 || !s.spot.iter().all(|x| x.is_finite()) || !s.yaw.is_finite() {
        return None;
    }
    let p = to_wire([s.spot[0], s.spot[1], s.spot[2]]);
    let mut out = Map::new();
    out.insert("p".into(), json!([r2(p[0]), r2(p[1]), r2(p[2])]));
    out.insert("yw".into(), json!(r4(s.yaw)));
    let code = match s.kind.as_deref() {
        Some("in") => Some(1),
        Some("out") => Some(2),
        _ => None,
    };
    if let Some(code) = code {
        out.insert("fl".into(), json!([code, 0f64.max(round(s.age))]));
    }
    if s.look == 1.0 {
        out.insert("lk".into(), json!(1));
    }
    let n = sanitize_label(&s.name, DRAGON_NAME_MAX);
    if !n.is_empty() {
        out.insert("n".into(), json!(n));
    }
    Some(Value::Object(out))
}

/// `validDragonKeepRecord`: a peer's word through the door - `{ spot, yaw, kind, age, look, name }` - or None.
pub fn valid_dragon_keep_record(raw: &Value) -> Option<Value> {
    if !raw.is_object() {
        return None;
    }
    let p = raw.get("p")?.as_array().filter(|p| p.len() == 3)?;
    let p: Vec<f64> = p.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect();
    if !p.iter().all(|x| x.is_finite()) {
        return None;
    }
    if p[0].abs() > POSE_BOUND || p[2].abs() > POSE_BOUND || p[1].abs() > POSE_Y_BOUND {
        return None;
    }
    let yw = raw.get("yw").and_then(Value::as_f64).filter(|y| y.is_finite() && y.abs() <= 8.0)?;
    let (mut kind, mut age) = (Value::Null, 0.0);
    if let Some(fl) = raw.get("fl") {
        let fl = fl.as_array().filter(|f| f.len() == 2)?;
        let k = match fl[0].as_f64() {
            Some(1.0) => "in",
            Some(2.0) => "out",
            _ => return None,
        };
        let a = fl[1].as_f64().filter(|a| crate::js::is_integer(*a) && *a >= 0.0)?;
        kind = json!(k);
        age = a.min(if k == "in" { DRAGON_COME_MS } else { DRAGON_LEAVE_MS });
    }
    if let Some(n) = raw.get("n") {
        if !n.as_str().is_some_and(|s| utf16_len(s) <= DRAGON_NAME_MAX * 4) {
            return None;
        }
    }
    let look = if raw.get("lk").and_then(Value::as_f64) == Some(1.0) { 1 } else { 0 };
    let name = raw.get("n").map_or_else(String::new, dragon_name_on_wire);
    Some(json!({ "spot": [p[0], p[1], p[2]], "yaw": yw, "kind": kind, "age": age, "look": look, "name": name }))
}

/// `dragonKeepRecordKey`: a change key - the record moved (a flight's age aside), '' for none.
pub fn dragon_keep_record_key(rec: Option<&Value>) -> String {
    let Some(r) = rec else { return String::new() };
    let fl = r.get("fl").and_then(|f| f.get(0)).cloned().unwrap_or(json!(0));
    let key = json!([
        r.get("p").cloned().unwrap_or(Value::Null),
        r.get("yw").cloned().unwrap_or(Value::Null),
        fl,
        r.get("lk").cloned().unwrap_or(json!(0)),
        r.get("n").cloned().unwrap_or(json!("")),
    ]);
    crate::raid::util::js_stringify(&key)
}
