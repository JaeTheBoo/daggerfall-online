//! The crate's one shared-helpers file: JavaScript's number and string rules where Rust's differ. The math itself
//! (sin, cos, hypot, pow) comes from `dfo_motor::jsmath`, the V8 port, so results match bit for bit.

pub use dfo_motor::jsmath;

/// `Math.round`: halves go up (toward +infinity); a negative input that rounds to zero gives -0, as in the JS.
pub fn round(x: f64) -> f64 {
    let f = x.floor();
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    if r == 0.0 && x.is_sign_negative() {
        -0.0
    } else {
        r
    }
}

/// ECMAScript ToInt32: what `x | 0` reads.
pub fn to_int32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    let m = x.trunc().rem_euclid(4_294_967_296.0);
    (if m >= 2_147_483_648.0 { m - 4_294_967_296.0 } else { m }) as i32
}

/// ECMAScript ToUint32: what `x >>> 0` reads.
pub fn to_uint32(x: f64) -> u32 {
    if !x.is_finite() {
        return 0;
    }
    x.trunc().rem_euclid(4_294_967_296.0) as u32
}

/// `Number.isInteger`.
pub fn is_integer(x: f64) -> bool {
    x.is_finite() && x.trunc() == x
}

/// `Number.isSafeInteger`.
pub fn is_safe_integer(x: f64) -> bool {
    is_integer(x) && x.abs() <= 9_007_199_254_740_991.0
}

/// `String(n)` for the numbers the rules print: whole numbers without a point, others in Rust's shortest form (the
/// same digits as JavaScript's below 1e21).
pub fn num_str(x: f64) -> String {
    if x.is_nan() {
        "NaN".into()
    } else if x.is_infinite() {
        if x > 0.0 { "Infinity" } else { "-Infinity" }.into()
    } else if x.trunc() == x && x.abs() < 1e21 {
        format!("{}", x as i128)
    } else {
        format!("{x}")
    }
}

/// `Math.max(lo, Math.min(hi, x))` with JavaScript's NaN rule: a NaN anywhere gives NaN.
pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    jsmath::max(lo, jsmath::min(hi, x))
}

/// JavaScript's `String.prototype.trim` whitespace (Rust's `trim` also takes U+0085, which JS keeps).
pub fn trim(s: &str) -> &str {
    s.trim_matches(|c: char| c != '\u{85}' && c.is_whitespace() || c == '\u{feff}')
}

/// A string's length in UTF-16 units, as `s.length` counts it.
pub fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `s.slice(0, n)` in UTF-16 units; a cut through a surrogate pair keeps the lone half as U+FFFD.
pub fn js_slice(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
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
        assert!(clamp(f64::NAN, 0.0, 1.0).is_nan());
        assert_eq!(trim(" a\u{feff}"), "a");
        assert_eq!(js_len("a😀"), 3);
        assert_eq!(js_slice("a😀", 2), "a\u{fffd}");
    }
}
