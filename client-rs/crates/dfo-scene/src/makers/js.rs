//! The JS's own arithmetic where Rust's differs: `Math.round` (halves toward +infinity), V8's `Math.hypot`, and
//! fdlibm's `Math.sin`/`cos`/`atan2` (V8 calls fdlibm; the platform's libm can differ by an ulp, and a maker's texel
//! or vertex would then round apart from the bake).

pub(crate) use crate::mesh::js_hypot as hypot;

/// `Math.round`: the nearest integer, a half rounded up (toward +infinity), unlike `f64::round`.
pub fn round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// A store into a `Uint8Array` (ToUint8): truncated, then wrapped modulo 256; NaN is 0.
pub fn to_uint8(v: f64) -> u8 {
    (v.trunc() as i64).rem_euclid(256) as u8
}

pub fn sin(x: f64) -> f64 {
    super::trig::sin(x)
}

pub fn cos(x: f64) -> f64 {
    super::trig::cos(x)
}

pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

pub const PI: f64 = std::f64::consts::PI;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_is_the_js_round() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(-2.6), -3.0);
        assert_eq!(round(0.49999999999999994), 0.0);
    }

    #[test]
    fn to_uint8_wraps_as_a_uint8array_store() {
        // new Uint8Array([255.9, 256, 300, -1, NaN]) is [255, 0, 44, 255, 0]
        let got: Vec<u8> = [255.9, 256.0, 300.0, -1.0, f64::NAN].iter().map(|&v| to_uint8(v)).collect();
        assert_eq!(got, [255, 0, 44, 255, 0]);
        // V8's sin, not musl's: the case makers::trig exists for.
        assert_eq!(sin(0.842121364087264).to_bits(), 0.7460573750616994f64.to_bits());
    }
}
