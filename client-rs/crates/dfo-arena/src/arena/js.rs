//! JavaScript's number rules the arena's JS leans on: `Math.round`, `Number(v)` over a JSON value, the saves' integer
//! clamp, a number written into a string, and `toLocaleString('en-US')` for gold.

use serde_json::Value;

/// `Math.round(x)`: half up, keeping JS's `-0` for `-0.5 <= x < 0`.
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

/// `Math.trunc(x)`.
pub fn trunc(x: f64) -> f64 {
    x.trunc()
}

/// `x ** y` (`Math.pow`): the cases the arena uses (a share in [0, 1) to a fixed power).
pub fn pow(x: f64, y: f64) -> f64 {
    // shortcut: libm's pow, held to V8's by the roster's fixture; port fdlibm's e_pow.c if a mismatch shows.
    x.powf(y)
}

/// `Number(s)` for a string: blank is 0, a decimal or `0x` hex literal its value, `Infinity` signed, anything else NaN.
pub fn number_of_str(s: &str) -> f64 {
    let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if t.is_empty() {
        return 0.0;
    }
    let (neg, body) = match t.as_bytes()[0] {
        b'-' => (true, &t[1..]),
        b'+' => (false, &t[1..]),
        _ => (false, t),
    };
    let lower = body.to_ascii_lowercase();
    for (prefix, radix) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if let Some(digits) = lower.strip_prefix(prefix) {
            // a signed hex literal is NaN in Number()
            if neg || t.starts_with('+') || digits.is_empty() {
                return f64::NAN;
            }
            let mut v = 0.0f64;
            for c in digits.chars() {
                match c.to_digit(radix) {
                    Some(d) => v = v * f64::from(radix) + f64::from(d),
                    None => return f64::NAN,
                }
            }
            return v;
        }
    }
    let v = if body == "Infinity" {
        f64::INFINITY
    } else {
        let ok = !body.is_empty()
            && body.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'))
            && !body.contains("inf")
            && body.chars().next().is_some_and(|c| c.is_ascii_digit() || c == '.');
        if !ok {
            return f64::NAN;
        }
        match body.parse::<f64>() {
            Ok(v) => v,
            Err(_) => return f64::NAN,
        }
    };
    if neg {
        -v
    } else {
        v
    }
}

/// `Number(v)` for a JSON value; `None` (a missing field, JS's `undefined`) is NaN.
pub fn number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => number_of_str(s),
        Some(Value::Array(a)) => match a.len() {
            0 => 0.0,
            1 => match &a[0] {
                Value::Null => 0.0,
                Value::Array(_) | Value::Object(_) | Value::String(_) | Value::Number(_) => {
                    number_of_str(&string_of(&a[0]))
                }
                Value::Bool(_) => f64::NAN,
            },
            _ => f64::NAN,
        },
        Some(Value::Object(_)) => f64::NAN,
    }
}

/// `String(v)` for a JSON value (null blank, as `Array.prototype.join` writes one inside an array).
pub fn string_of(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(string_of).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// The saves' `int(v, lo, hi, d)`: `Math.trunc(Number(v))` clamped to `[lo, hi]`, `d` when it is not finite.
pub fn int(v: Option<&Value>, lo: f64, hi: f64, d: f64) -> f64 {
    let n = trunc(number(v));
    if n.is_finite() {
        lo.max(hi.min(n))
    } else {
        d
    }
}

/// `int` as an `i64` (every bound the saves use is a safe integer).
pub fn int_i(v: Option<&Value>, lo: i64, hi: i64, d: i64) -> i64 {
    int(v, lo as f64, hi as f64, d as f64) as i64
}

/// `Number.isFinite(Number(v))`.
pub fn finite(v: Option<&Value>) -> bool {
    number(v).is_finite()
}

/// `Number.isSafeInteger(v)` for a JSON value (a number only).
pub fn safe_int(v: Option<&Value>) -> Option<i64> {
    let n = v?.as_f64()?;
    (n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0).then_some(n as i64)
}

/// A number as JS writes it into a string (`${x}`).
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
        if x.fract() == 0.0 {
            return format!("{}", x as i128);
        }
        return format!("{x}");
    }
    // exponent form: Rust's shortest digits, JS's spelling ("1e+21", "1.5e-7")
    let s = format!("{x:e}");
    match s.split_once('e') {
        Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
        _ => s,
    }
}

/// `n.toLocaleString('en-US')`: thousands with commas, at most three decimals (half away from zero).
pub fn gold_sum(n: f64) -> String {
    if !n.is_finite() {
        return if n.is_nan() {
            "NaN".into()
        } else if n > 0.0 {
            "∞".into()
        } else {
            "-∞".into()
        };
    }
    let neg = n < 0.0;
    let s = format!("{:.3}", n.abs());
    let (whole, frac) = s.split_once('.').unwrap_or((&s, ""));
    let frac = frac.trim_end_matches('0');
    let mut out = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if !frac.is_empty() {
        out.push('.');
        out.push_str(frac);
    }
    if neg && out.chars().any(|c| c.is_ascii_digit() && c != '0') {
        out.insert(0, '-');
    }
    out
}

/// `String(n).padStart(2, '0')` for a small non-negative integer.
pub fn pad2(n: i64) -> String {
    format!("{n:02}")
}

/// `Math.imul(a, b)` on 32-bit words.
pub fn imul(a: u32, b: u32) -> u32 {
    a.wrapping_mul(b)
}

/// A JSON value's string field, or `None` when it is not a string.
pub fn str_of(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

/// The saves' `str(v, max)`: a string's first `max` UTF-16 units, else blank.
pub fn str_max(v: Option<&Value>, max: usize) -> String {
    str_of(v).map(|s| slice16(s, 0, max)).unwrap_or_default()
}

/// `s.slice(from, to)` counted in UTF-16 units, as JS counts.
pub fn slice16(s: &str, from: usize, to: usize) -> String {
    let u: Vec<u16> = s.encode_utf16().collect();
    let to = to.min(u.len());
    let from = from.min(to);
    String::from_utf16_lossy(&u[from..to])
}

/// A string's length in UTF-16 units.
pub fn len16(s: &str) -> usize {
    s.encode_utf16().count()
}

/// JS's truthiness of a JSON value.
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `String(a).localeCompare(String(b))` as ICU's root collation orders the names the arena compares: letters before
/// case, punctuation and spaces ignored first.
pub fn locale_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    // shortcut: the root collation's primary and tertiary levels over ASCII-ish names only; a full UCA when non-Latin
    // names reach the boards.
    let key =
        |s: &str| -> Vec<char> { s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() };
    key(a)
        .cmp(&key(b))
        .then_with(|| {
            let p = |s: &str| -> Vec<char> { s.chars().filter(|c| !c.is_alphanumeric()).collect() };
            p(a).cmp(&p(b))
        })
        .then_with(|| {
            // lower case before upper at the tertiary level
            let t =
                |s: &str| -> Vec<bool> { s.chars().filter(|c| c.is_alphabetic()).map(char::is_uppercase).collect() };
            t(a).cmp(&t(b))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounds_like_js() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert!(round(-0.4).is_sign_negative());
        assert_eq!(num_str(1e21), "1e+21");
        assert_eq!(num_str(0.1), "0.1");
        assert_eq!(gold_sum(1234567.0), "1,234,567");
        assert_eq!(number_of_str(" 12 "), 12.0);
        assert!(number_of_str("12a").is_nan());
    }
}
