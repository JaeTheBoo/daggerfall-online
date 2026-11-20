//! A wind-up on the wire, the owner's half (src/ai/puppetBlows.js): the record's blow fields (`blowWire`) and their
//! dedupe key (`blowWireKey`). The puppet's half (`applyBlowRecord`, `puppetBlowTurn`, `puppetGapLanded`) drives the
//! host's brain state and live-blow map, which dfo-actors' `BlowBoard` holds without a blow's serial, feint, signature
//! or late sample: it ports with the brain (src/ai/tactics.js). `blowClassOf` is dfo-actors' `blow_k` and `behind`.

use crate::js::{max, min, template_string, to_int32, to_number, truthy};
use crate::net::v::round;
use serde_json::{Map, Value};

/// The shapes in their wire order (`wk & 7`).
pub const WIRE_KINDS: [&str; 7] = ["lunge", "sweep", "slam", "ring", "charge", "leap", "aimed"];
pub const WIRE_IRON: i32 = 8;
pub const WIRE_FEINT: i32 = 16;
/// `wk`'s landed flag: the owner's landing, written for WIRE_LANDED_S after it.
pub const WIRE_LANDED: i32 = 32;
/// `wk`'s signature flag: a revenant's signature, struck at its multiplier.
pub const WIRE_SIG: i32 = 64;
pub const WIRE_LANDED_S: f64 = 0.5;
/// `wl`'s ceiling (ms): no wind-up is longer.
pub const WIRE_LAND_MS: f64 = 3000.0;

fn q2(v: f64) -> f64 {
    round(v * 100.0) / 100.0
}
fn q3(v: f64) -> f64 {
    round(v * 1000.0) / 1000.0
}

/// A number as the record rides the wire (JSON.stringify): NaN and the infinities null, -0 as 0.
fn num(v: f64) -> Value {
    crate::net::v::num(v + 0.0)
}

/// `blowWire(ai, now, toWire)` on `ai._tac`: the live wind-up (never a cut feint, never one past its landing), or its
/// landing for WIRE_LANDED_S after it, and the stagger or the overreach. `to_wire` projects a scene point to the
/// record's coordinates. A puppet's synthetic state says nothing.
pub fn blow_wire(tac: Option<&Value>, now: f64, to_wire: &dyn Fn(&Value) -> Option<Value>) -> Map<String, Value> {
    let mut out = Map::new();
    let Some(s) = tac.filter(|s| truthy(Some(s))) else { return out };
    if truthy(s.get("puppet")) {
        return out;
    }
    let state = s.get("state").and_then(Value::as_str);
    let blow = s.get("blow").filter(|b| truthy(Some(b)));
    let uncut = |b: &Value| b.get("cut").is_none_or(Value::is_null);
    let live = blow.filter(|b| state == Some("windup") && uncut(b) && now < to_number(b.get("land")));
    let landed = if live.is_some() {
        None
    } else {
        s.get("landed").filter(|l| truthy(Some(l))).and_then(|l| {
            let lb = l.get("blow");
            let ok = now - to_number(l.get("at")) <= WIRE_LANDED_S && lb.is_none_or(uncut);
            lb.filter(|b| ok && truthy(Some(b)))
        })
    };
    if let Some(b) = live.or(landed) {
        let k = b.get("kind").and_then(Value::as_str).and_then(|k| WIRE_KINDS.iter().position(|w| *w == k));
        let w = k.and_then(|_| to_wire(b.get("origin").unwrap_or(&Value::Null)));
        let w: Option<Vec<f64>> = w
            .as_ref()
            .and_then(Value::as_array)
            .filter(|w| w.len() == 3)
            .and_then(|w| w.iter().map(|x| x.as_f64().filter(|x| x.is_finite())).collect());
        if let (Some(k), Some(w)) = (k, w) {
            let flag = |on: bool, f: i32| if on { f } else { 0 };
            let wk = k as i32
                | flag(b.get("guard").and_then(Value::as_str) == Some("iron"), WIRE_IRON)
                | flag(truthy(b.get("feint")), WIRE_FEINT)
                | flag(landed.is_some(), WIRE_LANDED)
                | flag(truthy(b.get("sig")), WIRE_SIG);
            out.insert("wk".into(), wk.into());
            out.insert("wy".into(), num(q3(to_number(b.get("yaw")))));
            let wl = if landed.is_some() {
                0.0
            } else {
                max(0.0, min(WIRE_LAND_MS, round((to_number(b.get("land")) - now) * 1000.0)))
            };
            out.insert("wl".into(), num(wl));
            out.insert("wo".into(), Value::Array(w.iter().map(|x| num(q2(*x))).collect()));
            let n = match b.get("n") {
                None | Some(Value::Null) => 0.0,
                v => to_number(v),
            };
            out.insert("wn".into(), (to_int32(n) & 255).into());
            if let Some(a) = b.get("ahead").and_then(Value::as_f64).filter(|a| a.is_finite()) {
                out.insert("wp".into(), num(q2(a)));
            }
        }
    }
    let until = match s.get("until") {
        None | Some(Value::Null) => 0.0,
        v => to_number(v),
    };
    if state == Some("staggered") && now < until {
        out.insert("ws".into(), 1.into());
    } else if state == Some("overreach") && now < until {
        out.insert("ws".into(), 2.into());
    }
    out
}

/// `blowWireKey(r)`: the blow (its serial, its landing) and its state, never `wl` (it runs down every frame).
pub fn blow_wire_key(r: &Value) -> String {
    let or_empty = |k: &str| match r.get(k) {
        None | Some(Value::Null) => String::new(),
        v => template_string(v),
    };
    let wo = match r.get("wo") {
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| if x.is_null() { String::new() } else { template_string(Some(x)) })
            .collect::<Vec<_>>()
            .join(":"),
        Some(v) if truthy(Some(v)) => template_string(Some(v)),
        _ => String::new(),
    };
    let ws = match r.get("ws") {
        None | Some(Value::Null) => "0".into(),
        v => template_string(v),
    };
    format!("{}/{}/{}/{}/{}/{}", or_empty("wk"), or_empty("wn"), or_empty("wy"), wo, or_empty("wp"), ws)
}
