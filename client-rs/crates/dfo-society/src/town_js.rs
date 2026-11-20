//! The few JavaScript rules the town's modules lean on: `Math.hypot` as V8 computes it, the yaw functions (V8's
//! fdlibm, [`crate::town_fdlibm`]), `Math.pow`, `>>> 0`, and a JS comparator's answer read as an ordering.

use dfo_sheet::js::to_int32;
use std::cmp::Ordering;

pub use crate::town_fdlibm::{atan2, cos, sin};
pub use dfo_sheet::jspow::pow;

/// `Math.hypot(a, b)` as V8's builtin (math.tq MathHypot): Infinity wins over NaN, the values are scaled by the
/// largest, and their squares summed with Kahan's compensation. From dfo-motor's `jsmath.rs`.
pub fn hypot(a: f64, b: f64) -> f64 {
    let values = [a, b];
    let mut max = 0.0f64;
    let mut nan = false;
    for &v in &values {
        if v.is_nan() {
            nan = true;
        } else if v.abs() > max {
            max = v.abs();
        }
    }
    if max == f64::INFINITY {
        return f64::INFINITY;
    }
    if nan {
        return f64::NAN;
    }
    if max == 0.0 {
        return 0.0;
    }
    let mut sum = 0.0f64;
    let mut compensation = 0.0f64;
    for &v in &values {
        let n = v.abs() / max;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    sum.sqrt() * max
}

/// `n >>> 0`.
pub fn u32_of(n: f64) -> u32 {
    to_int32(n) as u32
}

/// A JS sort comparator's number as an ordering: below nought first, above after, nought or NaN a tie (V8's sort is
/// stable, as Rust's `sort_by` is).
pub fn order(n: f64) -> Ordering {
    if n < 0.0 {
        Ordering::Less
    } else if n > 0.0 {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

/// `a < b ? -1 : a > b ? 1 : 0` over two strings (UTF-16 code units, as JS compares them).
pub fn text_order(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}
