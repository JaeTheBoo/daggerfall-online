//! JavaScript's own tests on a parsed JSON value, as the readers in `src/net/gsWire.js` use them.
//!
//! The JS readers take `any` and ask of it what JS asks: `Number.isSafeInteger`, `x == null`, `x === undefined`,
//! `typeof x === 'object'`, a string's `.length` in UTF-16 units, a `Set`'s idea of two values being the same. Each
//! helper here is one of those, so a reader in Rust reads line for line like its JS.

use serde_json::Value;

/// `Number.MAX_SAFE_INTEGER`.
pub const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// `obj.key` for a JSON object; `undefined` (None) for anything else, as a missing property is.
pub fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object().and_then(|o| o.get(key))
}

/// `x == null`: missing or null.
pub fn nullish(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null))
}

/// The value of a number, or None for anything else. JSON holds no NaN or Infinity, so every number is finite.
pub fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}

/// `Number.isFinite(x)`.
pub fn finite(v: Option<&Value>) -> bool {
    num(v).is_some()
}

/// `Number.isInteger(x)`.
pub fn integer(v: Option<&Value>) -> bool {
    num(v).is_some_and(|n| n.fract() == 0.0)
}

/// `Number.isSafeInteger(x)`.
pub fn safe_integer(v: Option<&Value>) -> bool {
    num(v).is_some_and(|n| n.fract() == 0.0 && n.abs() <= MAX_SAFE)
}

/// gsWire.js `count`: a safe integer, 0 or more.
pub fn count(v: Option<&Value>) -> bool {
    safe_integer(v) && num(v).is_some_and(|n| n >= 0.0)
}

/// `x === n` for a number `n`.
pub fn is(v: Option<&Value>, n: f64) -> bool {
    num(v) == Some(n)
}

/// JS truthiness of a value that is there; `undefined` is falsy.
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `typeof x === 'object'` with `x` truthy: an object or an array.
pub fn object_like(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Object(_) | Value::Array(_)))
}

/// The string, where it is one.
pub fn string(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

/// The array, where it is one.
pub fn array(v: Option<&Value>) -> Option<&Vec<Value>> {
    v.and_then(Value::as_array)
}

/// A string's `.length`: its UTF-16 code units.
pub fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// SameValueZero between two values in a `Set` or `.includes`: numbers by value, strings by text, other primitives by
/// value, and an object or an array only ever the same as itself, which two parsed entries never are.
pub fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::String(x), Value::String(y)) => x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Null, Value::Null) => true,
        _ => false,
    }
}

/// `new Set(list).size === list.length`.
pub fn unique(list: &[Value]) -> bool {
    list.iter()
        .enumerate()
        .all(|(i, a)| list[..i].iter().all(|b| !same(a, b)))
}

/// `list.includes(v)` for a list of numbers.
pub fn among(v: Option<&Value>, list: &[f64]) -> bool {
    num(v).is_some_and(|n| list.contains(&n))
}

/// `list.includes(v)` for a list of strings.
pub fn among_str(v: Option<&Value>, list: &[&str]) -> bool {
    string(v).is_some_and(|s| list.contains(&s))
}

/// `String(v)`: what a reader passes through a regular expression, and what a spell's key hashes.
pub fn js_string(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => n.as_f64().map_or_else(|| n.to_string(), js_number),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a
            .iter()
            .map(|e| {
                if e.is_null() {
                    String::new()
                } else {
                    js_string(Some(e))
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// Whether `s` is `lo..=hi` characters, each passing `ok` (a regular expression's `^[class]{lo,hi}$`).
pub fn run_of(s: &str, lo: usize, hi: usize, ok: impl Fn(char) -> bool) -> bool {
    let n = s.chars().count();
    n >= lo && n <= hi && s.chars().all(ok)
}

/// `\d{lo,hi}` with JS's ASCII digits.
pub fn digits(s: &str, lo: usize, hi: usize) -> bool {
    run_of(s, lo, hi, |c| c.is_ascii_digit())
}

/// `[0-9a-f]{16}`: an item's id, a file's mark.
pub fn hex16(s: &str) -> bool {
    run_of(s, 16, 16, |c| {
        c.is_ascii_digit() || ('a'..='f').contains(&c)
    })
}

/// `\w`: `[A-Za-z0-9_]`.
pub fn word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `/[\u0000-\u001f\u007f]/.test(s)`.
pub fn has_control(s: &str) -> bool {
    s.chars().any(|c| (c as u32) < 0x20 || c as u32 == 0x7f)
}

/// The characters JS `String.prototype.trim` and `\s` take as whitespace (WhiteSpace and LineTerminator). Rust's
/// `char::is_whitespace` differs: it takes U+0085 and leaves U+FEFF.
pub fn js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// `Math.hypot(a, b, c)` as V8 computes it: scaled by the largest, summed with Kahan's compensation. Chained
/// `f64::hypot` rounds differently, which moves a verdict at an aim's length bound.
pub fn js_hypot(parts: &[f64]) -> f64 {
    let max = parts.iter().fold(0.0_f64, |m, p| m.max(p.abs()));
    if max == 0.0 || max.is_infinite() {
        return max;
    }
    let (mut sum, mut compensation) = (0.0_f64, 0.0_f64);
    for p in parts {
        let n = p.abs() / max;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    sum.sqrt() * max
}

/// `String(n)` for a finite number: the shortest digits that read back as `n`, written as Number::toString writes them
/// (plain from 1e-7 up to 1e21, exponent form outside).
pub fn js_number(n: f64) -> String {
    if n == 0.0 {
        return "0".into();
    }
    if !n.is_finite() {
        return if n.is_nan() {
            "NaN"
        } else if n > 0.0 {
            "Infinity"
        } else {
            "-Infinity"
        }
        .into();
    }
    let sci = format!("{:e}", n.abs());
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let k = digits.len() as i64;
    let point = exp.parse::<i64>().unwrap_or(0) + 1;
    let body = if k <= point && point <= 21 {
        format!("{digits}{}", "0".repeat((point - k) as usize))
    } else if 0 < point && point <= 21 {
        format!(
            "{}.{}",
            &digits[..point as usize],
            &digits[point as usize..]
        )
    } else if -6 < point && point <= 0 {
        format!("0.{}{digits}", "0".repeat((-point) as usize))
    } else {
        let e = point - 1;
        let sign = if e < 0 { '-' } else { '+' };
        let tail = if k > 1 {
            format!(".{}", &digits[1..])
        } else {
            String::new()
        };
        format!("{}{tail}e{sign}{}", &digits[..1], e.abs())
    };
    if n < 0.0 {
        format!("-{body}")
    } else {
        body
    }
}

/// JS `ToNumber` on a parsed JSON value, as `x >= 0` applies it. NaN where JS gets NaN.
pub fn to_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => string_to_number(s),
        Some(v @ Value::Array(_)) => string_to_number(&js_string(Some(v))),
        Some(Value::Object(_)) => f64::NAN,
    }
}

/// JS `StringToNumber`: trimmed, empty is 0; a decimal literal, `Infinity`, or a `0x`/`0o`/`0b` integer.
fn string_to_number(s: &str) -> f64 {
    let t = s.trim_matches(js_space);
    if t.is_empty() {
        return 0.0;
    }
    for (head, radix) in [
        ("0x", 16),
        ("0X", 16),
        ("0o", 8),
        ("0O", 8),
        ("0b", 2),
        ("0B", 2),
    ] {
        if let Some(d) = t.strip_prefix(head) {
            if d.is_empty() || !d.chars().all(|c| c.is_digit(radix)) {
                return f64::NAN;
            }
            return d.chars().fold(0.0, |n, c| {
                n * f64::from(radix) + f64::from(c.to_digit(radix).unwrap_or(0))
            });
        }
    }
    let unsigned = t.strip_prefix(['+', '-']).unwrap_or(t);
    if unsigned == "Infinity" {
        return if t.starts_with('-') {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    // Rust's parser also takes "inf" and "nan"; JS takes only digits, one point and one exponent.
    let (mant, exp) = match unsigned.find(['e', 'E']) {
        Some(i) => (&unsigned[..i], Some(&unsigned[i + 1..])),
        None => (unsigned, None),
    };
    let mant_ok = mant.chars().filter(|&c| c == '.').count() <= 1
        && mant.chars().all(|c| c.is_ascii_digit() || c == '.')
        && mant.chars().any(|c| c.is_ascii_digit());
    let exp_ok = exp.is_none_or(|e| {
        let d = e.strip_prefix(['+', '-']).unwrap_or(e);
        !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())
    });
    if mant_ok && exp_ok {
        t.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// A number made a whole one where it is one, as `JSON.stringify` writes it: a reader's output and a frame encoded
/// here then compare equal to the JS's whatever form serde_json parsed them in.
pub fn normalize(v: &Value) -> Value {
    match v {
        Value::Number(n) => match n.as_f64() {
            Some(f) if f.fract() == 0.0 && f.abs() <= MAX_SAFE && !n.is_i64() && !n.is_u64() => {
                Value::from(f as i64)
            }
            _ => v.clone(),
        },
        Value::Array(a) => Value::Array(a.iter().map(normalize).collect()),
        Value::Object(o) => {
            Value::Object(o.iter().map(|(k, v)| (k.clone(), normalize(v))).collect())
        }
        _ => v.clone(),
    }
}

/// Whether two values are the same JSON as JS reads it: numbers by value, so `1` and `1.0` are one.
pub fn js_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(a, b)| js_eq(a, b))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| js_eq(v, w)))
        }
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn numbers_read_as_js_reads_them() {
        assert!(count(Some(&json!(3))) && count(Some(&json!(3.0))) && !count(Some(&json!(-1))));
        assert!(!count(Some(&json!(1.5))) && !count(Some(&json!(9007199254740992u64))));
        assert!(nullish(None) && nullish(Some(&Value::Null)) && !nullish(Some(&json!(0))));
        assert!(unique(&[json!(1), json!(1.5), json!("1")]) && !unique(&[json!(2), json!(2.0)]));
        assert!(unique(&[json!({}), json!({})]));
        assert_eq!(js_string(Some(&json!(["loot:1"]))), "loot:1");
        assert_eq!(js_len("ü😀"), 3);
        assert!(js_eq(&json!({"a": [1, 2.0]}), &json!({"a": [1.0, 2]})));
        assert!(!js_space('\u{85}') && js_space('\u{feff}') && js_space('\u{3000}'));
        for (n, text) in [
            (1e-7, "1e-7"),
            (1e21, "1e+21"),
            (1.5e-6, "0.0000015"),
            (123.25, "123.25"),
            (-0.5, "-0.5"),
        ] {
            assert_eq!(js_number(n), text);
        }
        assert_eq!(js_number(1e20), "100000000000000000000");
        assert_eq!(js_number(1.2345e22), "1.2345e+22");
        assert_eq!(js_string(Some(&json!([1.0, 2.5]))), "1,2.5");
        for (s, n) in [
            (" 1 ", 1.0),
            ("", 0.0),
            ("0x10", 16.0),
            ("-Infinity", f64::NEG_INFINITY),
            ("1e3", 1000.0),
        ] {
            assert_eq!(to_number(Some(&json!(s))), n);
        }
        for s in ["inf", "nan", "1_0", "-0x1", "e5", "1e", "abc"] {
            assert!(to_number(Some(&json!(s))).is_nan(), "{s}");
        }
        assert_eq!(to_number(Some(&json!([]))), 0.0);
        // Math.hypot(0.6429636701745228, 0.9611474871526476, -0.9554021283082104) in node.
        assert_eq!(
            js_hypot(&[0.6429636701745228, 0.9611474871526476, -0.9554021283082104]),
            1.5
        );
    }
}
