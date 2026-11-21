//! The JavaScript value rules the bounty and hunt ports read untrusted JSON with: truthiness, `Number.isSafeInteger`
//! on a value, string lengths in UTF-16 units and `Number(string)`.

use serde_json::Value;

pub use dfo_travel::js::{is_safe_integer, num_str, round, to_int32, to_uint32};

/// JavaScript truthiness of a JSON value.
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// The value as a number when it is one (`typeof v === 'number'`).
pub fn number(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}

/// `Number(v)` on a JSON value (absent is NaN): an array reads as its one element's string, an object as NaN.
pub fn to_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => number_of_str(s),
        Some(Value::Array(a)) => match a.as_slice() {
            [] | [Value::Null] => 0.0,
            [Value::Number(n)] => n.as_f64().unwrap_or(f64::NAN),
            [Value::String(s)] => number_of_str(s),
            _ => f64::NAN,
        },
        Some(Value::Object(_)) => f64::NAN,
    }
}

/// `Number.isSafeInteger(v)` on a JSON value.
pub fn safe_int(v: Option<&Value>) -> Option<i64> {
    number(v).filter(|x| is_safe_integer(*x)).map(|x| x as i64)
}

/// `v === n` for a number `n`.
pub fn is_num(v: Option<&Value>, n: f64) -> bool {
    number(v) == Some(n)
}

/// A string's `.length` (UTF-16 units).
pub fn len16(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `s.slice(0, n)` in UTF-16 units (a split pair is replaced, as Rust cannot hold half of one).
pub fn slice16(s: &str, n: usize) -> String {
    let u: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&u)
}

/// `Number(s)` for a string: whitespace trimmed, empty is 0, hex/octal/binary prefixes, `Infinity`, else a decimal.
pub fn number_of_str(s: &str) -> f64 {
    let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if t.is_empty() {
        return 0.0;
    }
    let radix = |p: &str, r: u32| u64::from_str_radix(p, r).map_or(f64::NAN, |x| x as f64);
    if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return radix(h, 16);
    }
    if let Some(o) = t.strip_prefix("0o").or_else(|| t.strip_prefix("0O")) {
        return radix(o, 8);
    }
    if let Some(b) = t.strip_prefix("0b").or_else(|| t.strip_prefix("0B")) {
        return radix(b, 2);
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    if t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-')) {
        t.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// `String(v)` for the values a pose or a save carries (strings, numbers, null).
pub fn string_of(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Array(_)) => String::new(),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// An array's items, or none.
pub fn items(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_of_str_reads_as_js() {
        assert_eq!(number_of_str(""), 0.0);
        assert_eq!(number_of_str(" 12 "), 12.0);
        assert_eq!(number_of_str("0x10"), 16.0);
        assert!(number_of_str("inf").is_nan());
        assert!(number_of_str("12abc").is_nan());
        assert_eq!(slice16("ab\u{1F600}c", 3), "ab\u{FFFD}");
    }

    #[test]
    fn to_number_reads_as_js() {
        use serde_json::json;
        assert!(to_number(None).is_nan());
        assert_eq!(to_number(Some(&json!(null))), 0.0);
        assert_eq!(to_number(Some(&json!([null]))), 0.0);
        assert!(to_number(Some(&json!([true]))).is_nan());
        assert_eq!(to_number(Some(&json!(["7"]))), 7.0);
        assert!(to_number(Some(&json!([1, 2]))).is_nan());
        assert!(to_number(Some(&json!({}))).is_nan());
    }
}
