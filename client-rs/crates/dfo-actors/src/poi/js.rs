//! The JS value rules the POI laws lean on, over `serde_json::Value`: a field read (absent is `undefined`), truthiness,
//! a string's length in UTF-16 units, `String.prototype.trim`, `Number(v)`, strict equality and `JSON.stringify`.
//!
//! Key order: JS lists an object's index-like keys first, in number order, then the rest in insertion order. Without
//! serde_json's `preserve_order` a map iterates its keys sorted, so the rest come sorted; a workspace build turns
//! `preserve_order` on through other crates, and then the order is the JS's.

use serde_json::{Map, Value};

/// `o[k]` for an object (absent: `None`, the JS `undefined`). An array or a primitive has no named field.
pub fn get<'a>(o: Option<&'a Value>, k: &str) -> Option<&'a Value> {
    match o? {
        Value::Object(m) => m.get(k),
        _ => None,
    }
}

/// `typeof v === 'object' && v !== null`: an object or an array.
pub fn object_like(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Object(_) | Value::Array(_)))
}

/// JS truthiness; `undefined` is falsy.
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `v` when it is a JS number.
pub fn number(v: Option<&Value>) -> Option<f64> {
    match v {
        Some(Value::Number(n)) => n.as_f64(),
        _ => None,
    }
}

/// `v` when it is a string.
pub fn string(v: Option<&Value>) -> Option<&str> {
    match v {
        Some(Value::String(s)) => Some(s),
        _ => None,
    }
}

/// A number as a fixture-comparable value.
pub fn num(x: f64) -> Value {
    serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
}

/// A string's `.length`: UTF-16 units.
pub fn len16(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `v?.length`: an array's or a string's, else `undefined`.
pub fn length(v: Option<&Value>) -> Option<f64> {
    match v {
        Some(Value::Array(a)) => Some(a.len() as f64),
        Some(Value::String(s)) => Some(len16(s) as f64),
        _ => None,
    }
}

/// The JS WhiteSpace and LineTerminator code points `trim` takes off.
pub fn js_space(c: char) -> bool {
    matches!(
        c,
        '\u{9}'..='\u{d}'
            | ' '
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

/// `String.prototype.trim`.
pub fn trim(s: &str) -> &str {
    s.trim_matches(js_space)
}

/// `Number(v)` (`None` is `undefined`).
pub fn to_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => string_to_number(s),
        // an array reads as its joined text: none is 0, one element its own, more never a number
        Some(Value::Array(a)) => match a.as_slice() {
            [] => 0.0,
            [Value::Null] => 0.0,
            [Value::Bool(_)] | [Value::Object(_)] => f64::NAN,
            [one] => to_number(Some(one)),
            _ => f64::NAN,
        },
        Some(Value::Object(_)) => f64::NAN,
    }
}

/// `Number(s)` for a string: trimmed, empty is 0, `Infinity`, `0x`/`0o`/`0b` whole numbers, else a decimal literal.
pub fn string_to_number(s: &str) -> f64 {
    let t = trim(s);
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    let b = t.as_bytes();
    if b.len() > 2 && b[0] == b'0' {
        let radix = match b[1] {
            b'x' | b'X' => 16,
            b'o' | b'O' => 8,
            b'b' | b'B' => 2,
            _ => 0,
        };
        if radix > 0 {
            // shortcut: whole numbers past 2^53 sum in f64 and may round apart from V8; upgrade if one is ever read
            let mut x = 0.0;
            for c in t[2..].chars() {
                match c.to_digit(radix) {
                    Some(d) => x = x * f64::from(radix) + f64::from(d),
                    None => return f64::NAN,
                }
            }
            return x;
        }
    }
    let body = t.strip_prefix(['+', '-']).unwrap_or(t);
    let (mant, exp) = match body.find(['e', 'E']) {
        Some(i) => (&body[..i], Some(&body[i + 1..])),
        None => (body, None),
    };
    let (int, frac) = mant.split_once('.').unwrap_or((mant, ""));
    let digits = |x: &str| x.bytes().all(|c| c.is_ascii_digit());
    let mant_ok = digits(int) && digits(frac) && !(int.is_empty() && frac.is_empty()) && mant.matches('.').count() <= 1;
    let exp_ok = exp.is_none_or(|e| {
        let e = e.strip_prefix(['+', '-']).unwrap_or(e);
        !e.is_empty() && digits(e)
    });
    if !(mant_ok && exp_ok) {
        return f64::NAN;
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// `String(v)` (`None` is `undefined`).
pub fn to_string(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        // an array joins its elements, null as nothing
        Some(Value::Array(a)) => {
            a.iter().map(|x| if x.is_null() { String::new() } else { to_string(Some(x)) }).collect::<Vec<_>>().join(",")
        }
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// `a === b`. Two objects or arrays are never the same here: the JS compares them by reference, and a parsed
/// document never shares one.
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

/// `a ?? b`: `a` unless it is `undefined` or `null`.
pub fn or<'a>(a: Option<&'a Value>, b: &'a Value) -> &'a Value {
    match a {
        None | Some(Value::Null) => b,
        Some(v) => v,
    }
}

/// An array index's key: a whole number under 2^32 - 1 without a leading zero.
fn index_key(k: &str) -> Option<u32> {
    if k.is_empty() || (k.len() > 1 && k.starts_with('0')) || !k.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    k.parse::<u32>().ok().filter(|&n| n != u32::MAX)
}

/// `Object.keys(o)` for an object: index keys first in number order, then the rest in the map's order.
pub fn keys(m: &Map<String, Value>) -> Vec<&str> {
    let mut idx: Vec<(u32, &str)> = m.keys().filter_map(|k| index_key(k).map(|n| (n, k.as_str()))).collect();
    idx.sort_unstable();
    let mut out: Vec<&str> = idx.into_iter().map(|(_, k)| k).collect();
    out.extend(m.keys().filter(|k| index_key(k).is_none()).map(String::as_str));
    out
}

/// `Object.keys(v)` for an object or an array (an array's are its indices).
pub fn keys_of(v: &Value) -> Vec<String> {
    match v {
        Value::Object(m) => keys(m).into_iter().map(str::to_string).collect(),
        Value::Array(a) => (0..a.len()).map(|i| i.to_string()).collect(),
        _ => Vec::new(),
    }
}

/// `String(x)` for a number: V8's shortest round-trip digits, laid out as ECMAScript's Number::toString.
pub fn num_str(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x == 0.0 {
        return "0".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let e = format!("{:e}", x.abs());
    let (mant, exp) = e.split_once('e').unwrap_or((&e, "0"));
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let k = digits.len() as i32;
    let n = exp.parse::<i32>().unwrap_or(0) + 1;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let es = if n > 0 { "+" } else { "-" };
        let rest = if k > 1 { format!(".{}", &digits[1..]) } else { String::new() };
        format!("{}{rest}e{es}{}", &digits[..1], (n - 1).abs())
    };
    format!("{sign}{body}")
}

fn quote(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(&n.as_f64().filter(|x| x.is_finite()).map_or("null".into(), num_str)),
        Value::String(s) => quote(s, out),
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(x, out);
            }
            out.push(']');
        }
        Value::Object(m) => {
            out.push('{');
            for (i, k) in keys(m).into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                quote(k, out);
                out.push(':');
                write(&m[k], out);
            }
            out.push('}');
        }
    }
}

/// `JSON.stringify(v)`.
pub fn stringify(v: &Value) -> String {
    let mut out = String::new();
    write(v, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_text_as_js() {
        assert_eq!(num_str(1e21), "1e+21");
        assert_eq!(num_str(1e-7), "1e-7");
        assert_eq!(num_str(123.456), "123.456");
        assert_eq!(num_str(-0.000001), "-0.000001");
        assert_eq!(num_str(1.5e300), "1.5e+300");
        assert_eq!(string_to_number(" 0x1f "), 31.0);
        assert_eq!(string_to_number("1e3"), 1000.0);
        assert!(string_to_number("inf").is_nan());
        assert!(string_to_number("1..2").is_nan());
        assert_eq!(string_to_number("-.5"), -0.5);
        assert_eq!(trim("\u{feff} a\u{2028}"), "a");
        let v: Value = serde_json::from_str(r#"{"b":[1.5,null],"2":"\n","10":true}"#).unwrap();
        assert_eq!(stringify(&v), r#"{"2":"\n","10":true,"b":[1.5,null]}"#);
    }
}
