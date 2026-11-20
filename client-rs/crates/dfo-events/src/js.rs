//! JavaScript's number rules where Rust's differ: `Math.round`, `| 0` and `>>> 0`, `Number.isSafeInteger`, and a
//! number written the way `String(n)` writes it.

/// `Math.round`: halves go up (toward +infinity), unlike Rust's `round`, which goes away from zero.
/// A negative input that rounds to zero gives -0, as in the JS.
pub fn round(x: f64) -> f64 {
    let f = x.floor();
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    if r == 0.0 && x.is_sign_negative() {
        -0.0
    } else {
        r
    }
}

/// ECMAScript ToInt32: what `x | 0` and `x >> n` read.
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

/// `Number.isSafeInteger`.
pub fn is_safe_integer(x: f64) -> bool {
    x.is_finite() && x.trunc() == x && x.abs() <= 9_007_199_254_740_991.0
}

/// `Number.isInteger`.
pub fn is_integer(x: f64) -> bool {
    x.is_finite() && x.trunc() == x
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

/// `textManager.js formatText`'s `{n:00}`: rounded, the zeros' width, the sign in front.
pub fn zeros(x: f64, width: usize) -> String {
    let digits = num_str(round(x).abs());
    format!("{}{:0>width$}", if x < 0.0 { "-" } else { "" }, digits)
}

/// A whole number of gold with English grouping (`1,234,567`), as `Intl.NumberFormat('en')` writes it.
pub fn grouped(x: f64) -> String {
    // At most three decimals, the shortest digits rounded half up (as V8's Intl does), trailing zeros dropped.
    let s = round_decimals(&num_str(x.abs()), 3);
    let (int, frac) = s.split_once('.').map_or((s.as_str(), ""), |(i, f)| (i, f.trim_end_matches('0')));
    let mut out = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if !frac.is_empty() {
        out.push('.');
        out.push_str(frac);
    }
    format!("{}{out}", if x < 0.0 { "-" } else { "" })
}

/// A plain decimal string (no exponent) rounded half up to `places` decimals.
fn round_decimals(s: &str, places: usize) -> String {
    let Some((int, frac)) = s.split_once('.') else { return s.to_string() };
    if frac.len() <= places || s.contains('e') {
        return s.to_string();
    }
    let mut digits: Vec<u8> = int.bytes().chain(frac.bytes().take(places)).map(|b| b - b'0').collect();
    if frac.as_bytes()[places] >= b'5' {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, 1);
                break;
            }
            i -= 1;
            if digits[i] == 9 {
                digits[i] = 0;
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    let text: String = digits.iter().map(|d| char::from(b'0' + d)).collect();
    let cut = text.len() - places;
    format!("{}.{}", &text[..cut], &text[cut..])
}

/// `Math.max` and `Math.min` for two numbers: NaN wins (Rust's `f64::max` drops it), and +0 is above -0.
pub trait JsMath {
    fn js_max(self, other: f64) -> f64;
    fn js_min(self, other: f64) -> f64;
}
impl JsMath for f64 {
    fn js_max(self, other: f64) -> f64 {
        if self.is_nan() || other.is_nan() {
            f64::NAN
        } else if self == other {
            if self.is_sign_positive() {
                self
            } else {
                other
            }
        } else {
            self.max(other)
        }
    }
    fn js_min(self, other: f64) -> f64 {
        if self.is_nan() || other.is_nan() {
            f64::NAN
        } else if self == other {
            if self.is_sign_negative() {
                self
            } else {
                other
            }
        } else {
            self.min(other)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_numbers() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(to_int32(4_294_967_297.0), 1);
        assert_eq!(to_int32(2_147_483_648.0), -2_147_483_648);
        assert_eq!(to_uint32(-1.0), 4_294_967_295);
        assert_eq!(zeros(4.0, 2), "04");
        assert_eq!(grouped(1_234_567.0), "1,234,567");
        assert_eq!(grouped(999.0), "999");
        assert_eq!(grouped(1.9999), "2");
        assert_eq!(grouped(1234.5), "1,234.5");
        assert_eq!(grouped(1.2345), "1.235");
        assert_eq!(grouped(999.9999), "1,000");
    }
}
