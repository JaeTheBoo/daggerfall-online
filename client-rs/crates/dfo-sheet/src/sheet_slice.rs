//! The slice of the sheet a page tells its home between two saves (src/net/realm/sheetSlice.js): the pieces worn
//! and the effects on the character. It works on the save's JSON as the wire carries it.

use crate::js;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// `SHEET_WORN_MAX`.
pub const SHEET_WORN_MAX: usize = 64;
/// `SHEET_FX_MAX`.
pub const SHEET_FX_MAX: usize = 96;
/// `SHEET_FX_BYTES`: the most characters the effects take as JSON.
pub const SHEET_FX_BYTES: usize = 32_768;
/// `SLOT_MAX`: the highest equip slot.
pub const SLOT_MAX: f64 = 63.0;

/// `PIECE_UID_RE`: 16 lower-case hex digits.
pub fn piece_uid_ok(s: &str) -> bool {
    s.len() == 16
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn slot(v: &Value) -> Option<f64> {
    v.as_f64()
        .filter(|&n| js::is_safe_integer(n) && (0.0..=SLOT_MAX).contains(&n))
}

fn uid_of(it: &Value) -> Option<&str> {
    it.get("uid")
        .and_then(Value::as_str)
        .filter(|u| piece_uid_ok(u))
}

/// The slice: `worn` (each piece worn, by id, with its slot) and `fx` (the effects).
#[derive(Clone, Debug, PartialEq)]
pub struct SheetSlice {
    /// `[uid, slot]` pairs.
    pub worn: Vec<(String, f64)>,
    /// The effects, as the save holds them.
    pub fx: Vec<Value>,
}

/// `sheetSliceOf(entity)` over the pack and the effect list as the save holds them. A served marker is the
/// room's, never the sheet's.
pub fn sheet_slice_of(items: &[Value], effects: &[Value]) -> SheetSlice {
    let worn = items
        .iter()
        .filter(|it| it.is_object())
        .filter_map(|it| Some((uid_of(it)?.to_string(), slot(it.get("equipSlot")?)?)))
        .take(SHEET_WORN_MAX)
        .collect();
    let fx = effects
        .iter()
        .filter(|a| a.is_object() && a.get("served") != Some(&Value::Bool(true)))
        .take(SHEET_FX_MAX)
        .cloned()
        .collect();
    SheetSlice { worn, fx }
}

/// The length `JSON.stringify` gives `v`, in UTF-16 units.
/// `JSON.stringify(v).length`: numbers as JS prints them; strings escape as serde_json escapes them, the same
/// set JSON.stringify escapes.
fn json_len(v: &Value) -> usize {
    match v {
        Value::Number(n) => js::number_to_string(n.as_f64().unwrap_or(f64::NAN)).len(),
        Value::Array(a) => 2 + a.len().saturating_sub(1) + a.iter().map(json_len).sum::<usize>(),
        Value::Object(o) => {
            2 + o.len().saturating_sub(1)
                + o.iter()
                    .map(|(k, x)| str_len(k) + 1 + json_len(x))
                    .sum::<usize>()
        }
        _ => serde_json::to_string(v).map_or(usize::MAX, |s| s.encode_utf16().count()),
    }
}

fn str_len(s: &str) -> usize {
    serde_json::to_string(s).map_or(usize::MAX, |s| s.encode_utf16().count())
}

/// `sheetFrameOk(m)`: a sheet frame within its bounds.
pub fn sheet_frame_ok(m: &Value) -> bool {
    let Some(o) = m.as_object() else { return false };
    let count = |k: &str| {
        o.get(k)
            .and_then(Value::as_f64)
            .is_some_and(|n| js::is_safe_integer(n) && n >= 0.0)
    };
    if !count("q") || !count("n") {
        return false;
    }
    let Some(fx) = o
        .get("fx")
        .and_then(Value::as_array)
        .filter(|f| f.len() <= SHEET_FX_MAX)
    else {
        return false;
    };
    if !worn_pairs_ok(o.get("worn").unwrap_or(&Value::Null)) {
        return false;
    }
    fx.iter().all(Value::is_object) && json_len(&o["fx"]) <= SHEET_FX_BYTES
}

/// `wornPairsOk(worn)`: `[id, slot]` pairs within SHEET_WORN_MAX, no id twice.
pub fn worn_pairs_ok(worn: &Value) -> bool {
    let Some(list) = worn.as_array().filter(|l| l.len() <= SHEET_WORN_MAX) else {
        return false;
    };
    let mut ids = HashSet::new();
    for w in list {
        let Some(pair) = w.as_array().filter(|p| p.len() == 2) else {
            return false;
        };
        let Some(id) = pair[0].as_str().filter(|u| piece_uid_ok(u)) else {
            return false;
        };
        if slot(&pair[1]).is_none() {
            return false;
        }
        ids.insert(id);
    }
    ids.len() == list.len()
}

/// `wornListOk(worn)`: the pairs, and no slot twice either.
pub fn worn_list_ok(worn: &Value) -> bool {
    if !worn_pairs_ok(worn) {
        return false;
    }
    let list = worn.as_array().map(Vec::as_slice).unwrap_or(&[]);
    let slots: HashSet<u64> = list
        .iter()
        .filter_map(|w| w[1].as_f64())
        .map(f64::to_bits)
        .collect();
    slots.len() == list.len()
}

/// JS `===` between two JSON values that are null or numbers (an absent field reads null here, as `?? null`).
fn same(a: Option<&Value>, b: &Value) -> bool {
    let a = a.unwrap_or(&Value::Null);
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => x == y,
        _ => a.is_null() && b.is_null(),
    }
}

/// `wornApplied(save, worn)`: each piece with an id worn in the slot `worn` names, or not worn. Answers whether
/// anything moved.
pub fn worn_applied(save: &mut Value, worn: &[(String, f64)]) -> bool {
    let Some(o) = save.as_object_mut() else {
        return false;
    };
    let at: HashMap<&str, f64> = worn.iter().map(|(u, s)| (u.as_str(), *s)).collect();
    let mut moved = false;
    if let Some(items) = o.get_mut("items").and_then(Value::as_array_mut) {
        for it in items.iter_mut().filter(|it| it.is_object()) {
            let Some(uid) = uid_of(it).map(str::to_string) else {
                continue;
            };
            let now = at
                .get(uid.as_str())
                .map_or(Value::Null, |&s| js_number_value(s));
            if same(it.get("equipSlot"), &now) {
                continue;
            }
            it["equipSlot"] = now;
            moved = true;
        }
    }
    moved
}

fn js_number_value(n: f64) -> Value {
    if n.trunc() == n && n.abs() < 9007199254740992.0 {
        Value::from(n as i64)
    } else {
        Value::from(n)
    }
}

/// JSON values equal as `JSON.stringify` would print them, numbers compared by value.
// shortcut: key order is not compared (serde_json keeps keys sorted); a save re-ordered alone reads unmoved here
// where the JS would say moved, which only rewrites the same effects.
fn json_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| json_equal(p, q))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).is_some_and(|w| json_equal(v, w)))
        }
        _ => a == b,
    }
}

/// `sheetApplied(save, slice)`: the worn set laid on the pack and the effects made the slice's. Answers whether
/// anything moved.
pub fn sheet_applied(save: &mut Value, slice: &SheetSlice) -> bool {
    if !save.is_object() {
        return false;
    }
    let mut moved = worn_applied(save, &slice.worn);
    let fx = Value::Array(slice.fx.clone());
    let now = match save.get("activeEffects") {
        None | Some(Value::Null) => Value::Array(Vec::new()),
        Some(v) => v.clone(),
    };
    if !json_equal(&now, &fx) {
        save["activeEffects"] = fx;
        moved = true;
    }
    moved
}
