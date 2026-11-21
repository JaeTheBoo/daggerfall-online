//! The crate's one shared-helpers file: the few JavaScript readings the seats' and homes' laws lean on, beside what
//! `dfo_items::js` and `dfo_motor::jsmath` already hold (Number's toString, ToNumber, JSON.stringify, min and max).

use serde_json::Value;

pub use dfo_items::js::{number_to_string as num_str, stringify, to_number};
pub use dfo_motor::jsmath::{max, min};

/// `Number.isSafeInteger(v)`: the number a value holds, when it is a whole one within 2^53 - 1.
pub fn safe_int(v: Option<&Value>) -> Option<f64> {
    let x = v?.as_f64()?;
    (x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0).then_some(x)
}

/// `Number.isSafeInteger(x)` over a number.
pub fn is_safe_int(x: f64) -> bool {
    x.is_finite() && x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0
}

/// `typeof v === 'number' && Number.isFinite(v)`.
pub fn finite(v: Option<&Value>) -> Option<f64> {
    v?.as_f64().filter(|x| x.is_finite())
}

/// `Number(x) || 0`: a number, NaN (and -0) read as nought.
pub fn or_zero(x: f64) -> f64 {
    if x.is_nan() || x == 0.0 {
        0.0
    } else {
        x
    }
}

/// `Math.max(lo, Math.min(hi, x))`, NaN kept as the JS keeps it.
pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    max(lo, min(hi, x))
}

/// `n.toLocaleString('en-US')`: grouped thousands and at most three fraction digits, a half rounded away from nought.
pub fn locale(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "∞" } else { "-∞" }.into();
    }
    let fixed = dfo_items::js::to_fixed(x.abs(), 3);
    let (int, frac) = fixed.split_once('.').unwrap_or((fixed.as_str(), ""));
    let frac = frac.trim_end_matches('0');
    let mut grouped = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    let neg = x < 0.0 || (x == 0.0 && x.is_sign_negative());
    format!("{}{grouped}{}{frac}", if neg { "-" } else { "" }, if frac.is_empty() { "" } else { "." })
}

/// A string's first character upper-cased, as `w[0].toUpperCase() + w.slice(1)` does.
pub fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// `"" + n` for a count said in a sentence.
pub fn plural(n: f64, one: &str, many: &str) -> String {
    format!("{} {}", num_str(n), if n == 1.0 { one } else { many })
}

/// A string's length in UTF-16 code units (JS `length`).
pub fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}
