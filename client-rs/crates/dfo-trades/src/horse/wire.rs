//! The team on the wire (src/systems/horse/horseCartWire.js): the `hv` record a player says of the wagon and the horse
//! they show, its door for a peer's, its change key and the reader's ease. Records are JSON, as they ride.

use dfo_motor::jsmath::{exp, hypot};
use dfo_travel::js::{self, JsMath};
use dfo_travel::wagon::{wagon_kind_code, wagon_kind_of_code, CARGO_TIERS, HORSE_NAME_MAX};
use dfo_wire::relay::law::core::name_allowed;
use dfo_wire::relay::limits::{MAP_PIXELS_X, MAP_PIXELS_Y, POSE_BOUND, POSE_Y_BOUND};
use serde_json::{json, Map, Value};

use super::coats::{wire_horse_look, HORSE_LOOK_CODE_MAX};
use super::law::V3;
use crate::upkeep::item::{jnum, truthy};
use crate::wagon::looks::{read_wagon_look, wagon_look_code, wagon_look_of_code, WAGON_LOOK_CODE_MAX};
use crate::wagon::seats::{valid_passengers, valid_peer_id, MAX_SEATS};

/// What the wagon shown is: the trailing team's, the parked one, the following team's.
pub const HCC_WIRE_TRAILING: f64 = 1.0;
pub const HCC_WIRE_DEPLOYED: f64 = 2.0;
pub const HCC_WIRE_FOLLOWING: f64 = 3.0;

/// An online home's entries (src/net/homeLaw.js), the caravan door's codes their places.
pub const HOME_ENTRIES: [&str; 4] = ["private", "party", "public", "guild"];
pub const CARAVAN_GUILD_CODE: f64 = 3.0;
/// caravanEntryCode: an entry's place in HOME_ENTRIES, 0 for anything else.
pub fn caravan_entry_code(entry: &Value) -> f64 {
    entry.as_str().and_then(|e| HOME_ENTRIES.iter().position(|h| *h == e)).unwrap_or(0) as f64
}
/// caravanEntryOfCode: the entry a code names, the owner's alone for anything else.
pub fn caravan_entry_of_code(code: Option<&Value>) -> &'static str {
    match code.and_then(Value::as_f64) {
        Some(c) if js::is_integer(c) && c > 0.0 && c < HOME_ENTRIES.len() as f64 => HOME_ENTRIES[c as usize],
        _ => HOME_ENTRIES[0],
    }
}
/// caravanGuildTag: a guild tag, `^[A-Z0-9]{2,4}$`, or None.
pub fn caravan_guild_tag(tag: Option<&Value>) -> Option<String> {
    let t = tag?.as_str()?;
    ((2..=4).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())).then(|| t.into())
}

/// src/net/wire.js sanitizeLabel with the name filter: printable ASCII, spaces collapsed, trimmed, cut to `max`; '' when
/// nothing is left or the filter refuses it.
pub fn sanitize_label(text: &str, max: usize) -> String {
    let kept: String = text.chars().filter(|c| (' '..='~').contains(c)).collect();
    let s = kept.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    let s = s[..max.min(s.len())].trim();
    if s.is_empty() || name_allowed(&Value::from(s)) != Value::Bool(true) {
        return String::new();
    }
    s.to_string()
}
/// The horse's name as the wire carries it: the label door at the mod's 31.
pub fn hcc_horse_name_on_wire(name: &Value) -> String {
    name.as_str().map_or(String::new(), |s| sanitize_label(s, HORSE_NAME_MAX))
}

fn r2(v: f64) -> Value {
    jnum(js::round(v * 100.0) / 100.0)
}
fn r4(v: f64) -> Value {
    jnum(js::round(v * 10000.0) / 10000.0)
}
fn fnum(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn finite3(p: Option<&Value>) -> Option<V3> {
    let a = p?.as_array()?;
    if a.len() != 3 {
        return None;
    }
    let v = [a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?];
    v.iter().all(|x| x.is_finite()).then_some(v)
}
fn in_bounds(p: V3) -> bool {
    p[0].abs() <= POSE_BOUND as f64 && p[2].abs() <= POSE_BOUND as f64 && p[1].abs() <= POSE_Y_BOUND as f64
}
fn int_of(v: &Value) -> Option<f64> {
    v.as_f64().filter(|&x| js::is_integer(x))
}
fn int3(v: Option<&Value>) -> Option<[f64; 3]> {
    let a = v?.as_array().filter(|a| a.len() == 3)?;
    Some([int_of(&a[0])?, int_of(&a[1])?, int_of(&a[2])?])
}
fn pass_value(ps: &[(String, usize)]) -> Value {
    Value::Array(ps.iter().map(|(p, k)| json!([p, k])).collect())
}

/// hccWireRecord: my word, off the pool's view (`{ wagon, horse, name, look, go, declined }` in scene units);
/// `to_wire` turns a scene point into the wire frame. None when nothing stands.
pub fn hcc_wire_record(view: &Value, to_wire: &dyn Fn(V3) -> V3) -> Option<Value> {
    if view.is_null() {
        return None;
    }
    let mut out = Map::new();
    let w = view.get("wagon").filter(|w| truthy_value(w));
    if let Some(w) = w {
        let rot = w.get("rotation").and_then(Value::as_array).filter(|r| r.len() == 4);
        if let (Some(pos), Some(rot)) = (finite3(w.get("position")), rot) {
            let p = to_wire(pos);
            let kind = js::to_int32(w.get("kind").map_or(f64::NAN, fnum));
            let angle = match w.get("angle") {
                None | Some(Value::Null) => 0.0,
                Some(a) => fnum(a),
            };
            out.insert(
                "w".into(),
                Value::Array(vec![
                    jnum(f64::from(kind)),
                    r2(p[0]),
                    r2(p[1]),
                    r2(p[2]),
                    r4(fnum(&rot[0])),
                    r4(fnum(&rot[1])),
                    r4(fnum(&rot[2])),
                    r4(fnum(&rot[3])),
                    jnum(f64::from(js::to_int32(w.get("tier").map_or(f64::NAN, fnum)))),
                    r2(angle),
                ]),
            );
            let wk = wagon_kind_code(w.get("model").and_then(Value::as_str));
            if wk != 0 {
                out.insert("wk".into(), Value::from(wk));
            }
            if truthy(w, "hitched") && f64::from(kind) == HCC_WIRE_DEPLOYED {
                out.insert("wh".into(), Value::from(1));
            }
            let wl = wagon_look_code(&read_wagon_look(w.get("look").unwrap_or(&Value::Null)));
            if wl != 0.0 {
                out.insert("wl".into(), jnum(wl));
            }
            let we = caravan_entry_code(w.get("entry").unwrap_or(&Value::Null));
            if we != 0.0 {
                out.insert("we".into(), jnum(we));
                if we == CARAVAN_GUILD_CODE {
                    if let Some(wg) = caravan_guild_tag(w.get("guild")) {
                        out.insert("wg".into(), wg.into());
                    }
                }
            }
            if let Some(ps) = valid_passengers(w.get("passengers")).filter(|p| !p.is_empty()) {
                out.insert("ps".into(), pass_value(&ps));
            }
        }
    }
    if let Some(go) = int3(view.get("go")) {
        out.insert("go".into(), Value::Array(go.iter().map(|&x| jnum(x)).collect()));
    }
    if let Some(d) = view.get("declined").and_then(Value::as_array).filter(|d| !d.is_empty()) {
        let pn: Vec<Value> = d.iter().filter(|v| valid_peer_id(v)).take(MAX_SEATS * 2).cloned().collect();
        out.insert("pn".into(), Value::Array(pn));
    }
    if let Some(h) = view.get("horse").filter(|h| truthy_value(h)) {
        if let (Some(pos), Some(fwd)) = (finite3(h.get("position")), finite3(h.get("forward"))) {
            let p = to_wire(pos);
            let walking = if truthy(h, "walking") { 1 } else { 0 };
            out.insert(
                "h".into(),
                Value::Array(vec![r2(p[0]), r2(p[1]), r2(p[2]), r4(fwd[0]), r4(fwd[2]), walking.into()]),
            );
        }
    }
    let n = hcc_horse_name_on_wire(view.get("name").unwrap_or(&Value::Null));
    if !n.is_empty() && out.contains_key("h") {
        out.insert("n".into(), n.into());
    }
    let look = match view.get("look") {
        None | Some(Value::Null) => Value::from(0),
        Some(v) => v.clone(),
    };
    let hc = wire_horse_look(&look);
    if hc != 0.0 && (out.contains_key("w") || out.contains_key("h")) {
        out.insert("hc".into(), jnum(hc));
    }
    let stands = ["w", "h", "go", "pn"].iter().any(|k| out.contains_key(*k));
    stands.then_some(Value::Object(out))
}
fn truthy_value(v: &Value) -> bool {
    !matches!(v, Value::Null | Value::Bool(false))
}

/// validHccRecord: a peer's word through the door, the record a reader shows; None drops it whole. The name alone is
/// cleaned rather than refused.
pub fn valid_hcc_record(raw: &Value) -> Option<Value> {
    let raw = raw.as_object()?;
    let mut out = Map::new();
    if let Some(w) = raw.get("w") {
        let w = w.as_array().filter(|w| w.len() == 10)?;
        let w: Vec<f64> = w.iter().map(Value::as_f64).collect::<Option<_>>()?;
        if ![HCC_WIRE_TRAILING, HCC_WIRE_DEPLOYED, HCC_WIRE_FOLLOWING].contains(&w[0]) {
            return None;
        }
        let p = [w[1], w[2], w[3]];
        if !in_bounds(p) {
            return None;
        }
        let q = [w[4], w[5], w[6], w[7]];
        let len = hypot(&q);
        if !(len > 0.5 && len < 2.0) {
            return None;
        }
        if !(w[8] == 0.0 || CARGO_TIERS.iter().any(|&t| f64::from(t) == w[8])) {
            return None;
        }
        let wl = raw.get("wl").and_then(int_of).filter(|&c| c > 0.0 && c <= WAGON_LOOK_CODE_MAX).unwrap_or(0.0);
        let entry = caravan_entry_of_code(raw.get("we"));
        let guild = if entry == "guild" { caravan_guild_tag(raw.get("wg")) } else { None };
        let wk = match raw.get("wk") {
            None | Some(Value::Null) => 0.0,
            Some(v) => fnum(v),
        };
        out.insert(
            "w".into(),
            json!({
                "kind": jnum(w[0]),
                "position": p.map(jnum),
                "rotation": q.map(|v| jnum(v / len)),
                "tier": jnum(w[8]),
                "angle": jnum(((w[9] % 360.0) + 360.0) % 360.0),
                "model": wagon_kind_of_code(wk),
                "hitched": raw.get("wh").and_then(Value::as_f64) == Some(1.0),
                "look": wagon_look_of_code(wl),
                "passengers": pass_value(&valid_passengers(raw.get("ps")).unwrap_or_default()),
                "entry": entry,
                "guild": guild,
            }),
        );
    }
    let go_ok = |g: &[f64; 3]| {
        g[0] >= 0.0 && g[0] < MAP_PIXELS_X as f64 && g[1] >= 0.0 && g[1] < MAP_PIXELS_Y as f64 && g[2] >= 0.0
    };
    if let Some(go) = int3(raw.get("go")).filter(go_ok) {
        out.insert("go".into(), Value::Array(go.iter().map(|&x| jnum(x)).collect()));
    }
    if let Some(pn) = raw.get("pn").and_then(Value::as_array).filter(|a| a.len() <= MAX_SEATS * 2) {
        out.insert("pn".into(), Value::Array(pn.iter().filter(|v| valid_peer_id(v)).cloned().collect()));
    }
    if let Some(h) = raw.get("h") {
        let h = h.as_array().filter(|h| h.len() == 6)?;
        let h: Vec<f64> = h.iter().map(Value::as_f64).collect::<Option<_>>()?;
        let p = [h[0], h[1], h[2]];
        if !in_bounds(p) {
            return None;
        }
        let fl = hypot(&[h[3], h[4]]);
        if !(fl > 1e-6) {
            return None;
        }
        if h[5] != 0.0 && h[5] != 1.0 {
            return None;
        }
        out.insert(
            "h".into(),
            json!({ "position": p.map(jnum), "forward": [jnum(h[3] / fl), 0, jnum(h[4] / fl)], "walking": h[5] == 1.0 }),
        );
    }
    if let Some(n) = raw.get("n") {
        let s = n.as_str()?;
        if s.encode_utf16().count() > HORSE_NAME_MAX * 4 {
            return None;
        }
        out.insert("n".into(), hcc_horse_name_on_wire(n).into());
    }
    let stands = out.contains_key("w") || out.contains_key("h");
    if let Some(hc) = raw.get("hc").and_then(int_of).filter(|&c| (1.0..=HORSE_LOOK_CODE_MAX).contains(&c) && stands) {
        out.insert("hc".into(), jnum(hc));
    }
    let pn_any = out.get("pn").and_then(Value::as_array).is_some_and(|a| !a.is_empty());
    if !stands && !out.contains_key("go") && !pn_any {
        return None;
    }
    Some(Value::Object(out))
}

/// hccRecordKey: a change key, so a frame carries the record only when the word moved.
pub fn hcc_record_key(rec: Option<&Value>) -> String {
    let Some(rec) = rec.filter(|r| truthy_value(r)) else { return String::new() };
    let or = |k: &str, d: Value| match rec.get(k) {
        None | Some(Value::Null) => d,
        Some(v) => v.clone(),
    };
    let z = || Value::from(0);
    let e = || Value::from("");
    let key = Value::Array(vec![
        or("w", z()),
        or("h", z()),
        or("n", e()),
        or("wk", z()),
        or("wh", z()),
        or("ps", z()),
        or("go", z()),
        or("pn", z()),
        or("wl", z()),
        or("we", z()),
        or("wg", e()),
        or("hc", z()),
    ]);
    serde_json::to_string(&key).unwrap_or_default()
}

/// easeToward: a step past `snap` metres is a teleport; anything nearer eases at `rate` per second.
pub fn ease_toward(shown: Option<V3>, target: V3, dt: f64, rate: f64, snap: f64) -> V3 {
    let Some(s) = shown else { return target };
    let (dx, dy, dz) = (target[0] - s[0], target[1] - s[1], target[2] - s[2]);
    if dx * dx + dy * dy + dz * dz > snap * snap {
        return target;
    }
    let t = 1.0 - exp(-(0.0_f64.js_max(rate)) * 0.0_f64.js_max(dt));
    [s[0] + dx * t, s[1] + dy * t, s[2] + dz * t]
}
