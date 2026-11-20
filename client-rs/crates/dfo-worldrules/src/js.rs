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

pub fn round(x: f64) -> f64 {
    // floor(x + 0.5) is wrong where the sum rounds up: 0.49999999999999994 + 0.5 is 1, yet Math.round gives 0.
    let f = dfo_motor::jsmath::floor(x);
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    // Math.round(-0.4) is -0
    if r == 0.0 && x.is_sign_negative() {
        -0.0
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

pub fn num_text(n: f64) -> String {
    if n.is_nan() {
        return "NaN".into();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if n == 0.0 {
        return "0".into();
    }
    let a = n.abs();
    if !(1e-6..1e21).contains(&a) {
        // Rust writes "1.5e-7" and "1e21"; JS writes "1.5e-7" and "1e+21".
        let s = format!("{n:e}");
        return match s.split_once('e') {
            Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
            _ => s,
        };
    }
    // Rust's shortest round-trip digits, without an exponent below 1e21, are JS's
    format!("{n}")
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
