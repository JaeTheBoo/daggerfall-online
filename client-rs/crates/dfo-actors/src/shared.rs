//! The crate's one shared-helpers file: small JS number rules the ported modules share. Math the JS computes with
//! `Math.*` goes through `dfo_motor::jsmath`, so answers match V8 bit for bit.

pub use dfo_motor::jsmath;

/// A point or direction `{ x, y, z }`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl V3 {
    /// A point from its three parts.
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
}

/// `Number.isFinite(v)`.
pub fn finite(v: f64) -> bool {
    v.is_finite()
}

/// `Math.min(Math.max(v, lo), hi)`, NaN kept as the JS keeps it.
pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    jsmath::min(jsmath::max(v, lo), hi)
}

/// `Math.round(v)`: halves go up, -0 kept for -0.5 <= v <= -0, NaN kept.
pub fn js_round(v: f64) -> f64 {
    if !v.is_finite() {
        return v;
    }
    let f = v.floor();
    let r = if v - f >= 0.5 { f + 1.0 } else { f };
    if r == 0.0 && v.is_sign_negative() {
        -0.0
    } else {
        r
    }
}

/// JS `v | 0`: ToInt32.
pub fn to_i32(v: f64) -> i32 {
    if !v.is_finite() {
        return 0;
    }
    let t = v.trunc() % 4294967296.0;
    let u = if t < 0.0 { t + 4294967296.0 } else { t };
    u as u32 as i32
}

/// JS `v >>> 0`: ToUint32.
pub fn to_u32(v: f64) -> u32 {
    to_i32(v) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_like_js() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert!(js_round(-0.4).is_sign_negative());
        assert_eq!(js_round(0.49999999999999994), 0.0);
        assert_eq!(to_i32(4294967297.0), 1);
        assert_eq!(to_i32(-1.5), -1);
        assert_eq!(to_u32(-1.0), u32::MAX);
    }
}
