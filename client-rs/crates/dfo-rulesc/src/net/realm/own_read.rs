//! Whether a skill use was weighed at what the owned record held (`src/net/realm/ownRead.js` `ownReadTakes`). The read
//! is the JSON the relay keeps (`{ val, ma, ch, rr, loose? }`); a use it drops asks the read again (`rr`).

use serde_json::Value;

use crate::js::{number_to_string, strict_eq, truthy};
use crate::net::v::is_safe;

/// `OWN_READ_SLACK_MS`.
pub const OWN_READ_SLACK_MS: f64 = 1000.0;

/// `heldAt`: `[val[s] ?? 0, ma.includes(s) ? 1 : 0]`.
fn held_at(read: &Value, s: f64) -> [Value; 2] {
    let v = if s >= 0.0 && s.fract() == 0.0 { read["val"].get(s as usize) } else { None };
    let v = match v {
        None | Some(Value::Null) => Value::from(0),
        Some(x) => x.clone(),
    };
    let ma = read["ma"].as_array().is_some_and(|m| m.iter().any(|x| x.as_f64() == Some(s)));
    [v, Value::from(u8::from(ma))]
}

/// `same`: `w` an array whose first two are `x`'s, strictly.
fn same(w: &Value, x: &[Value]) -> bool {
    w.as_array().is_some_and(|w| strict_eq(w.first(), x.first()) && strict_eq(w.get(1), x.get(1)))
}

/// `ownReadTakes`: whether a use of skill `s` weighed at `w` and sent at `m` was weighed at what the record held.
pub fn own_read_takes(read: Option<&mut Value>, s: f64, w: Option<&Value>, m: Option<&Value>) -> bool {
    let Some(read) = read.filter(|r| truthy(Some(r))) else { return true };
    let Some(w) = w.filter(|w| w.is_array()) else { return true };
    if truthy(read.get("loose")) {
        return true;
    }
    let is = held_at(read, s);
    let sent = if is_safe(m) { m.and_then(Value::as_f64).unwrap_or(f64::INFINITY) } else { f64::INFINITY };
    let mut takes = same(w, &is);
    if let Some(c) = read.get("ch").and_then(|ch| ch.get(number_to_string(s))).filter(|c| truthy(Some(c))) {
        let was = c.get("was").cloned().unwrap_or(Value::Null);
        let was: Vec<Value> = was.as_array().cloned().unwrap_or_default();
        // `at === null`: the seat has not read the move; undefined is a moment no use is near
        let at = c.get("at");
        let either = at == Some(&Value::Null)
            || at.and_then(Value::as_f64).is_some_and(|a| (sent - a).abs() <= OWN_READ_SLACK_MS);
        takes = if either {
            takes || same(w, &was)
        } else {
            let before = at.and_then(Value::as_f64).is_some_and(|a| sent < a);
            same(w, if before { &was } else { &is })
        };
    }
    if !takes {
        if let Some(o) = read.as_object_mut() {
            o.insert("rr".into(), Value::Bool(true));
        }
    }
    takes
}
