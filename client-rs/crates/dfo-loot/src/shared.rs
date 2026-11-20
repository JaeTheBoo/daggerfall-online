//! The helpers every dfo-loot module shares. Use these; never copy fdlibm or JS rounding into a module.
//!
//! - Rolls: a JS `rolls` argument (a function giving a number in [0, 1)) is `&mut dyn FnMut() -> f64` here.
//! - Math: `jsmath` is dfo-motor's port of V8's math (sin, cos, pow-free hypot, atan2...), bit-exact with the JS.
//! - Numbers: `round` is `Math.round` and keeps -0; `js` holds the item crate's JS readers (truthy, to_int32,
//!   String(n), JSON key order).
//! - Dice: `hash_stream` and `seeded_rolls` are `src/systems/seededRolls.js`, the room's dice every machine shares.

pub use dfo_events::js::round;
pub use dfo_items::js;
pub use dfo_motor::jsmath;

/// A JS `rolls` argument: each call gives the next number in [0, 1).
pub type Rolls<'a> = &'a mut dyn FnMut() -> f64;

/// `hashStream(str)`: a 32-bit stream seeded by a string's UTF-16 units.
pub fn hash_stream(s: &str) -> impl FnMut() -> u32 {
    let units: Vec<u16> = s.encode_utf16().collect();
    let mut h: u32 = 1_779_033_703 ^ (units.len() as u32);
    for &u in &units {
        h = (h ^ u32::from(u)).wrapping_mul(3_432_918_353);
        h = h.rotate_left(13);
    }
    move || {
        h = (h ^ (h >> 16)).wrapping_mul(2_246_822_507);
        h = (h ^ (h >> 13)).wrapping_mul(3_266_489_909);
        h ^= h >> 16;
        h
    }
}

/// `seededRolls(name)`: sfc32 seeded from `hash_stream(name)`, its first 12 draws thrown away.
pub fn seeded_rolls(name: &str) -> impl FnMut() -> f64 {
    let mut h = hash_stream(name);
    let (mut a, mut b, mut c, mut d) = (h(), h(), h(), h());
    let mut next = move || {
        let mut t = a.wrapping_add(b);
        a = b ^ (b >> 9);
        b = c.wrapping_add(c << 3);
        c = c.rotate_left(21);
        d = d.wrapping_add(1);
        t = t.wrapping_add(d);
        c = c.wrapping_add(t);
        f64::from(t) / 4_294_967_296.0
    };
    for _ in 0..12 {
        next();
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_keeps_negative_zero() {
        assert!(round(-0.3).is_sign_negative());
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
    }
}
