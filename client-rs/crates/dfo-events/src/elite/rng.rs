//! The seeded die the Elite Breach's law rolls on, ported from `src/net/superDungeon/sdBrain.js` (`sdSeed`, `sdRng`).

/// `sdSeed`: a seed salted (a murmur finish).
pub fn sd_seed(s: u32, salt: u32) -> u32 {
    let mut h = s.wrapping_mul(0x9e37_79b1) ^ salt;
    h = (h ^ (h >> 16)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

/// `sdRng`: mulberry32, a draw in 0..1 each call.
pub fn sd_rng(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}
