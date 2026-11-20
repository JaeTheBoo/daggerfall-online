//! `src/poi/poiDiff.js`: what a submission changes against the revision live in the world, as codes in reading
//! order. Parts are matched by their keys, so a renamed part is a change, not a swap.
//!
//! Read over documents the law has passed. A number field of another shape reads as `Number(v)` (absent: NaN), and a
//! list that is not an array reads as empty, where the JS would concatenate a string or throw.

use super::js::{self, get, num, or, strict_eq, truthy};
use super::law::POI_PIXEL_M;
use crate::shared::{js_round, jsmath};
use serde_json::{json, Value};

/// A spot's distance under which it has not moved, in metres; a turn's, in degrees; a size's ratio.
const MOVE_EPS: f64 = 0.005;
const TURN_EPS: f64 = 0.05;
const SIZE_EPS: f64 = 1e-4;

/// One change. Values the JS copies from the documents stay `Value`s (`Null` where the JS has `undefined`).
#[derive(Clone, Debug, PartialEq)]
pub enum PoiChange {
    Retire,
    New {
        parts: f64,
        lights: f64,
    },
    Name {
        from: Value,
        to: Value,
    },
    About,
    Tags {
        tags: Vec<Value>,
    },
    Moved {
        m: f64,
    },
    Ground {
        to: Value,
    },
    Turned {
        deg: f64,
    },
    Sized {
        from: Value,
        to: Value,
    },
    PartAdded {
        name: Value,
    },
    /// `what`: any of `model`, `moved`, `turned`, `sized`, `materials`, `solidity`, `name`, in that order.
    PartChanged {
        name: Value,
        what: Vec<&'static str>,
    },
    PartRemoved {
        name: Value,
    },
    Lights {
        from: f64,
        to: f64,
    },
    Marker {
        show: bool,
        label: Value,
    },
}

impl PoiChange {
    /// The change as the JS object `{ code, ...args }`.
    pub fn to_json(&self) -> Value {
        match self {
            Self::Retire => json!({ "code": "retire" }),
            Self::New { parts, lights } => json!({ "code": "new", "parts": num(*parts), "lights": num(*lights) }),
            Self::Name { from, to } => json!({ "code": "name", "from": from, "to": to }),
            Self::About => json!({ "code": "about" }),
            Self::Tags { tags } => json!({ "code": "tags", "tags": tags }),
            Self::Moved { m } => json!({ "code": "moved", "m": num(*m) }),
            Self::Ground { to } => json!({ "code": "ground", "to": to }),
            Self::Turned { deg } => json!({ "code": "turned", "deg": num(*deg) }),
            Self::Sized { from, to } => json!({ "code": "sized", "from": from, "to": to }),
            Self::PartAdded { name } => json!({ "code": "part-added", "name": name }),
            Self::PartChanged { name, what } => json!({ "code": "part-changed", "name": name, "what": what }),
            Self::PartRemoved { name } => json!({ "code": "part-removed", "name": name }),
            Self::Lights { from, to } => json!({ "code": "lights", "from": num(*from), "to": num(*to) }),
            Self::Marker { show, label } => json!({ "code": "marker", "show": show, "label": label }),
        }
    }
}

/// `quatMultiply` (src/world/quat.js): the Hamilton product a * b.
fn quat_multiply(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

/// `quatAngleDeg`: the angle between two turns, in degrees, read from the turn a * b⁻¹ as
/// atan2(|its axis part|, |its w|), so neither need be exactly unit.
pub fn quat_angle_deg(a: [f64; 4], b: [f64; 4]) -> f64 {
    let [x, y, z, w] = quat_multiply(a, [-b[0], -b[1], -b[2], b[3]]);
    (2.0 * jsmath::atan2(jsmath::hypot3(x, y, z), w.abs()) * 180.0) / std::f64::consts::PI
}

/// `v[i]` as a number.
fn at(v: Option<&Value>, i: usize) -> f64 {
    match v {
        Some(Value::Array(a)) => js::to_number(a.get(i)),
        _ => f64::NAN,
    }
}

fn arr<const N: usize>(v: Option<&Value>) -> [f64; N] {
    std::array::from_fn(|i| at(v, i))
}

fn n(v: Option<&Value>, k: &str) -> f64 {
    js::to_number(get(v, k))
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    jsmath::hypot3(a[0] - b[0], a[1] - b[1], a[2] - b[2])
}

/// A place's spot in map metres (x east, z north from the map's south-west), its height beside.
fn map_spot(p: Option<&Value>) -> [f64; 3] {
    [n(p, "px") * POI_PIXEL_M + n(p, "x"), n(p, "y"), -n(p, "py") * POI_PIXEL_M + n(p, "z")]
}

/// `JSON.stringify(a ?? null) === JSON.stringify(b ?? null)`.
fn same(a: &Value, b: &Value) -> bool {
    js::stringify(a) == js::stringify(b)
}

fn list(v: Option<&Value>) -> &[Value] {
    match v {
        Some(Value::Array(a)) => a,
        _ => &[],
    }
}

fn len_or0(v: Option<&Value>) -> f64 {
    js::length(v).unwrap_or(0.0)
}

const EMPTY: Value = Value::Array(Vec::new());
const NULL: Value = Value::Null;

/// `new Map(parts.map((q) => [q.key, q]))`: first place kept, last part kept.
fn by_key(parts: &[Value]) -> Vec<(Option<&Value>, &Value)> {
    let mut out: Vec<(Option<&Value>, &Value)> = Vec::new();
    for q in parts {
        let k = get(Some(q), "key");
        match out.iter_mut().find(|(x, _)| strict_eq(*x, k)) {
            Some(slot) => slot.1 = q,
            None => out.push((k, q)),
        }
    }
    out
}

/// `q.name || key`.
fn part_name(q: &Value, key: Option<&Value>) -> Value {
    let name = get(Some(q), "name");
    if truthy(name) { name } else { key }.cloned().unwrap_or(Value::Null)
}

/// `poiDiff`: how `after` differs from `before` (the live document; `None` for a POI never approved). `after` `None`
/// (or any falsy value) is a retirement.
pub fn poi_diff(before: Option<&Value>, after: Option<&Value>) -> Vec<PoiChange> {
    if !truthy(after) {
        return vec![PoiChange::Retire];
    }
    if !truthy(before) {
        return vec![PoiChange::New { parts: len_or0(get(after, "parts")), lights: len_or0(get(after, "lights")) }];
    }
    let (b, a) = (before, after);
    let mut out = Vec::new();
    if !strict_eq(get(b, "name"), get(a, "name")) {
        out.push(PoiChange::Name {
            from: get(b, "name").cloned().unwrap_or(NULL),
            to: get(a, "name").cloned().unwrap_or(NULL),
        });
    }
    let blank = Value::String(String::new());
    if !strict_eq(Some(or(get(b, "about"), &blank)), Some(or(get(a, "about"), &blank))) {
        out.push(PoiChange::About);
    }
    if !same(or(get(b, "tags"), &EMPTY), or(get(a, "tags"), &EMPTY)) {
        out.push(PoiChange::Tags { tags: list(get(a, "tags")).to_vec() });
    }
    let (p0, p1) = (get(b, "place"), get(a, "place"));
    let moved = dist3(map_spot(p0), map_spot(p1));
    if moved > MOVE_EPS {
        out.push(PoiChange::Moved { m: js_round(moved * 100.0) / 100.0 });
    }
    if !strict_eq(get(p0, "ground"), get(p1, "ground")) {
        out.push(PoiChange::Ground { to: get(p1, "ground").cloned().unwrap_or(NULL) });
    }
    let turned = quat_angle_deg(arr(get(p0, "r")), arr(get(p1, "r")));
    if turned > TURN_EPS {
        out.push(PoiChange::Turned { deg: js_round(turned * 10.0) / 10.0 });
    }
    let s1 = n(p1, "s");
    if (s1 / n(p0, "s") - 1.0).abs() > SIZE_EPS {
        out.push(PoiChange::Sized {
            from: get(p0, "s").cloned().unwrap_or(NULL),
            to: get(p1, "s").cloned().unwrap_or(NULL),
        });
    }
    let was = by_key(list(get(b, "parts")));
    let now = by_key(list(get(a, "parts")));
    for &(key, q) in &now {
        let name = part_name(q, key);
        let Some(&(_, old)) = was.iter().find(|(k, _)| strict_eq(*k, key)) else {
            out.push(PoiChange::PartAdded { name });
            continue;
        };
        let (o, q) = (Some(old), Some(q));
        let mut what = Vec::new();
        if !strict_eq(get(o, "mesh"), get(q, "mesh")) {
            what.push("model");
        }
        // a part's offset is in its POI's frame, under the POI's size: measured in the world, where the approver sees it
        if dist3(arr(get(o, "t")), arr(get(q, "t"))) * s1 > MOVE_EPS {
            what.push("moved");
        }
        if quat_angle_deg(arr(get(o, "r")), arr(get(q, "r"))) > TURN_EPS {
            what.push("turned");
        }
        let qs = get(q, "s");
        if list(get(o, "s"))
            .iter()
            .enumerate()
            .any(|(i, c)| (at(qs, i) / js::to_number(Some(c)) - 1.0).abs() > SIZE_EPS)
        {
            what.push("sized");
        }
        if !same(or(get(o, "materials"), &NULL), or(get(q, "materials"), &NULL)) {
            what.push("materials");
        }
        if !strict_eq(get(o, "collide"), get(q, "collide")) || !strict_eq(get(o, "shadow"), get(q, "shadow")) {
            what.push("solidity");
        }
        if !strict_eq(Some(or(get(o, "name"), &blank)), Some(or(get(q, "name"), &blank))) {
            what.push("name");
        }
        if !what.is_empty() {
            out.push(PoiChange::PartChanged { name, what });
        }
    }
    for &(key, q) in &was {
        if !now.iter().any(|(k, _)| strict_eq(*k, key)) {
            out.push(PoiChange::PartRemoved { name: part_name(q, key) });
        }
    }
    if !same(or(get(b, "lights"), &EMPTY), or(get(a, "lights"), &EMPTY)) {
        out.push(PoiChange::Lights { from: len_or0(get(b, "lights")), to: len_or0(get(a, "lights")) });
    }
    let hidden = json!({ "show": false });
    if !same(or(get(b, "marker"), &hidden), or(get(a, "marker"), &hidden)) {
        let m = get(a, "marker");
        out.push(PoiChange::Marker { show: truthy(get(m, "show")), label: or(get(m, "label"), &blank).clone() });
    }
    out
}
