//! The few JavaScript number rules the sea's wires lean on, as V8 answers them.

use serde_json::Value;

/// `Math.round`: the nearest integer, a half rounded up (toward +Infinity); NaN and the infinities pass through.
pub fn round(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    let f = x.floor();
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    // V8 keeps the sign of a value rounded to zero from below
    if r == 0.0 && x < 0.0 {
        -0.0
    } else {
        r
    }
}

/// `x | 0`: ToInt32 (NaN and the infinities are 0, the rest wrapped mod 2^32 into i32).
pub fn to_int32(x: f64) -> i32 {
    to_uint32(x) as i32
}

/// `x >>> 0`: ToUint32.
pub fn to_uint32(x: f64) -> u32 {
    if !x.is_finite() {
        return 0;
    }
    let t = x.trunc();
    let m = t.rem_euclid(4294967296.0);
    m as u32
}

/// `Number.isInteger(v) && v >= lo && v <= hi` for a number.
pub fn int_in(v: f64, lo: f64, hi: f64) -> bool {
    v.is_finite() && v.trunc() == v && v >= lo && v <= hi
}

/// The same law for a JSON value: only a number can pass.
pub fn int_val(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    v.and_then(Value::as_f64).is_some_and(|x| int_in(x, lo, hi))
}

/// `Number.isSafeInteger(v)` for a JSON value.
pub fn safe_int(v: Option<&Value>) -> Option<i64> {
    let x = v?.as_f64()?;
    (int_in(x, -9007199254740991.0, 9007199254740991.0)).then_some(x as i64)
}

/// A JSON number as `JSON.stringify` writes one: a non-finite number is `null`.
pub fn num(x: f64) -> Value {
    serde_json::Number::from_f64(x).map_or(Value::Null, |n| {
        // An integral value is written as an integer, as JS writes it (and `-0` as `0`).
        if x.trunc() == x && x.abs() < 9007199254740992.0 {
            Value::from(x as i64)
        } else {
            Value::Number(n)
        }
    })
}

/// A string's length as JS counts it: UTF-16 code units.
pub fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `a < b` for two JS strings: by UTF-16 code units.
pub fn js_str_lt(a: &str, b: &str) -> bool {
    a.encode_utf16().lt(b.encode_utf16())
}

/// `Math.atan`: V8's fdlibm `atan2(y, 1)` is `atan(y)` exactly (fdlibm returns `atan(y)` for `x == 1`).
pub fn atan(x: f64) -> f64 {
    dfo_motor::jsmath::atan2(x, 1.0)
}

/// The port's one leaf `mulberry32` (`src/combat/blood/bloodArt.js`): each call the next draw in [0, 1).
#[derive(Debug, Clone)]
pub struct Mulberry32(u32);

impl Mulberry32 {
    /// A generator seeded as `mulberry32(seed)` is (`seed >>> 0`).
    pub fn new(seed: u32) -> Self {
        Mulberry32(seed)
    }
    /// The next draw.
    pub fn next_f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn js_numbers() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert!(round(-0.4).is_sign_negative());
        assert_eq!(round(0.49999999999999994), 0.0);
        assert_eq!(to_int32(4294967297.0), 1);
        assert_eq!(to_int32(-1.5), -1);
        assert_eq!(to_uint32(-1.0), 4294967295);
        assert_eq!(to_uint32(f64::NAN), 0);
        assert!(js_str_lt("10", "9"));
    }
}
