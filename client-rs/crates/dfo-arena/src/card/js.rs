//! The few JavaScript value rules the card port reads loose JSON by (the relay's frames, a save's records): truthiness,
//! `Number.isInteger`, `Number.isSafeInteger`, `Number(x)`, `===`, and V8's `Math.round`.

use serde_json::{Map, Value};

/// The largest safe integer, `Number.MAX_SAFE_INTEGER`.
pub const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// JS truthiness of a JSON value (`undefined` is `None`).
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `Number.isInteger(x)` for an f64.
pub fn is_integer(x: f64) -> bool {
    x.is_finite() && x.trunc() == x
}

/// `Number.isSafeInteger(x)` for an f64.
pub fn is_safe_integer(x: f64) -> bool {
    is_integer(x) && x.abs() <= MAX_SAFE
}

/// The value as a JS number when it is one (`typeof x === 'number'`).
pub fn as_num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}

/// `Number.isInteger(v)` for a JSON value.
pub fn int_of(v: Option<&Value>) -> Option<f64> {
    as_num(v).filter(|x| is_integer(*x))
}

/// `Number.isSafeInteger(v)` for a JSON value.
pub fn safe_int_of(v: Option<&Value>) -> Option<f64> {
    as_num(v).filter(|x| is_safe_integer(*x))
}

/// `Number(v)` (ToNumber): `undefined` NaN, `null` 0, booleans 0/1, a string by JS's numeric grammar, objects NaN.
/// shortcut: an array of one number ("[5]" is 5 in JS) reads as NaN here; no card rule is handed one.
pub fn to_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => string_to_number(s),
        Some(_) => f64::NAN,
    }
}

/// JS's StringToNumber: trimmed; empty is 0; `Infinity`; `0x`/`0o`/`0b` integers; else a decimal literal.
pub fn string_to_number(s: &str) -> f64 {
    let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    for (p, radix) in [("0x", 16), ("0X", 16), ("0o", 8), ("0O", 8), ("0b", 2), ("0B", 2)] {
        if let Some(rest) = t.strip_prefix(p) {
            if rest.is_empty() || !rest.chars().all(|c| c.is_digit(radix)) {
                return f64::NAN;
            }
            return rest.chars().fold(0.0, |a, c| a * f64::from(radix) + f64::from(c.to_digit(radix).unwrap_or(0)));
        }
    }
    let ok = t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'));
    if !ok {
        return f64::NAN;
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// `a === b` between two JSON values (`None` is `undefined`); objects and arrays are never the same object here.
pub fn strict_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Null), Some(Value::Null)) => true,
        (Some(Value::Bool(x)), Some(Value::Bool(y))) => x == y,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(Value::String(x)), Some(Value::String(y))) => x == y,
        _ => false,
    }
}

/// V8's `Math.round`: up from the ceiling's half, keeping -0 and NaN.
pub fn round(x: f64) -> f64 {
    if !x.is_finite() || x == 0.0 {
        return x;
    }
    let c = x.ceil();
    let r = if c - 0.5 > x { c - 1.0 } else { c };
    if r == 0.0 && x < 0.0 {
        -0.0
    } else {
        r
    }
}

/// A JS number as JSON: an integer when it is one (JSON.stringify writes -0 as 0), else a float; NaN and the
/// infinities as `null`, as JSON.stringify writes them.
pub fn num(x: f64) -> Value {
    if is_safe_integer(x) {
        Value::from(x as i64)
    } else {
        serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
    }
}

/// The object a JSON value is, if it is one.
pub fn obj(v: Option<&Value>) -> Option<&Map<String, Value>> {
    v.and_then(Value::as_object)
}

/// `Object.keys(o)` in JS's order: array-index keys ascending, then the rest as stored.
/// shortcut: serde_json keeps no insertion order (no `preserve_order`), so "the rest" come sorted; upgrade if a card
/// rule ever depends on the order of non-index keys.
pub fn keys_js_order(o: &Map<String, Value>) -> Vec<&String> {
    let index = |k: &str| -> Option<u32> {
        if k == "0" || (!k.starts_with('0') && !k.is_empty() && k.chars().all(|c| c.is_ascii_digit())) {
            k.parse::<u32>().ok().filter(|n| *n != u32::MAX)
        } else {
            None
        }
    };
    let mut idx: Vec<(u32, &String)> = o.keys().filter_map(|k| index(k).map(|n| (n, k))).collect();
    idx.sort_by_key(|p| p.0);
    let mut out: Vec<&String> = idx.into_iter().map(|p| p.1).collect();
    out.extend(o.keys().filter(|k| index(k).is_none()));
    out
}
