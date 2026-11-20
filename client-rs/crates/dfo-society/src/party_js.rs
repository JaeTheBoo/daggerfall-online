//! The JS `Math` the party and automap ports lean on, as V8 answers it: `hypot` over any count of arguments (V8's
//! math.tq MathHypot, copied from dfo-motor's jsmath.rs), `fround`, and the fdlibm trigonometry.

pub use crate::party_fdlibm::{atan2, cos, sin};

/// `Math.hypot`: Infinity wins over NaN, the values are scaled by the largest, and their squares are summed with
/// Kahan's compensation.
pub fn hypot(values: &[f64]) -> f64 {
    let mut max = 0.0f64;
    let mut nan = false;
    for &v in values {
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
    for &v in values {
        let n = v.abs() / max;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    sum.sqrt() * max
}

/// `Math.hypot(a, b)`.
pub fn hypot2(a: f64, b: f64) -> f64 {
    hypot(&[a, b])
}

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
