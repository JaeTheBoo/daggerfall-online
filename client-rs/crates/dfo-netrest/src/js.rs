//! The crate's shared helpers: JavaScript's number rules (from `dfo_events::js`) and the JS math (from
//! `dfo_motor::jsmath`, V8's own ieee754 port, so -0 and the last bit match).

pub use dfo_events::js::*;
pub use dfo_items::js::{number_to_string, to_fixed};
pub use dfo_motor::jsmath;

use serde_json::Value;

/// `String(v)` (a template literal's `${v}`) of a JSON field: a number as JS writes it, `undefined` for none.
pub fn value_str(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::Number(n)) => number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Array(a)) => {
            a.iter().map(|x| if x.is_null() { String::new() } else { value_str(Some(x)) }).collect::<Vec<_>>().join(",")
        }
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// JS truthiness of a JSON field (missing is `undefined`, falsy).
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// JS's `\s` (and what `trim` drops): the WhiteSpace and LineTerminator code points.
pub fn js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

/// JS's `String.prototype.trim`.
pub fn js_trim(s: &str) -> &str {
    s.trim_matches(js_space)
}

/// ECMAScript ToNumber of a string (`Number(s)`): trimmed as JS trims, empty is 0, decimal or 0x/0o/0b literals,
/// "Infinity" signed once.
pub fn str_number(s: &str) -> f64 {
    let t = js_trim(s);
    if t.is_empty() {
        return 0.0;
    }
    let radix = |p: &str, r: u32| {
        if p.is_empty() || !p.chars().all(|c| c.is_digit(r)) {
            return f64::NAN;
        }
        // the exact integer rounded once, as JS does; past u128 the digit-by-digit fold may miss by an ulp
        u128::from_str_radix(p, r).map_or_else(
            |_| p.chars().fold(0.0, |a, c| a * f64::from(r) + f64::from(c.to_digit(r).unwrap_or(0))),
            |v| v as f64,
        )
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
    // Rust's parser also takes "inf", "nan" and a second sign, which JS does not
    let ok = body.starts_with(|c: char| c.is_ascii_digit() || c == '.')
        && body.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'))
        && body.chars().any(|c| c.is_ascii_digit());
    if !ok {
        return f64::NAN;
    }
    body.parse::<f64>().map_or(f64::NAN, |x| sign * x)
}
