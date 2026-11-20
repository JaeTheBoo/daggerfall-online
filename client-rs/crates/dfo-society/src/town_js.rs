//! The few JavaScript rules the town's modules lean on: `Math.hypot` as V8 computes it, the yaw functions (V8's
//! fdlibm, [`crate::lw_math`]), `Math.pow`, `>>> 0`, and a JS comparator's answer read as an ordering.

use dfo_sheet::js::to_int32;
use std::cmp::Ordering;

pub use crate::lw_math::{atan2, cos, sin};
pub use dfo_sheet::jspow::pow;

/// `Math.hypot(a, b)` as V8's builtin.
pub fn hypot(a: f64, b: f64) -> f64 {
    crate::lw_math::hypot2(a, b)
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
