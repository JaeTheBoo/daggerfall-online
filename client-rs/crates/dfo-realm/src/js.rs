//! The crate's one shared-helpers file: the JavaScript value rules the realm ports read loose JSON by (saves, settings,
//! the relay's frames), as V8 answers them. Math that must match V8 bit for bit (sin, cos, hypot ...) comes from
//! `dfo_motor::jsmath`, never from here.

use serde_json::{Map, Value};

/// `Number.MAX_SAFE_INTEGER`.
pub const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// JS truthiness of a value (`None` is `undefined`).
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `Number.isInteger(x)`.
pub fn is_integer(x: f64) -> bool {
    x.is_finite() && x.trunc() == x
}

/// `Number.isSafeInteger(x)`.
pub fn is_safe_integer(x: f64) -> bool {
    is_integer(x) && x.abs() <= MAX_SAFE
}

/// `Number.isFinite(v)`: only a number that is finite (no coercion).
pub fn finite_num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite())
}

/// `Number(v)` (`undefined` is NaN, `null` is 0, a string by JS's rules, an array or object NaN unless it is `[]`
/// or a one-element array whose string is a number).
pub fn to_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => string_to_number(s),
        Some(Value::Array(_)) => string_to_number(&to_js_string(v)),
        Some(_) => f64::NAN,
    }
}

/// `Number(s)` for a string: trimmed, empty is 0, hex/octal/binary prefixes, `Infinity`, else a decimal or NaN.
pub fn string_to_number(s: &str) -> f64 {
    let t = trim(s);
    if t.is_empty() {
        return 0.0;
    }
    let radix = |p: &str, r: u32| -> Option<f64> {
        let d = t.strip_prefix(p).or_else(|| t.strip_prefix(&p.to_uppercase()))?;
        if d.is_empty() || !d.chars().all(|c| c.is_digit(r)) {
            return Some(f64::NAN);
        }
        Some(d.chars().fold(0.0, |acc, c| acc * f64::from(r) + f64::from(c.to_digit(r).unwrap_or(0))))
    };
    for (p, r) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if let Some(x) = radix(p, r) {
            return x;
        }
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    let ok = t.chars().all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E'));
    if !ok || t.contains("inf") || t.contains("nan") {
        return f64::NAN;
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// Whether `c` is JS white space or a line terminator (what `trim()` and `Number()` strip).
pub fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

/// `s.trim()`.
pub fn trim(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// V8's `Math.round`: up from the half, keeping -0 and NaN.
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

/// `Math.trunc`, keeping -0.
pub fn trunc(x: f64) -> f64 {
    x.trunc()
}

/// `Math.sign`.
pub fn sign(x: f64) -> f64 {
    if x.is_nan() || x == 0.0 {
        x
    } else if x > 0.0 {
        1.0
    } else {
        -1.0
    }
}

/// ToInt32 (`x | 0`).
pub fn to_int32(x: f64) -> i32 {
    to_uint32(x) as i32
}

/// ToUint32 (`x >>> 0`).
pub fn to_uint32(x: f64) -> u32 {
    if !x.is_finite() {
        return 0;
    }
    let m = x.trunc().rem_euclid(4_294_967_296.0);
    m as u32
}

/// `Math.imul(a, b)`.
pub fn imul(a: f64, b: f64) -> i32 {
    to_int32(a).wrapping_mul(to_int32(b))
}

/// A JS number as JSON: an integer when it is a safe one, else a float (-0 stays a float -0, so a reader can tell it;
/// JSON.stringify would write 0); NaN and the infinities as `null`, as JSON.stringify writes them.
pub fn num(x: f64) -> Value {
    if is_safe_integer(x) && !(x == 0.0 && x.is_sign_negative()) {
        Value::from(x as i64)
    } else {
        serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
    }
}

/// The object a value is, if it is one.
pub fn obj(v: Option<&Value>) -> Option<&Map<String, Value>> {
    v.and_then(Value::as_object)
}

/// JS `Number.prototype.toString()` (radix 10): the shortest digits that read back, in JS's fixed or exponent form.
pub fn num_to_string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x == 0.0 {
        return "0".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    let neg = x < 0.0;
    // Rust's `{:e}` writes the shortest round-trip digits, as V8's does.
    let e = format!("{:e}", x.abs());
    let (mant, exp) = e.split_once('e').unwrap_or((&e, "0"));
    let digits: String = mant.chars().filter(char::is_ascii_digit).collect();
    let k = digits.len() as i32;
    let n = exp.parse::<i32>().unwrap_or(0) + 1;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let sign = if n - 1 < 0 { '-' } else { '+' };
        let tail = if k == 1 { String::new() } else { format!(".{}", &digits[1..]) };
        format!("{}{tail}e{sign}{}", &digits[..1], (n - 1).abs())
    };
    if neg {
        format!("-{body}")
    } else {
        body
    }
}

/// `String(v)` (`None` is `"undefined"`); an array joins its items with commas, an object is `[object Object]`.
pub fn to_js_string(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => num_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| if x.is_null() { String::new() } else { to_js_string(Some(x)) })
            .collect::<Vec<_>>()
            .join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// `a === b` over JSON values: numbers by value (1 and 1.0 are one number), an object or array never equal to another.
pub fn strict_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(_) | Value::Object(_), _) => false,
        _ => a == b,
    }
}

/// `JSON.stringify(v)`: as serde writes it, but a number in JS's own form (-0 as `0`, `1e+21`, NaN and the
/// infinities as `null`).
pub fn stringify(v: &Value) -> String {
    let mut out = String::new();
    write_json(v, &mut out);
    out
}

fn write_json(v: &Value, out: &mut String) {
    match v {
        Value::Number(n) => match n.as_f64() {
            Some(x) if x.is_finite() => out.push_str(&num_to_string(x)),
            _ => out.push_str("null"),
        },
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(x, out);
            }
            out.push(']');
        }
        Value::Object(m) => {
            out.push('{');
            for (i, (k, x)) in m.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&Value::from(k.as_str()).to_string());
                out.push(':');
                write_json(x, out);
            }
            out.push('}');
        }
        other => out.push_str(&other.to_string()),
    }
}

/// `typeof v === 'string'` and its text.
pub fn as_str(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

/// `v.length` of a JS string: its UTF-16 code units.
pub fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `s.slice(0, n)` on UTF-16 code units (a split surrogate pair keeps its half, as `String.fromCharCode` would).
pub fn utf16_slice(s: &str, start: usize, end: usize) -> String {
    let u: Vec<u16> = s.encode_utf16().collect();
    let end = end.min(u.len());
    let start = start.min(end);
    String::from_utf16_lossy(&u[start..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_strings_match_js() {
        assert_eq!(num_to_string(1.0), "1");
        assert_eq!(num_to_string(-0.0), "0");
        assert_eq!(num_to_string(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(num_to_string(1e21), "1e+21");
        assert_eq!(num_to_string(123456789012345680000.0), "123456789012345680000");
        assert_eq!(num_to_string(0.000001), "0.000001");
        assert_eq!(num_to_string(1e-7), "1e-7");
        assert_eq!(num_to_string(-1.5e-7), "-1.5e-7");
        assert_eq!(num_to_string(2.5), "2.5");
    }

    #[test]
    fn rounding_and_ints_match_js() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert!(round(-0.4).is_sign_negative());
        assert_eq!(to_int32(4_294_967_295.0), -1);
        assert_eq!(imul(0xffff_ffff_u32 as f64, 5.0), -5);
        assert_eq!(string_to_number(" 0x1f "), 31.0);
        assert!(string_to_number("12px").is_nan());
        assert_eq!(string_to_number(""), 0.0);
        assert_eq!(stringify(&serde_json::json!({"a": [-0.0, 1e21, 2.5, "x"]})), r#"{"a":[0,1e+21,2.5,"x"]}"#);
        assert!(string_to_number("\u{85} 1").is_nan());
        assert_eq!(to_number(Some(&serde_json::json!([null]))), 0.0);
        assert_eq!(to_number(Some(&serde_json::json!([[7]]))), 7.0);
    }
}
