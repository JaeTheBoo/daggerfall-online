//! JavaScript's `Math` as V8 answers it, bit for bit, on every platform.
//!
//! Rust's `f64::sin` and friends call the platform's C library, which can round the last bit differently from V8. Each
//! function here is the algorithm V8 runs, so the motor lands where the JS motor lands. `conformance/math.fixture.mjs`
//! records V8's answers and `tests/math.rs` holds these to them.

/// `Math.sin`.
pub fn sin(x: f64) -> f64 {
    crate::fdlibm::sin(x)
}

/// `Math.cos`.
pub fn cos(x: f64) -> f64 {
    crate::fdlibm::cos(x)
}

/// `Math.tan`.
pub fn tan(x: f64) -> f64 {
    crate::fdlibm::tan(x)
}

/// `Math.exp`.
pub fn exp(x: f64) -> f64 {
    crate::fdlibm::exp(x)
}

/// `Math.atan2`.
pub fn atan2(y: f64, x: f64) -> f64 {
    crate::fdlibm::atan2(y, x)
}

/// `Math.atan`.
pub fn atan(x: f64) -> f64 {
    crate::fdlibm::atan(x)
}

/// `Math.asin`.
pub fn asin(x: f64) -> f64 {
    crate::fdlibm::asin(x)
}

/// `x ** 2`: V8 answers it as `x * x` (the math fixture holds it to that).
pub fn sq(x: f64) -> f64 {
    x * x
}

/// `Math.acos`.
pub fn acos(x: f64) -> f64 {
    crate::fdlibm::acos(x)
}

/// `Math.sqrt`: correctly rounded everywhere.
pub fn sqrt(x: f64) -> f64 {
    x.sqrt()
}

/// `Math.floor`.
pub fn floor(x: f64) -> f64 {
    x.floor()
}

/// `Math.ceil`.
pub fn ceil(x: f64) -> f64 {
    x.ceil()
}

/// `Math.hypot` over any number of arguments, as V8's builtin (math.tq MathHypot): Infinity wins over NaN, the values
/// are scaled by the largest, and their squares summed with Kahan's compensation.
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
        // a NaN was ruled out above, so every value took its abs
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

/// `Math.fround`: the nearest single, as a `Float32Array` stores it.
pub fn fround(x: f64) -> f64 {
    x as f32 as f64
}

/// `Math.min(a, b)`: NaN if either is, and -0 below +0 (Rust's `f64::min` drops a NaN).
pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == b {
        if a.is_sign_negative() {
            a
        } else {
            b
        }
    } else if a < b {
        a
    } else {
        b
    }
}

/// `Math.max(a, b)`: NaN if either is, and +0 above -0.
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == b {
        if a.is_sign_positive() {
            a
        } else {
            b
        }
    } else if a > b {
        a
    } else {
        b
    }
}
