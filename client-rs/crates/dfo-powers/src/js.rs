//! The crate's one shared-helpers file: JavaScript's number and string rules where Rust's differ. The math itself
//! (sin, cos, hypot, pow) comes from `dfo_motor::jsmath`, the V8 port, so results match bit for bit.

pub use dfo_motor::jsmath;

pub use dfo_js::round;

pub use dfo_js::to_int32;

pub use dfo_js::to_uint32;

/// `Number.isInteger`.
pub fn is_integer(x: f64) -> bool {
    x.is_finite() && x.trunc() == x
}

/// `Number.isSafeInteger`.
pub fn is_safe_integer(x: f64) -> bool {
    is_integer(x) && x.abs() <= 9_007_199_254_740_991.0
}

pub use dfo_js::num_str;

/// `Math.max(lo, Math.min(hi, x))` with JavaScript's NaN rule: a NaN anywhere gives NaN.
pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    jsmath::max(lo, jsmath::min(hi, x))
}

pub use dfo_js::trim;

/// A string's length in UTF-16 units, as `s.length` counts it.
pub fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `s.slice(0, n)` in UTF-16 units; a cut through a surrogate pair keeps the lone half as U+FFFD.
pub fn js_slice(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
}

/// `Number(s)` for a string: JS whitespace trimmed, empty is 0, decimal with sign and exponent, `Infinity`, and the
/// `0x`/`0o`/`0b` forms; anything else is NaN.
pub fn number(s: &str) -> f64 {
    let t = trim(s);
    if t.is_empty() {
        return 0.0;
    }
    for (p, radix) in [("0x", 16), ("0X", 16), ("0o", 8), ("0O", 8), ("0b", 2), ("0B", 2)] {
        if let Some(d) = t.strip_prefix(p) {
            if d.is_empty() || !d.chars().all(|c| c.is_digit(radix)) {
                return f64::NAN;
            }
            return d.chars().fold(0.0, |n, c| n * f64::from(radix) + f64::from(c.to_digit(radix).unwrap_or(0)));
        }
    }
    let body = t.strip_prefix(['+', '-']).unwrap_or(t);
    let sign = if t.starts_with('-') { -1.0 } else { 1.0 };
    if body == "Infinity" {
        return sign * f64::INFINITY;
    }
    // Rust's parser also takes "inf", "nan" and "infinity"; JS takes only digits, a point and an exponent.
    if !body.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-')) {
        return f64::NAN;
    }
    t.parse().unwrap_or(f64::NAN)
}

/// JS truthiness of a JSON value (`if (v)`).
pub fn truthy(v: &serde_json::Value) -> bool {
    use serde_json::Value;
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `String(v)` for a JSON value: a template literal's `${v}`.
pub fn js_string(v: &serde_json::Value) -> String {
    use serde_json::Value;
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

/// `JSON.stringify(v)` as V8 writes it: numbers as JS prints them (NaN and the infinities as `null`), keys in order.
pub fn js_stringify(v: &serde_json::Value) -> String {
    use serde_json::Value;
    match v {
        Value::Number(n) => {
            let x = n.as_f64().unwrap_or(f64::NAN);
            if x.is_finite() {
                num_str(x)
            } else {
                "null".into()
            }
        }
        Value::Array(a) => format!("[{}]", a.iter().map(js_stringify).collect::<Vec<_>>().join(",")),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, x)| format!("{}:{}", Value::String(k.clone()), js_stringify(x)))
                .collect::<Vec<_>>()
                .join(",")
        ),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_number_rules() {
        assert!(round(-0.4).is_sign_negative());
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(to_int32(4_294_967_297.0), 1);
        assert_eq!(num_str(-0.0), "0");
        assert_eq!(num_str(1e21), "1e+21");
        assert_eq!(num_str(-1.5e-7), "-1.5e-7");
        assert_eq!(num_str(0.000001), "0.000001");
        assert!(clamp(f64::NAN, 0.0, 1.0).is_nan());
        assert_eq!(trim(" a\u{feff}"), "a");
        assert_eq!(js_len("a😀"), 3);
        assert_eq!(js_slice("a😀", 2), "a\u{fffd}");
        assert_eq!(number(" 0x1f "), 31.0);
        assert!(number("inf").is_nan());
        assert_eq!(number("-2e1"), -20.0);
        assert!(number("1.").eq(&1.0));
    }
}
