//! The live events' shows, their drawn half: what the New Era (`src/world/newEraEvent.js`) and the Rocket
//! (`src/world/rocketEvent.js`) put in the sky and on the ground at each second of the shared clock. Pure: the passes
//! draw them, the hosts wire them. Their words and their made sounds are not here: the text core and the audio own those.
//! Drawn only: nothing here touches a player.

pub mod newera;
pub mod rocket;

/// The shows' transcendentals, as V8 rounds them.
pub(crate) mod m {
    pub use super::v8math::{atan2, cos, exp, pow, sin};
}
mod v8math;

use m::{cos, sin};

pub type V3 = [f64; 3];

/// `Math.max(0, Math.min(1, Number(x) || 0))`: NaN reads as 0.
pub fn clamp01(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x.clamp(0.0, 1.0)
    }
}

/// Smoothstep of clamp01(x).
pub fn smooth(x: f64) -> f64 {
    let k = clamp01(x);
    k * k * (3.0 - 2.0 * k)
}

pub fn lerp(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}

/// The JS's `x | 0` (ToInt32) as its 32 bits.
pub fn int32(x: f64) -> u32 {
    if x.is_finite() {
        (x.trunc().rem_euclid(4294967296.0)) as u32
    } else {
        0
    }
}

/// dreadSky.js slotHash: a slot's 32-bit hash.
pub fn slot_hash(slot: u32) -> u32 {
    let mut h = slot.wrapping_mul(0x9e3779b1) ^ 0x7f4a7c15;
    h = (h ^ (h >> 15)).wrapping_mul(0x85ebca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2ae35);
    h ^ (h >> 16)
}

/// slotHash folded over a few integers from `start` (each event's own seedOf).
pub fn seed_of(start: u32, parts: &[f64]) -> u32 {
    parts.iter().fold(start, |h, &p| slot_hash(h ^ int32(p)))
}

/// The stage's moment as the seeds read it: whole seconds.
pub fn stage_seed(at: f64) -> f64 {
    if at.is_finite() {
        (at / 1000.0).floor()
    } else {
        0.0
    }
}

/// wind.js seededRng: mulberry32.
pub fn seeded_rng(seed: u32) -> impl FnMut() -> f64 {
    crate::makers::paint::rng(seed)
}

pub fn hypot3(v: V3) -> f64 {
    crate::mesh::js_hypot(&v)
}

/// A unit vector (`|| 1` for a zero length).
pub fn unit3(v: V3) -> V3 {
    let l = hypot3(v);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [v[0] / l, v[1] / l, v[2] / l]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// A unit way at azimuth `a` (from +z toward +x) and elevation `e`.
pub fn sky_dir(a: f64, e: f64) -> V3 {
    [cos(e) * sin(a), sin(e), cos(e) * cos(a)]
}

/// An event's weight on a client and the cue a player watching is owed (createNewEra / createRocket, without the
/// words): `set` takes the hub's word, `tick` walks the weight over `fade` seconds, `frame` answers the cue owed.
#[derive(Clone, Debug)]
pub struct Weight {
    pub fade_s: f64,
    target: f64,
    pub weight: f64,
    pub at: f64,
    seen: Option<usize>,
    owed: bool,
}

impl Weight {
    pub fn new(fade_s: f64) -> Self {
        Weight { fade_s, target: 0.0, weight: 0.0, at: f64::NAN, seen: None, owed: false }
    }
    /// The hub's word: `Some(at)` while this event stands (its stage's moment, ms), `None` when it does not.
    pub fn set(&mut self, word: Option<f64>, live: bool) {
        self.target = if word.is_some() { 1.0 } else { 0.0 };
        if !live {
            self.weight = self.target;
        }
        if let Some(at) = word {
            self.at = at;
        }
        self.seen = None;
        self.owed = live && word.is_some();
    }
    pub fn on(&self) -> bool {
        self.target == 1.0
    }
    /// The cue owed at this frame, given the cue index the show is at and whether it is over.
    pub fn frame(&mut self, index: usize, done: bool) -> Option<usize> {
        let fresh = (self.seen.is_some() && self.seen != Some(index)) || (self.seen.is_none() && self.owed);
        let cue = (self.on() && !done && fresh).then_some(index);
        if self.on() {
            self.seen = Some(index);
            self.owed = false;
        } else {
            self.seen = None;
        }
        cue
    }
    pub fn tick(&mut self, dt: f64) -> f64 {
        let dt = if dt.is_nan() { 0.0 } else { dt };
        let step = dt.max(0.0) / self.fade_s;
        self.weight = if self.weight < self.target {
            self.target.min(self.weight + step)
        } else {
            self.target.max(self.weight - step)
        };
        self.weight
    }
}
