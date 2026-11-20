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

// V8's own fdlibm 5.3 (dfo-mw's port): the libm crate's newer argument reduction rounds some angles an ulp apart.
pub use dfo_mw::jsmath::v8math::{atan2, cos, sin};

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
}
