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

/// `Math.acos(x)` as V8 answers it: fdlibm's `__ieee754_acos` (dfo-motor's jsmath has no acos).
// fdlibm's constants, written as fdlibm writes them.
#[allow(clippy::excessive_precision, clippy::approx_constant)]
pub fn acos(x: f64) -> f64 {
    const PI: f64 = 3.14159265358979311600e+00;
    const PIO2_HI: f64 = 1.57079632679489655800e+00;
    const PIO2_LO: f64 = 6.12323399573676603587e-17;
    const PS: [f64; 6] = [
        1.66666666666666657415e-01,
        -3.25565818622400915405e-01,
        2.01212532134862925881e-01,
        -4.00555345006794114027e-02,
        7.91534994289814532176e-04,
        3.47933107596021167570e-05,
    ];
    const QS: [f64; 4] = [
        -2.40339491173441421878e+00,
        2.02094576023350569471e+00,
        -6.88283971605453293030e-01,
        7.70381505559019352791e-02,
    ];
    let pq = |z: f64| {
        let p = z * (PS[0] + z * (PS[1] + z * (PS[2] + z * (PS[3] + z * (PS[4] + z * PS[5])))));
        let q = 1.0 + z * (QS[0] + z * (QS[1] + z * (QS[2] + z * QS[3])));
        p / q
    };
    let bits = x.to_bits();
    let hx = (bits >> 32) as u32 as i32;
    let lx = bits as u32;
    let ix = hx & 0x7fff_ffff;
    if ix >= 0x3ff0_0000 {
        if ((ix - 0x3ff0_0000) as u32 | lx) == 0 {
            return if hx > 0 { 0.0 } else { PI + 2.0 * PIO2_LO };
        }
        return f64::NAN;
    }
    if ix < 0x3fe0_0000 {
        if ix <= 0x3c60_0000 {
            return PIO2_HI + PIO2_LO;
        }
        let r = pq(x * x);
        return PIO2_HI - (x - (PIO2_LO - x * r));
    }
    if hx < 0 {
        let z = (1.0 + x) * 0.5;
        let s = jsmath::sqrt(z);
        let w = pq(z) * s - PIO2_LO;
        return PI - 2.0 * (s + w);
    }
    let z = (1.0 - x) * 0.5;
    let s = jsmath::sqrt(z);
    let df = f64::from_bits(s.to_bits() & 0xffff_ffff_0000_0000);
    let c = (z - df * df) / (s + df);
    let w = pq(z) * s + c;
    2.0 * (df + w)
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
