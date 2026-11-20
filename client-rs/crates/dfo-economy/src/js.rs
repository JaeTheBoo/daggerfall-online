//! The crate's one shared-helpers file: the JS number and text rules the economy's laws compute with. Every module
//! reads these, never its own copy. The V8 math comes from `dfo_motor::jsmath`; the number printing from
//! `dfo_items::js`.

pub use dfo_items::js::{number_to_string, to_fixed};
pub use dfo_motor::jsmath::{ceil, floor, hypot2};

/// `Number.MAX_SAFE_INTEGER`.
pub const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// `Number.isSafeInteger(x)`.
pub fn safe_int(x: f64) -> bool {
    x.is_finite() && x.trunc() == x && x.abs() <= MAX_SAFE
}

/// `Number.isInteger(x)`.
pub fn is_int(x: f64) -> bool {
    x.is_finite() && x.trunc() == x
}

/// `Math.round(x)`: halves up, and -0 kept (`Math.round(-0.4)` is -0).
pub fn round(x: f64) -> f64 {
    if !x.is_finite() || x == 0.0 {
        return x;
    }
    // x - floor(x) is exact, where x + 0.5 rounds up for the largest double below 0.5
    let f = x.floor();
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    if r == 0.0 && x < 0.0 {
        -0.0
    } else {
        r
    }
}

/// `Math.max(a, b)`: NaN wins, +0 over -0.
pub fn max(a: f64, b: f64) -> f64 {
    dfo_motor::jsmath::max(a, b)
}

/// `Math.min(a, b)`: NaN wins, -0 over +0.
pub fn min(a: f64, b: f64) -> f64 {
    dfo_motor::jsmath::min(a, b)
}

/// `Math.trunc(x)`, -0 kept.
pub fn trunc(x: f64) -> f64 {
    x.trunc()
}

/// `n.toLocaleString('en-US')` for a finite number with at most three decimals (V8 rounds the fraction to 3 digits
/// and groups the whole part by thousands).
pub fn locale_en(n: f64) -> String {
    if n.is_nan() {
        return "NaN".into();
    }
    if n.is_infinite() {
        return if n > 0.0 { "∞" } else { "-∞" }.into();
    }
    // V8 keeps the sign of -0 and of a negative that rounds to it: "-0"
    let neg = n.is_sign_negative();
    let fixed = to_fixed(n.abs(), 3);
    let (whole, frac) = fixed.split_once('.').unwrap_or((&fixed, ""));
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
    if neg {
        format!("-{out}")
    } else {
        out
    }
}

/// JS `String(x)` for a number.
pub fn num_text(x: f64) -> String {
    number_to_string(x)
}

/// A JSON value as JS `Number(v)` reads it (null 0, booleans 0/1, a string parsed, anything else NaN).
pub fn number_of(v: Option<&serde_json::Value>) -> f64 {
    dfo_items::js::to_number(v)
}

/// The UTF-16 length of a string, as JS `.length` reads it.
pub fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `s.slice(0, n)` on UTF-16 units (a split surrogate pair kept as the JS keeps its half, here dropped whole).
pub fn js_slice(s: &str, n: usize) -> String {
    dfo_items::js::slice_units(s, n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_keeps_minus_zero() {
        assert!(round(-0.4).is_sign_negative());
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(0.499_999_999_999_999_94), 0.0);
    }

    #[test]
    fn locale_groups() {
        assert_eq!(locale_en(1_234_567.0), "1,234,567");
        assert_eq!(locale_en(-1000.5), "-1,000.5");
        assert_eq!(locale_en(12.0), "12");
    }
}
