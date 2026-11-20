//! src/systems/travel: the journey's rules the client shows and predicts. Also the two small JS rules the systems A
//! ports share: `wind.js seededRng` (mulberry32) and `Math.round` with its -0.

pub mod bands;
pub mod dungeons;
pub mod far_places;
pub mod free_pull;
pub mod governor;
pub mod journey_bits;
pub mod lairs;
pub mod land_pieces;
pub mod map_state;
pub mod path_mode;
pub mod paths;
pub mod ports;
pub mod region_chase;
pub mod sea_mark;
pub mod town_walk;
pub mod view_filters;

/// `seededRng(seed)` (systems/wind/wind.js): mulberry32, a draw in [0, 1) a call.
pub fn seeded_rng(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// `Math.round`: halves up, and -0 for a number in [-0.5, -0].
pub fn js_round(x: f64) -> f64 {
    let r = crate::js::round(x);
    if r == 0.0 && (x < 0.0 || x.is_sign_negative()) {
        -0.0
    } else {
        r
    }
}
