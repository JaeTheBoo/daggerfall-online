//! The JSON value tests the net laws share: what a law's `record`, `whole` and `text` helpers ask of a value read
//! off a wire or a save, with JS's own number rules (`Number.isSafeInteger`, `Number.isInteger`, UTF-16 lengths).

use serde_json::{Map, Value};

/// The largest safe integer, 2^53 - 1.
pub const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// A plain object (JS `!!v && typeof v === 'object' && !Array.isArray(v)`).
pub fn rec(v: Option<&Value>) -> Option<&Map<String, Value>> {
    v.and_then(Value::as_object)
}

/// The number a value holds, when it is a number.
pub fn n(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}

/// `Number.isInteger(v)`.
pub fn is_int(v: Option<&Value>) -> bool {
    n(v).is_some_and(|x| x.is_finite() && x.trunc() == x)
}

/// `Number.isSafeInteger(v)`.
pub fn is_safe(v: Option<&Value>) -> bool {
    n(v).is_some_and(|x| x.is_finite() && x.trunc() == x && x.abs() <= MAX_SAFE)
}

/// `Number.isSafeInteger(v) && lo <= v && v <= hi`.
pub fn whole(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    is_safe(v) && n(v).is_some_and(|x| x >= lo && x <= hi)
}

/// `Number.isInteger(v) && lo <= v && v <= hi`.
pub fn int_in(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    is_int(v) && n(v).is_some_and(|x| x >= lo && x <= hi)
}

/// `Number.isFinite(v)`.
pub fn finite(v: Option<&Value>) -> bool {
    n(v).is_some_and(f64::is_finite)
}

/// The string a value holds.
pub fn s(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

/// A string's JS `length` (UTF-16 units).
pub fn len16(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `v === undefined`.
pub fn undef(v: Option<&Value>) -> bool {
    v.is_none()
}

/// `v == null`: undefined or null.
pub fn nullish(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null))
}

/// `v === x` for a number `x`.
pub fn is_num(v: Option<&Value>, x: f64) -> bool {
    n(v) == Some(x)
}

/// `v === x` for a string `x`.
pub fn is_str(v: Option<&Value>, x: &str) -> bool {
    s(v) == Some(x)
}

/// The array a value holds.
pub fn arr(v: Option<&Value>) -> Option<&Vec<Value>> {
    v.and_then(Value::as_array)
}

/// Whether every key of `m` is one of `keys`.
pub fn only(m: &Map<String, Value>, keys: &[&str]) -> bool {
    m.keys().all(|k| keys.contains(&k.as_str()))
}

/// `Math.round`, -0 kept (`Math.round(-0.4)` is -0).
pub fn round(x: f64) -> f64 {
    if !x.is_finite() || x == 0.0 {
        return x;
    }
    let f = x.floor();
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    if r == 0.0 && x < 0.0 {
        -0.0
    } else {
        r
    }
}

/// A number as a JSON value, -0 kept.
pub fn num(x: f64) -> Value {
    serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
}
