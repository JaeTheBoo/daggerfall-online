//! The few JavaScript behaviours the PvP rules lean on, so the port answers as V8 does: `Math.round`, `Number.isSafeInteger`,
//! `String(n)`, `toFixed(2)`, `String(value)` of a JSON value, and `JSON.stringify(value).length`.

use serde_json::Value;

/// `Number.MAX_SAFE_INTEGER`.
pub const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// `Number.isSafeInteger(x)` for a number.
pub fn is_safe_int(x: f64) -> bool {
    x.is_finite() && x.trunc() == x && x.abs() <= MAX_SAFE
}

/// `Number.isInteger(x)` for a number.
pub fn is_int(x: f64) -> bool {
    x.is_finite() && x.trunc() == x
}

/// `Math.round(x)`: half up, -0 kept for -0 and for (-0.5, 0).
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

/// `Math.trunc(x)`.
pub fn trunc(x: f64) -> f64 {
    x.trunc()
}

/// `Math.max(a, b)` (NaN wins, +0 over -0).
pub fn max(a: f64, b: f64) -> f64 {
    dfo_motor::jsmath::max(a, b)
}

/// `Math.min(a, b)` (NaN wins, -0 over +0).
pub fn min(a: f64, b: f64) -> f64 {
    dfo_motor::jsmath::min(a, b)
}

/// `Math.ceil(x)`.
pub fn ceil(x: f64) -> f64 {
    dfo_motor::jsmath::ceil(x)
}

/// `Math.floor(x)`.
pub fn floor(x: f64) -> f64 {
    dfo_motor::jsmath::floor(x)
}

/// A JS value's truthiness (absent is undefined).
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// A number as a JSON value: a safe integer as one, any other finite number as a float, else null.
pub fn num_value(x: f64) -> Value {
    if is_safe_int(x) && !(x == 0.0 && x.is_sign_negative()) {
        Value::from(x as i64)
    } else {
        serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
    }
}

/// `String(n)` for a number, as V8 writes it.
pub fn num_str(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if x == 0.0 {
        return "0".into();
    }
    let a = x.abs();
    if (1e-6..1e21).contains(&a) {
        return format!("{x}");
    }
    // the exponent form: Rust's shortest digits, JS's sign on the exponent
    let s = format!("{x:e}");
    match s.split_once('e') {
        Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
        _ => s,
    }
}

/// `x.toFixed(2)` for a finite `x` under 1e21: the exact value rounded half away from zero, as the spec picks.
pub fn to_fixed2(x: f64) -> String {
    let a = x.abs();
    let scaled = a * 100.0;
    // a tie is exact only where the double is: then the larger is taken
    let tie = (a * 8.0).fract() == 0.0 && scaled.fract() == 0.5;
    let body = if tie { format!("{:.2}", (scaled.floor() + 1.0) / 100.0) } else { format!("{a:.2}") };
    // (-0.001).toFixed(2) is "-0.00"; (-0).toFixed(2) is "0.00"
    if x < 0.0 {
        format!("-{body}")
    } else {
        body
    }
}

/// `String(v)` for a JSON value (an array joins its items' strings with commas, null and undefined as '').
pub fn js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => {
            a.iter().map(|x| if x.is_null() { String::new() } else { js_string(x) }).collect::<Vec<_>>().join(",")
        }
        Value::Object(_) => "[object Object]".into(),
    }
}

/// `JSON.stringify(v).length`: its UTF-16 units.
pub fn json_len(v: &Value) -> usize {
    match v {
        Value::Null => 4,
        Value::Bool(b) => {
            if *b {
                4
            } else {
                5
            }
        }
        Value::Number(n) => {
            let x = n.as_f64().unwrap_or(f64::NAN);
            if x.is_finite() {
                num_str(x).len()
            } else {
                4
            }
        }
        Value::String(s) => str_json_len(s),
        Value::Array(a) => 2 + a.iter().map(json_len).sum::<usize>() + a.len().saturating_sub(1),
        Value::Object(o) => {
            2 + o.iter().map(|(k, x)| str_json_len(k) + 1 + json_len(x)).sum::<usize>() + o.len().saturating_sub(1)
        }
    }
}

fn str_json_len(s: &str) -> usize {
    2 + s
        .chars()
        .map(|c| match c {
            '"' | '\\' | '\u{8}' | '\u{c}' | '\n' | '\r' | '\t' => 2,
            c if (c as u32) < 0x20 => 6,
            c => c.len_utf16(),
        })
        .sum::<usize>()
}

/// A JSON value's number, or NaN for anything else (the JS's `Number.isFinite` and friends then answer false).
pub fn num_of(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_as_v8() {
        assert_eq!(round(0.49999999999999994), 0.0);
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert!(round(-0.4).is_sign_negative());
    }

    #[test]
    fn strings_as_v8() {
        assert_eq!(num_str(1e21), "1e+21");
        assert_eq!(num_str(1e-7), "1e-7");
        assert_eq!(num_str(0.5), "0.5");
        assert_eq!(to_fixed2(0.125), "0.13");
        assert_eq!(to_fixed2(150.79644737231007), "150.80");
        assert_eq!(json_len(&serde_json::json!({"a": [1, null, "é"]})), 18);
    }
}
