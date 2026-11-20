//! The living world's seeds (`src/systems/livingWorld/seed.js`, with `hash32` from world/blockHash.js and the
//! mulberry32 generator from systems/wind/wind.js): every resident, schedule and crowd is rolled from these, so a
//! client that draws the same seeds sees the same town.

use dfo_sheet::js::to_int32;

/// The living world's salt: changing it re-rolls every resident in the world.
pub const LW_SALT: u32 = 0x11fe;

/// `hash32(...ns)`: each part read as a uint32 (`n >>> 0`), mixed in.
pub fn hash32(ns: &[f64]) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for &n in ns {
        h ^= to_int32(n) as u32;
        h = h.wrapping_mul(0x01000193);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b3c6d);
        h ^= h >> 12;
    }
    h
}

/// `lwSeed(...parts)`: a seed from a few small integers, under the living world's salt.
pub fn lw_seed(parts: &[f64]) -> u32 {
    let mut all = Vec::with_capacity(parts.len() + 1);
    all.push(f64::from(LW_SALT));
    all.extend_from_slice(parts);
    hash32(&all)
}

/// `lwRoll(...parts)`: one draw in [0, 1) on `lw_seed(parts)`.
pub fn lw_roll(parts: &[f64]) -> f64 {
    f64::from(lw_seed(parts)) / 4294967296.0
}

/// `seededRng(seed)`: mulberry32, draws in [0, 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeededRng {
    a: u32,
}

impl SeededRng {
    pub fn new(seed: u32) -> Self {
        SeededRng { a: seed }
    }

    /// The next draw.
    pub fn next_f64(&mut self) -> f64 {
        self.a = self.a.wrapping_add(0x6d2b79f5);
        let mut t = self.a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4294967296.0
    }
}

/// `lwRng(...parts)`: a generator on `lw_seed(parts)`.
pub fn lw_rng(parts: &[f64]) -> SeededRng {
    SeededRng::new(lw_seed(parts))
}

/// `rollInt(rng, lo, hi)`: an integer in [lo, hi].
pub fn roll_int(rng: &mut SeededRng, lo: f64, hi: f64) -> f64 {
    lo + (rng.next_f64() * (hi - lo + 1.0)).floor()
}

/// `pickOf(rng, list)`: one entry of a list (`None` for an empty one).
pub fn pick_of<'a, T>(rng: &mut SeededRng, list: &'a [T]) -> Option<&'a T> {
    let i = (rng.next_f64() * list.len() as f64).floor() as usize;
    list.get(i.checked_rem(list.len())?)
}

/// `pickWeighted(rng, weights)`: one key by weight, in the weights' order; none above zero answers `None` and draws
/// nothing. A JS caller's integer-like keys walk first, ascending (`for...in`): list them so.
pub fn pick_weighted<'a, K>(rng: &mut SeededRng, weights: &'a [(K, f64)]) -> Option<&'a K> {
    let total: f64 = weights.iter().filter(|(_, w)| *w > 0.0).map(|(_, w)| w).sum();
    if !(total > 0.0) {
        return None;
    }
    let mut r = rng.next_f64() * total;
    let mut last = None;
    for (k, w) in weights.iter().filter(|(_, w)| *w > 0.0) {
        last = Some(k);
        r -= w;
        if r < 0.0 {
            return Some(k);
        }
    }
    last
}

/// `textSeed(s)`: a short string as a small integer, FNV-1a over its UTF-16 code units.
pub fn text_seed(s: &str) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for c in s.encode_utf16() {
        h ^= u32::from(c);
        h = h.wrapping_mul(0x01000193);
    }
    h
}
