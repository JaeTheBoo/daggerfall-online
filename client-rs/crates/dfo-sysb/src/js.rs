//! The crate's one shared-helpers file: JS value semantics every port here leans on. It re-exports dfo-items'
//! helpers (truthiness, Number to string, Math.round, ToInt32, UTF-16 lengths) and adds the few the systems here
//! need beyond them. Math functions (sin, cos, hypot, pow) come from `dfo_motor::jsmath`, never from std.

pub use dfo_items::js::*;
pub use dfo_motor::jsmath;

/// `Math.imul(a, b)`: the low 32 bits of the product, as a signed integer.
pub fn imul(a: f64, b: f64) -> i32 {
    to_int32(a).wrapping_mul(to_int32(b))
}

/// `mulberry32(seed)` (combat/blood/bloodArt.js): the seeded generator the JS rolls its lots with. Each call
/// answers a number in [0, 1).
pub fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// A field that is a JS number (`typeof v === 'number'`), else None.
pub fn num_v(v: Option<&serde_json::Value>) -> Option<f64> {
    v.and_then(serde_json::Value::as_f64)
}

/// `Number.isInteger(x)`.
pub fn is_integer(x: f64) -> bool {
    x.is_finite() && x.fract() == 0.0
}

/// `Number.isSafeInteger(x)`.
pub fn is_safe_integer(x: f64) -> bool {
    is_integer(x) && x.abs() <= 9_007_199_254_740_991.0
}

/// `Number.isSafeInteger(v)` of a field: a number that is a safe integer.
pub fn safe_int_v(v: Option<&serde_json::Value>) -> Option<f64> {
    num_v(v).filter(|&x| is_safe_integer(x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imul_wraps_like_js() {
        assert_eq!(imul(0xffff_ffffu32 as f64, 5.0), -5);
        assert_eq!(imul(3.0, 4.0), 12);
    }
}
