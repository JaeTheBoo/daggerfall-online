//! The link's pure readers over the relay's breach state, ported from `src/net/eliteGates/egLink.js`: the count, a
//! member's row and run, the living and the gather. The state stays JSON, as the relay sends it.
//!
//! `foldEg` (the word reducer), `egBodyOf`/`egBodyPlace`/`egBodyHeight` and `createEgLink` (the socket) are not ported.

use crate::js::JsMath;
use serde_json::{json, Value};

/// The falls kept.
pub const EG_FALLS_KEPT: usize = 8;
/// The says kept.
pub const EG_SAYS_KEPT: usize = 12;
/// The gone kept.
pub const EG_GONE_KEPT: usize = 48;

fn arr(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}
// JS `=== 1`: only the number one.
fn one(t: &[Value], i: usize) -> bool {
    t.get(i).and_then(Value::as_f64) == Some(1.0)
}
fn num(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::as_f64)
}
fn living(c: &&Value) -> bool {
    let t = arr(c);
    one(t, 3) && t.get(4).and_then(Value::as_f64) == Some(0.0) && one(t, 5)
}

/// `egLiveHeld`: a breach is held, with a company, and not over.
pub fn eg_live_held(s: &Value) -> bool {
    let truthy = |v: Option<&Value>| match v {
        None | Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(x)) => !x.is_empty(),
        _ => true,
    };
    truthy(s.get("b")) && !arr(&s["co"]).is_empty() && !truthy(s.get("end"))
}

/// `egCountAt`: the count left at `now` (the relay's clock).
pub fn eg_count_at(s: &Value, now: f64) -> f64 {
    let cl = num(s, "cl").unwrap_or(f64::NAN);
    match num(s, "ca") {
        Some(ca) if ca > 0.0 => 0f64.js_max(cl - 0f64.js_max(now - ca)),
        _ => cl,
    }
}

/// `egMemberOf`: the company's row for an account, or null.
pub fn eg_member_of(s: &Value, sub: &str) -> Value {
    let Some(t) = arr(&s["co"]).iter().map(arr).find(|t| t.first().and_then(Value::as_str) == Some(sub)) else {
        return Value::Null;
    };
    let g = |i: usize| t.get(i).cloned().unwrap_or(Value::Null);
    let falls = match g(8) {
        Value::Null => json!(0),
        v => v,
    };
    json!({
        "sub": g(0), "name": g(1), "n": g(2), "alive": one(t, 3), "home": one(t, 4), "in": one(t, 5),
        "wit": one(t, 6), "forsaken": one(t, 7), "falls": falls, "recall": one(t, 9), "here": one(t, 10),
    })
}

/// `egRunOfMember`: a member's run, or an empty one.
pub fn eg_run_of_member(s: &Value, sub: &str) -> Value {
    let Some(r) = arr(&s["ms"]).iter().map(arr).find(|r| r.first().and_then(Value::as_str) == Some(sub)) else {
        return json!({"rel": 0, "lumen": 0, "shards": 0, "tonics": 0, "cant": [], "vs": [], "mast": -1, "rw": []});
    };
    let g = |i: usize| r.get(i).cloned().unwrap_or(Value::Null);
    let rw = match g(8) {
        v @ Value::Array(_) => v,
        _ => json!([]),
    };
    json!({"rel": g(1), "lumen": g(2), "shards": g(3), "tonics": g(4), "cant": g(5), "vs": g(6), "mast": g(7), "rw": rw})
}

/// `egLivingCount`: the company alive, away from home and entered.
pub fn eg_living_count(s: &Value) -> usize {
    arr(&s["co"]).iter().filter(living).count()
}

/// `egGatherOf`: `(here, n)` of the members the hall waits for (before the first wake, the whole living company).
pub fn eg_gather_of(s: &Value) -> (usize, usize) {
    let woke = num(s, "wk").is_some_and(|w| w > 0.0);
    let waits: Vec<&[Value]> = arr(&s["co"])
        .iter()
        .filter(|c| {
            let t = arr(c);
            if woke {
                living(c)
            } else {
                one(t, 3) && t.get(4).and_then(Value::as_f64) == Some(0.0)
            }
        })
        .map(arr)
        .collect();
    (waits.iter().filter(|t| one(t, 10)).count(), waits.len())
}
