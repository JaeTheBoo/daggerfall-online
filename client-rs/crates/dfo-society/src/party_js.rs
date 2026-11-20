//! The JS `Math` the party and automap ports lean on, as V8 answers it: `hypot` over any count of arguments (from
//! [`crate::lw_math`]), `fround`, and the fdlibm trigonometry.

pub use crate::lw_math::{atan2, cos, hypot, hypot2, sin};

/// `Math.hypot(a, b, c)`.
pub fn hypot3(a: f64, b: f64, c: f64) -> f64 {
    hypot(&[a, b, c])
}

/// `Math.fround`: the value a `Float32Array` stores.
pub fn fround(x: f64) -> f64 {
    x as f32 as f64
}

/// `Number.isInteger(v)`.
pub fn is_integer(v: f64) -> bool {
    v.is_finite() && v.trunc() == v
}
