//! Reading a `serde_json::Value` as the JS reads a value of unknown shape: truthiness, `Number(v)`, `String(v)`, `===`
//! and `Number.isSafeInteger`. Shared by the decor and the yards ports.

use serde_json::{Map, Value};

/// The largest safe integer.
pub const SAFE_MAX: f64 = 9007199254740991.0;

/// `!!v`: `undefined` (None), null, false, 0, NaN and "" are false.
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `v == null`: undefined or null.
pub fn nullish(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null))
}

/// `v?.[key]` for a string key: an object's own field (an array's or a primitive's named field is undefined).
pub fn get<'a>(v: Option<&'a Value>, key: &str) -> Option<&'a Value> {
    match v? {
        Value::Object(m) => m.get(key),
        Value::Array(_) if key == "length" => None,
        Value::Array(a) => key.parse::<usize>().ok().filter(|i| i.to_string() == key).and_then(|i| a.get(i)),
        _ => None,
    }
}

/// `v?.[i]` for an index: an array's element, or an object's field named by the index.
pub fn at(v: Option<&Value>, i: usize) -> Option<&Value> {
    match v? {
        Value::Array(a) => a.get(i),
        Value::Object(m) => m.get(&i.to_string()),
        _ => None,
    }
}

/// `typeof v === 'number'` (every JSON number is finite): the number.
pub fn fin(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}

/// `Number.isSafeInteger(v)`: the number.
pub fn safe_int(v: Option<&Value>) -> Option<f64> {
    fin(v).filter(|x| x.trunc() == *x && x.abs() <= SAFE_MAX)
}

/// `Number.isSafeInteger(x)` for a number.
pub fn safe_num(x: f64) -> bool {
    x.is_finite() && x.trunc() == x && x.abs() <= SAFE_MAX
}

/// A JS WhiteSpace or LineTerminator (what `\s` and `trim` take).
pub fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

/// `s.trim()`.
pub fn trim(s: &str) -> &str {
    s.trim_matches(is_js_space)
}

/// `Number(s)` for a string.
pub fn str_to_number(s: &str) -> f64 {
    let t = trim(s);
    if t.is_empty() {
        return 0.0;
    }
    let radix = |p: &str, r: u32| {
        if p.is_empty() || !p.chars().all(|c| c.is_digit(r)) {
            return f64::NAN;
        }
        p.chars().fold(0.0, |n, c| n * r as f64 + c.to_digit(r).unwrap_or(0) as f64)
    };
    let low = |a: &str| t.len() > 2 && t.as_bytes()[..2].eq_ignore_ascii_case(a.as_bytes());
    if low("0x") {
        return radix(&t[2..], 16);
    }
    if low("0o") {
        return radix(&t[2..], 8);
    }
    if low("0b") {
        return radix(&t[2..], 2);
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    // a StrDecimalLiteral: [+-] (digits [. digits?] | . digits) [e [+-] digits]
    let b = t.as_bytes();
    let mut i = usize::from(b[0] == b'+' || b[0] == b'-');
    let int0 = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let mut digits = i - int0;
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let f0 = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        digits += i - f0;
    }
    if digits == 0 {
        return f64::NAN;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let e0 = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == e0 {
            return f64::NAN;
        }
    }
    if i != b.len() {
        return f64::NAN;
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// `Number(v)`: undefined NaN, null 0, a boolean 0 or 1, a string read as a number, an array by its `String`, an
/// object NaN.
pub fn js_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => str_to_number(s),
        Some(a @ Value::Array(_)) => str_to_number(&js_to_string(a)),
        Some(Value::Object(_)) => f64::NAN,
    }
}

/// `String(x)` for a number (Number.prototype.toString, radix 10).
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
    let k = digits.len() as i64;
    let n = exp.parse::<i64>().unwrap_or(0) + 1;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let e = n - 1;
        let es = if e >= 0 { format!("+{e}") } else { format!("-{}", -e) };
        if k == 1 {
            format!("{digits}e{es}")
        } else {
            format!("{}.{}e{es}", &digits[..1], &digits[1..])
        }
    };
    format!("{sign}{body}")
}

/// `String(v)` (and a property key's spelling): an array joined by commas, an object `[object Object]`.
pub fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => {
            a.iter().map(|e| if e.is_null() { String::new() } else { js_to_string(e) }).collect::<Vec<_>>().join(",")
        }
        Value::Object(_) => "[object Object]".into(),
    }
}

/// `a === b` for two values read off JSON: primitives by value, an array or an object never (two parsed values are
/// two objects).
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

/// Whether `v` is a number equal to `x` (`v === x`).
pub fn is_num(v: Option<&Value>, x: f64) -> bool {
    fin(v) == Some(x)
}

/// Whether `v` is the string `s` (`v === s`).
pub fn is_str(v: Option<&Value>, s: &str) -> bool {
    v.and_then(Value::as_str) == Some(s)
}

/// `{ ...v }` of a value: an object's fields, an array's by index, a string's characters by index; anything else none.
pub fn spread(v: Option<&Value>) -> Map<String, Value> {
    match v {
        Some(Value::Object(m)) => m.clone(),
        Some(Value::Array(a)) => a.iter().enumerate().map(|(i, e)| (i.to_string(), e.clone())).collect(),
        Some(Value::String(s)) => s
            .encode_utf16()
            .enumerate()
            .map(|(i, u)| (i.to_string(), Value::String(String::from_utf16_lossy(&[u]))))
            .collect(),
        _ => Map::new(),
    }
}

/// `n.toLocaleString('en-US')`: grouped by thousands, at most three decimals.
pub fn en_us(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "∞" } else { "-∞" }.into();
    }
    let neg = x < 0.0 || (x == 0.0 && x.is_sign_negative());
    let text = if x.trunc() == x { format!("{:.0}", x.abs()) } else { format!("{:.3}", x.abs()) };
    let (int, frac) = text.split_once('.').unwrap_or((&text, ""));
    let frac = frac.trim_end_matches('0');
    let mut grouped = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    let sign = if neg { "-" } else { "" };
    if frac.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped}.{frac}")
    }
}

/// `Math.sign(x)`, keeping the sign of a zero.
pub fn js_sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// The JS `Math.round(v * k) / k` with `k = 10 ** places` (places 1 to 3: an exact power).
pub fn round_to(v: f64, places: i32) -> f64 {
    let k = 10f64.powi(places);
    crate::js::round(v * k) / k
}

/// `x.toString(36)` for a non-negative whole number (a digit draw).
pub fn base36(x: f64) -> String {
    if !(x.is_finite()) {
        return num_str(x);
    }
    let neg = x < 0.0;
    let mut n = x.abs().trunc() as u64;
    let mut out = Vec::new();
    loop {
        let d = (n % 36) as u32;
        out.push(char::from_digit(d, 36).unwrap_or('0'));
        n /= 36;
        if n == 0 {
            break;
        }
    }
    if neg {
        out.push('-');
    }
    out.iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_as_js_writes_them() {
        assert_eq!(num_str(1e21), "1e+21");
        assert_eq!(num_str(123.5), "123.5");
        assert_eq!(num_str(1.5e-7), "1.5e-7");
        assert_eq!(num_str(0.000001), "0.000001");
        assert_eq!(num_str(-42.0), "-42");
        assert_eq!(str_to_number(" 0x1f "), 31.0);
        assert!(str_to_number("1e").is_nan());
        assert_eq!(str_to_number("5."), 5.0);
        assert_eq!(en_us(1234567.0), "1,234,567");
        assert_eq!(en_us(-1000.5), "-1,000.5");
        assert_eq!(base36(35.0), "z");
    }
}
