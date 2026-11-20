//! The few JavaScript number and value rules the wild zone's code leans on, written once.

use serde_json::Value;

/// `x | 0`: ToInt32.
pub fn to_int32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    let t = x.trunc();
    let m = t.rem_euclid(4_294_967_296.0);
    (m as u64 as u32) as i32
}

/// `x >>> 0`: ToUint32.
pub fn to_uint32(x: f64) -> u32 {
    to_int32(x) as u32
}

/// `Math.round(x)`: floor(x + 0.5), keeping -0 for -0.5 <= x <= -0.
pub fn round(x: f64) -> f64 {
    if !x.is_finite() || x == 0.0 {
        return x;
    }
    if (-0.5..0.0).contains(&x) {
        return -0.0;
    }
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// `String(n)` for a number: integers plainly, NaN and the infinities by name.
pub fn num_str(n: f64) -> String {
    if n.is_nan() {
        "NaN".into()
    } else if n.is_infinite() {
        if n > 0.0 { "Infinity" } else { "-Infinity" }.into()
    } else if n == n.trunc() && n.abs() < 1e21 {
        format!("{}", n as i128)
    } else {
        // shortcut: Rust's shortest round-trip form, which differs from V8's for exponents; every caller passes integers.
        format!("{n}")
    }
}

/// `Number(n).toLocaleString('en-US')` for an integer: grouped by commas.
pub fn en_us(n: f64) -> String {
    if !n.is_finite() || n != n.trunc() {
        // shortcut: no fraction rounding; every caller passes whole gold.
        return num_str(n);
    }
    let s = format!("{}", (n.abs()) as u128);
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0.0 {
        format!("-{out}")
    } else {
        out
    }
}

/// An English cardinal plural: `one` for exactly 1.
pub fn plural(n: f64, one: &str, other: &str) -> String {
    if n == 1.0 { one } else { other }.replace('#', &num_str(n))
}

/// `Number(v)` of a JSON value (undefined is `None`).
pub fn to_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else if t == "Infinity" || t == "+Infinity" {
                f64::INFINITY
            } else if t == "-Infinity" {
                f64::NEG_INFINITY
            } else if t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E')) {
                t.parse().unwrap_or(f64::NAN)
            } else {
                f64::NAN
            }
        }
        Some(Value::Array(a)) => match a.len() {
            0 => 0.0,
            1 => match &a[0] {
                Value::Array(_) | Value::Object(_) => f64::NAN,
                x => to_number(Some(x)),
            },
            _ => f64::NAN,
        },
        Some(Value::Object(_)) => f64::NAN,
    }
}

/// A JSON value's number, when it is one.
pub fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}

/// JavaScript truthiness of a JSON value (undefined is `None`).
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `a === b` over two fields that may be missing (both missing is equal).
pub fn strict_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(x @ (Value::Null | Value::Bool(_) | Value::String(_))), Some(y)) => x == y,
        // two objects or arrays are equal only as the same reference, which a JSON value never shares
        _ => false,
    }
}

/// `Number.isSafeInteger(v)`.
pub fn safe_int(v: Option<&Value>) -> Option<f64> {
    num(v).filter(|x| x.trunc() == *x && x.abs() <= 9_007_199_254_740_991.0)
}

/// A non-empty string field, or `None`.
pub fn text(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// A number as a JSON value: an integer when it is one (so it serialises as JavaScript would).
pub fn jnum(x: f64) -> Value {
    if x == x.trunc() && x.abs() <= 9_007_199_254_740_991.0 && !(x == 0.0 && x.is_sign_negative()) {
        Value::from(x as i64)
    } else {
        serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
    }
}

/// `JSON.stringify(v).length`: UTF-16 code units.
pub fn json_len(v: &Value) -> usize {
    // shortcut: serde_json's float text, which differs from V8's past 1e21 or below 1e-6; items carry neither.
    serde_json::to_string(v).map_or(0, |s| s.encode_utf16().count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn int32_and_round() {
        assert_eq!(to_int32(4_294_967_295.0), -1);
        assert_eq!(to_int32(-1.5), -1);
        assert_eq!(to_int32(2_147_483_648.0), -2_147_483_648);
        assert_eq!(to_uint32(-7.0), 4_294_967_289);
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert!(round(-0.2).is_sign_negative());
        assert_eq!(en_us(1_234_567.0), "1,234,567");
        assert_eq!(en_us(-1000.0), "-1,000");
        assert_eq!(en_us(999.0), "999");
    }
}
