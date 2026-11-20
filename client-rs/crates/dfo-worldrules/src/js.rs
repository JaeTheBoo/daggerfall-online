//! The JS number rules the ports share: `Math.imul`, `>>> 0`, `Math.round`, and world/blockHash.js `hash32`.

/// `Math.imul(a, b)` on two 32-bit words.
pub fn imul(a: u32, b: u32) -> u32 {
    a.wrapping_mul(b)
}

/// `ToUint32` (`n >>> 0`): NaN and the infinities are 0, everything else wraps modulo 2^32.
pub fn to_u32(n: f64) -> u32 {
    if !n.is_finite() {
        return 0;
    }
    let t = n.trunc().rem_euclid(4294967296.0);
    t as u32
}

/// `ToInt32` (`n | 0`).
pub fn to_i32(n: f64) -> i32 {
    to_u32(n) as i32
}

/// `Math.round`: halves go up (toward +Infinity), -0 and NaN kept.
pub fn round(x: f64) -> f64 {
    if !x.is_finite() || x == 0.0 {
        return x;
    }
    let r = dfo_motor::jsmath::floor(x + 0.5);
    // Math.round(-0.4) is -0; floor(-0.4 + 0.5) is +0.
    if r == 0.0 && x < 0.0 {
        -0.0
    } else if x.abs() >= 4503599627370496.0 {
        x
    } else {
        r
    }
}

/// world/blockHash.js `hash32(...ns)`: an FNV-1a-ish mix of whole numbers (each read `>>> 0`) to an unsigned 32-bit.
pub fn hash32(ns: &[f64]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &n in ns {
        h ^= to_u32(n);
        h = imul(h, 0x0100_0193);
        h ^= h >> 15;
        h = imul(h, 0x2c1b_3c6d);
        h ^= h >> 12;
    }
    h
}

/// A number as JS writes it in a template string, for the values these rules print: whole numbers below 1e21,
/// NaN and the infinities. Other values fall back to Rust's shortest form, which JS shares for plain decimals.
pub fn num_text(x: f64) -> String {
    if x.is_nan() {
        "NaN".into()
    } else if x.is_infinite() {
        (if x > 0.0 { "Infinity" } else { "-Infinity" }).into()
    } else if x == x.trunc() && x.abs() < 1e21 {
        format!("{}", x as i128)
    } else {
        format!("{x}")
    }
}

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
    }
}
