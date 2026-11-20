//! JavaScript's loose value rules over `serde_json::Value`, for the wire shapes the peer and side modules read as
//! the JS reads them: optional chaining, `Number()`, `| 0`, truthiness and `Number.isFinite`.

use serde_json::Value;

use crate::js::to_int32;

/// `v?.[key]`: a field of an object, None for anything else (a string's or an array's named field is undefined).
pub fn get<'a>(v: Option<&'a Value>, key: &str) -> Option<&'a Value> {
    v?.as_object()?.get(key)
}

/// `v?.[i]`: an element of an array, None for anything else.
pub fn at(v: Option<&Value>, i: usize) -> Option<&Value> {
    v?.as_array()?.get(i)
}

/// ECMAScript ToNumber of a string: trimmed, empty is 0, decimal or 0x/0o/0b literals, "Infinity" signed.
pub fn str_number(s: &str) -> f64 {
    let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if t.is_empty() {
        return 0.0;
    }
    let radix = |p: &str, r: u32| {
        if p.is_empty() || !p.chars().all(|c| c.is_digit(r)) {
            return f64::NAN;
        }
        p.chars().fold(0.0, |a, c| a * f64::from(r) + f64::from(c.to_digit(r).unwrap_or(0)))
    };
    let low = t.get(..2).map(str::to_ascii_lowercase);
    match low.as_deref() {
        Some("0x") => return radix(&t[2..], 16),
        Some("0o") => return radix(&t[2..], 8),
        Some("0b") => return radix(&t[2..], 2),
        _ => {}
    }
    let (sign, body) = match t.as_bytes()[0] {
        b'-' => (-1.0, &t[1..]),
        b'+' => (1.0, &t[1..]),
        _ => (1.0, t),
    };
    if body == "Infinity" {
        return sign * f64::INFINITY;
    }
    // Rust's parser also takes "inf", "nan" and the like, which JS does not; only digits, '.', 'e' and a sign pass.
    let ok = !body.is_empty()
        && body.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'))
        && body.chars().any(|c| c.is_ascii_digit());
    if !ok {
        return f64::NAN;
    }
    body.parse::<f64>().map_or(f64::NAN, |x| sign * x)
}

/// ECMAScript ToNumber (`Number(v)`, `+v`): a missing value is undefined (NaN), null 0, booleans 0 or 1, an array
/// by its one element's text, an object NaN.
pub fn num(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => str_number(s),
        Some(Value::Array(a)) => match a.as_slice() {
            [] => 0.0,
            [one] if !one.is_array() && !one.is_object() => match one {
                Value::Null => 0.0,
                Value::Bool(_) => f64::NAN,
                _ => num(Some(one)),
            },
            [one] if one.is_array() => num(Some(one)),
            _ => f64::NAN,
        },
        Some(Value::Object(_)) => f64::NAN,
    }
}

/// `v | 0`.
pub fn int(v: Option<&Value>) -> i32 {
    to_int32(num(v))
}

/// A field's `| 0`: `v?.[key] | 0`.
pub fn int_of(v: Option<&Value>, key: &str) -> i32 {
    int(get(v, key))
}

/// JS truthiness (`!!v`).
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `Number.isFinite(v)`: Some(the number) only for a number that is finite (never a string).
pub fn finite(v: Option<&Value>) -> Option<f64> {
    v?.as_f64().filter(|x| x.is_finite())
}

/// `v == null`: missing or null.
pub fn nullish(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null))
}

/// A JS number as JSON, -0 kept; NaN and the infinities (which JSON cannot hold) as null, as `JSON.stringify` writes them.
pub fn jnum(x: f64) -> Value {
    serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
}
