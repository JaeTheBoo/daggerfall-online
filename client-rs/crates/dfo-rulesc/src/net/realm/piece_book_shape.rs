//! The piece book's shape (`src/net/realm/pieceBookShape.js`): the lawful read of the book the home keeps of a
//! character's pieces (arrivals, ones away, offered, bought, worn, mends paid, served pieces and their marks).

use serde_json::{json, Map, Value};

use crate::js::js_key_order;
use crate::net::v::{is_safe, len16, n, rec};

/// `ARRIVALS_MAX`.
pub const ARRIVALS_MAX: usize = 16;
/// `ACCEPTED_MAX`.
pub const ACCEPTED_MAX: usize = 512;
/// `AWAY_MAX`.
pub const AWAY_MAX: usize = 512;
/// `STACK_ROOMS_MAX`.
pub const STACK_ROOMS_MAX: usize = 256;
/// `OFFERED_MAX`.
pub const OFFERED_MAX: usize = 256;
/// `BOUGHT_MAX`.
pub const BOUGHT_MAX: usize = 512;
/// `WORN_MAX`.
pub const WORN_MAX: usize = 128;
/// `WEAR_MOST`.
pub const WEAR_MOST: f64 = 1e7;
/// `UNPROVED_MAX`.
pub const UNPROVED_MAX: usize = 1024;
/// `MENDS_PAID_MAX`.
pub const MENDS_PAID_MAX: usize = 128;
/// `SERVED_KEPT_MAX`.
pub const SERVED_KEPT_MAX: usize = 256;
/// `PIECE_MARKS_MAX`.
pub const PIECE_MARKS_MAX: usize = 1024;

/// `PIECE_UID_RE`: sixteen lower-case hex digits.
pub fn piece_uid_ok(v: &Value) -> bool {
    v.as_str().is_some_and(|u| u.len() == 16 && u.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// `wearOk`: a wear count, 0..WEAR_MOST.
pub fn wear_ok(c: &Value) -> bool {
    c.as_f64().is_some_and(|c| c.is_finite() && (0.0..=WEAR_MOST).contains(&c))
}

/// `/^[0-9a-z]{1,11}$/`.
fn short_id(k: &str) -> bool {
    (1..=11).contains(&k.len()) && k.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
}

/// `SERVED_TAG_RE`: `g`, `h`, or `s:` an id `.` one or two digits.
fn served_tag_ok(v: &Value) -> bool {
    let Some(t) = v.as_str() else { return false };
    if t == "g" || t == "h" {
        return true;
    }
    let Some(rest) = t.strip_prefix("s:") else { return false };
    let Some((id, d)) = rest.rsplit_once('.') else { return false };
    short_id(id) && (1..=2).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit())
}

fn whole(v: Option<&Value>) -> bool {
    is_safe(v) && n(v).is_some_and(|x| x >= 0.0)
}

fn last<T>(mut v: Vec<T>, most: usize) -> Vec<T> {
    v.split_off(v.len().saturating_sub(most))
}

fn arr(o: &Map<String, Value>, k: &str) -> Vec<Value> {
    o.get(k).and_then(Value::as_array).cloned().unwrap_or_default()
}

fn tuple(e: &Value, len: usize) -> Option<&Vec<Value>> {
    e.as_array().filter(|a| a.len() == len)
}

fn pairs(v: Option<&Value>, most: usize) -> Vec<Value> {
    let ok: Vec<Value> = v
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|e| tuple(e, 2))
        .filter(|e| piece_uid_ok(&e[0]) && e[1].as_str().is_some_and(|s| len16(s) <= 16))
        .map(|e| json!([e[0], e[1]]))
        .collect();
    last(ok, most)
}

fn tally(v: Option<&Value>) -> Vec<(String, Value)> {
    let Some(m) = rec(v) else { return Vec::new() };
    let all: Vec<(String, Value)> = js_key_order(m)
        .into_iter()
        .filter(|k| short_id(k) && is_safe(m.get(*k)) && n(m.get(*k)).is_some_and(|x| x > 0.0))
        .map(|k| (k.clone(), m[k].clone()))
        .collect();
    last(all, STACK_ROOMS_MAX)
}

/// `pieceBookOf`: the lawful book, or None when it holds nothing.
pub fn piece_book_of(v: Option<&Value>) -> Option<Value> {
    let o = rec(v)?;
    let mut out = Map::new();
    for (k, most) in [("ar", ACCEPTED_MAX), ("up", ACCEPTED_MAX), ("aw", AWAY_MAX), ("of", OFFERED_MAX)] {
        let list = pairs(o.get(k), most);
        if !list.is_empty() {
            out.insert(k.into(), Value::Array(list));
        }
    }
    let gv = last(arr(o, "gv").into_iter().filter(piece_uid_ok).collect(), OFFERED_MAX);
    if !gv.is_empty() {
        out.insert("gv".into(), Value::Array(gv));
    }
    let mut un: Vec<Value> = Vec::new();
    for u in arr(o, "un").into_iter().filter(piece_uid_ok) {
        if !un.contains(&u) {
            un.push(u);
        }
    }
    let un = last(un, UNPROVED_MAX);
    if !un.is_empty() {
        out.insert("un".into(), Value::Array(un));
    }
    for k in ["sk", "uk", "os", "on", "uc", "ot"] {
        let t = tally(o.get(k));
        if !t.is_empty() {
            out.insert(k.into(), Value::Object(t.into_iter().collect()));
        }
    }
    let bt: Vec<Value> = arr(o, "bt")
        .iter()
        .filter_map(|e| tuple(e, 2))
        .filter(|e| piece_uid_ok(&e[0]) && whole(e.get(1)))
        .map(|e| json!([e[0], e[1]]))
        .collect();
    let bt = last(bt, BOUGHT_MAX);
    if !bt.is_empty() {
        out.insert("bt".into(), Value::Array(bt));
    }
    if let Some(m) = rec(o.get("bk")) {
        let bk: Vec<(String, Value)> = js_key_order(m)
            .into_iter()
            .filter(|k| short_id(k))
            .filter_map(|k| {
                let e = tuple(&m[k], 2)?;
                (whole(e.first()) && n(e.first()).is_some_and(|x| x > 0.0) && whole(e.get(1)))
                    .then(|| (k.clone(), json!([e[0], e[1]])))
            })
            .collect();
        let bk = last(bk, STACK_ROOMS_MAX);
        if !bk.is_empty() {
            out.insert("bk".into(), Value::Object(bk.into_iter().collect()));
        }
    }
    // a uid worn again moves to the end, as the JS Map's delete-then-set does
    let mut wr: Vec<Value> = Vec::new();
    for e in arr(o, "wr") {
        let Some(e) = tuple(&e, 3) else { continue };
        if !piece_uid_ok(&e[0]) || !wear_ok(&e[1]) || !whole(e.get(2)) {
            continue;
        }
        wr.retain(|w| w[0] != e[0]);
        wr.push(json!([e[0], e[1], e[2]]));
    }
    let wr = last(wr, WORN_MAX);
    if !wr.is_empty() {
        out.insert("wr".into(), Value::Array(wr));
    }
    let rp: Vec<Value> = arr(o, "rp")
        .iter()
        .filter_map(|e| tuple(e, 2))
        .filter(|e| piece_uid_ok(&e[0]) && wear_ok(&e[1]))
        .map(|e| json!([e[0], e[1]]))
        .collect();
    let rp = last(rp, MENDS_PAID_MAX);
    if !rp.is_empty() {
        out.insert("rp".into(), Value::Array(rp));
    }
    let sr: Vec<Value> = arr(o, "sr")
        .iter()
        .filter_map(|e| tuple(e, 3))
        .filter(|e| {
            served_tag_ok(&e[0]) && e[1].is_object() && is_safe(e.get(2)) && n(e.get(2)).is_some_and(|x| x > 0.0)
        })
        .map(|e| json!([e[0], e[1], e[2]]))
        .collect();
    let sr = last(sr, SERVED_KEPT_MAX);
    if !sr.is_empty() {
        out.insert("sr".into(), Value::Array(sr));
    }
    let pm: Vec<Value> = arr(o, "pm")
        .iter()
        .filter_map(|e| tuple(e, 5))
        .filter(|e| {
            served_tag_ok(&e[0])
                && e[1].as_str().is_some_and(|s| s.is_empty() || piece_uid_ok(&e[1]))
                && e[2].as_str().is_some_and(|s| len16(s) <= 16)
                && matches!(n(e.get(3)), Some(x) if x == 0.0 || x == 1.0)
                && (n(e.get(4)) == Some(-1.0) || wear_ok(&e[4]))
        })
        .map(|e| json!([e[0], e[1], e[2], e[3], e[4]]))
        .collect();
    let pm = last(pm, PIECE_MARKS_MAX);
    if !pm.is_empty() {
        out.insert("pm".into(), Value::Array(pm));
    }
    (!out.is_empty()).then_some(Value::Object(out))
}
