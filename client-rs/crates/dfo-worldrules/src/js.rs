//! The JS number rules the ports share: `Math.imul`, `>>> 0`, `Math.round`, and src/world/blockHash.js `hash32`.

/// `Math.imul(a, b)` on two 32-bit words.
pub fn imul(a: u32, b: u32) -> u32 {
    a.wrapping_mul(b)
}

pub use dfo_js::to_uint32 as to_u32;

pub use dfo_js::to_int32 as to_i32;

pub use dfo_js::round;

pub use dfo_js::hash32;

pub use dfo_js::num_str as num_text;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_as_js() {
        assert_eq!(to_u32(-1.0), 0xffff_ffff);
        assert_eq!(to_u32(4294967297.5), 1);
        assert_eq!(to_i32(4294967295.0), -1);
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert!(round(-0.4).is_sign_negative());
        assert_eq!(round(0.49999999999999994), 0.0);
        assert_eq!(round(-0.5), -0.0);
        assert!(round(-0.5).is_sign_negative());
        assert_eq!(round(4503599627370497.0), 4503599627370497.0);
        assert_eq!(num_text(1e21), "1e+21");
        assert_eq!(num_text(1e-7), "1e-7");
        assert_eq!(num_text(1.5e22), "1.5e+22");
        assert_eq!(num_text(-0.0), "0");
        assert_eq!(num_text(123.25), "123.25");
    }
}
