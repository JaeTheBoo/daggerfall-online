//! src/world/dreadSky.js: the dread's crimson grade on the sky and its lights (in Rust for the lights and as the GLSL a sky pass
//! includes, generated from the same stops), its weight's fade on this client, and the red storm's strikes, read off
//! the shared clock so every client sees the same seconds. The server says when the dread is on; this only draws it.

// `!(a > b)` as the JS's: a NaN reads as the comparison's false.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::makers::js::{cos, hypot, sin, PI};

/// The live event this draws (src/net/wire.js LIVE_EVENTS).
pub const DREAD_EVENT: &str = "dread";
/// Real seconds the dread takes to descend on a player watching it begin, and to lift.
pub const DREAD_FADE_S: f64 = 12.0;
/// The grade dims a colour's luminance by this before reading the ramp.
pub const DREAD_DIM: f64 = 0.85;
/// The crimson ramp's stops (dimmed luminance, display colour).
pub const DREAD_RAMP: [(f64, [f64; 3]); 3] =
    [(0.0, [0.05, 0.004, 0.012]), (0.35, [0.55, 0.07, 0.03]), (0.8, [1.0, 0.42, 0.12])];
const LUMA: [f64; 3] = [0.2126, 0.7152, 0.0722];

/// dreadRamp: the ramp's colour at dimmed luminance `l`, clamped to the ends.
pub fn dread_ramp(l: f64) -> [f64; 3] {
    let [s0, s1, s2] = DREAD_RAMP;
    // !(l > at): NaN reads the first stop, as the JS's does
    if l.partial_cmp(&s0.0) != Some(std::cmp::Ordering::Greater) {
        return s0.1;
    }
    let (a, b, t) = if l < s1.0 {
        (s0.1, s1.1, (l - s0.0) / (s1.0 - s0.0))
    } else {
        (s1.1, s2.1, 1f64.min((l - s1.0) / (s2.0 - s1.0)))
    };
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// dreadGrade: `rgb` graded toward the dread by `w` (0 untouched, 1 the ramp's colour for its luminance).
pub fn dread_grade(rgb: [f64; 3], w: f64) -> [f64; 3] {
    let k = 0f64.max(1f64.min(if w.is_nan() { 0.0 } else { w }));
    if k == 0.0 {
        return rgb;
    }
    let g = dread_ramp((LUMA[0] * rgb[0] + LUMA[1] * rgb[1] + LUMA[2] * rgb[2]) * DREAD_DIM);
    std::array::from_fn(|i| rgb[i] + (g[i] - rgb[i]) * k)
}

/// How much the dread takes off the sun's key light at full weight.
pub const DREAD_KEY_DIM: f64 = 0.45;
/// dreadLight: a light's colour under the dread, as the renderer takes it.
pub fn dread_light(rgb: [f64; 3], w: f64) -> [f32; 3] {
    dread_grade(rgb, w).map(|v| v as f32)
}

fn glsl_vec(c: [f64; 3]) -> String {
    format!("vec3({:.4}, {:.4}, {:.4})", c[0], c[1], c[2])
}

/// DREAD_GLSL: `vec3 dreadGrade(vec3 c, float w)`, generated from the stops, dim and weights.
pub fn dread_glsl() -> String {
    let [s0, s1, s2] = DREAD_RAMP;
    let f = |v: f64| format!("{v:.4}");
    format!(
        "
vec3 dreadRamp(float l) {{
  if (l < {}) return mix({}, {}, clamp((l - {}) / {}, 0.0, 1.0));
  return mix({}, {}, clamp((l - {}) / {}, 0.0, 1.0));
}}
vec3 dreadGrade(vec3 c, float w) {{
  if (w <= 0.0) return c;
  return mix(c, dreadRamp(dot(c, vec3({}, {}, {})) * {}), clamp(w, 0.0, 1.0));
}}
",
        f(s1.0),
        glsl_vec(s0.1),
        glsl_vec(s1.1),
        f(s0.0),
        f(s1.0 - s0.0),
        glsl_vec(s1.1),
        glsl_vec(s2.1),
        f(s1.0),
        f(s2.0 - s1.0),
        f(LUMA[0]),
        f(LUMA[1]),
        f(LUMA[2]),
        f(DREAD_DIM),
    )
}

/// createDread: the dread's weight on this client, 0..1, walking toward the hub's word.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dread {
    target: f64,
    pub weight: f64,
}

impl Dread {
    /// The hub's word (`on`: its live event is the dread); a change the player watched (`live`) fades, one they did
    /// not (a welcome) is whole.
    pub fn set(&mut self, on: bool, live: bool) {
        self.target = if on { 1.0 } else { 0.0 };
        if !live {
            self.weight = self.target;
        }
    }
    /// Walks the weight toward the word by `dt` seconds and answers it.
    pub fn tick(&mut self, dt: f64) -> f64 {
        let step = 0f64.max(if dt.is_nan() { 0.0 } else { dt }) / DREAD_FADE_S;
        self.weight = if self.weight < self.target {
            self.target.min(self.weight + step)
        } else {
            self.target.max(self.weight - step)
        };
        self.weight
    }
    pub fn on(&self) -> bool {
        self.target == 1.0
    }
}

/// The strike schedule's slot, ms of the shared clock.
pub const DREAD_SLOT_MS: f64 = 900.0;
/// The chance a slot holds a strike at full dread.
pub const DREAD_STRIKE_CHANCE: f64 = 0.28;
pub const DREAD_NEAR_M: f64 = 400.0;
pub const DREAD_FAR_M: f64 = 6000.0;
pub const DREAD_SPLIT_M: f64 = 1600.0;
pub const DREAD_NEAR_SHARE: f64 = 0.35;
/// The share of strikes that reach the ground; the rest light their cloud from inside.
pub const DREAD_CG_SHARE: f64 = 0.75;
pub const DREAD_BOLT_COLOR: [f64; 3] = [1.0, 0.16, 0.07];
pub const DREAD_FLASH_COLOR: [f64; 3] = [1.0, 0.22, 0.1];
/// The most slots one frame walks.
pub const DREAD_SLOTS_MAX: i64 = 8;
/// The weather the sky wears under the dread.
pub const DREAD_SKY_WORD: &str = "thunder";
/// How much of a burning red strike's brightness lights the whole cloud deck.
pub const DREAD_CLOUD_GLOW: f64 = 0.5;

// src/systems/distantStorms.js thunderOf's law and src/systems/ambientEffects.js AMBIENT_SOUNDS.storm's clips.
const SPEED_OF_SOUND: f64 = 343.0;
const THUNDER_AUDIBLE_M: f64 = 25000.0;
const THUNDER_CRACK_M: f64 = 4000.0;
pub const CLIP_THUNDER: u32 = 349;
pub const CLIP_ROLL: u32 = 350;

/// slotHash: a slot's 32-bit seed, the same on every client.
pub fn slot_hash(slot: i64) -> u32 {
    let mut h = (slot as i32 as u32).wrapping_mul(0x9e3779b1) ^ 0x7f4a7c15;
    h = (h ^ (h >> 15)).wrapping_mul(0x85ebca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2ae35);
    h ^ (h >> 16)
}

/// src/systems/wind/wind.js seededRng: mulberry32.
pub fn seeded_rng(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
}

/// src/systems/distantStorms.js thunderOf: (delay seconds, volume, clip), or None past hearing.
pub fn thunder_of(distance: f64) -> Option<(f64, f64, u32)> {
    // Math.max(0, NaN) is NaN in the JS: no hearing distance, the roll's clip
    if distance.is_nan() {
        return Some((f64::NAN, f64::NAN, CLIP_ROLL));
    }
    let d = 0f64.max(distance);
    if d >= THUNDER_AUDIBLE_M {
        return None;
    }
    let v = 1.0 - d / THUNDER_AUDIBLE_M;
    Some((d / SPEED_OF_SOUND, v * v, if d < THUNDER_CRACK_M { CLIP_THUNDER } else { CLIP_ROLL }))
}

/// Where a storm's strikes fall: its own schedule (`salt`, 0 the event's) and its distances.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub salt: u32,
    pub near: f64,
    pub split: f64,
    pub far: f64,
    pub near_share: f64,
}

impl Default for Ring {
    fn default() -> Self {
        Ring { salt: 0, near: DREAD_NEAR_M, split: DREAD_SPLIT_M, far: DREAD_FAR_M, near_share: DREAD_NEAR_SHARE }
    }
}

/// A strike: when, its seed, its bearing (radians from +z toward +x), its distance (m), ground or cloud, strength.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strike {
    pub at_ms: f64,
    pub seed: u32,
    pub bearing: f64,
    pub distance: f64,
    /// true a ground strike ('cg'), false a cloud's ('ic').
    pub ground: bool,
    pub strength: f64,
}

/// dreadStrikes: the strikes of the slots in (from_ms, to_ms] at weight `w`, at most DREAD_SLOTS_MAX slots.
pub fn dread_strikes(from_ms: f64, to_ms: f64, w: f64, ring: Ring) -> Vec<Strike> {
    let mut out = Vec::new();
    if !(w > 0.0) || !(to_ms > from_ms) {
        return out;
    }
    let last = (to_ms / DREAD_SLOT_MS).floor() as i64;
    let first = ((from_ms / DREAD_SLOT_MS).floor() as i64).max(last - DREAD_SLOTS_MAX + 1);
    for slot in first..=last {
        let seed = slot_hash(slot) ^ ring.salt;
        let mut r = seeded_rng(seed);
        if r() >= DREAD_STRIKE_CHANCE * 1f64.min(w) {
            continue;
        }
        let at_ms = (slot as f64 + r()) * DREAD_SLOT_MS;
        if at_ms <= from_ms || at_ms > to_ms {
            continue;
        }
        let near = r() < ring.near_share;
        let distance =
            if near { ring.near + (ring.split - ring.near) * r() } else { ring.split + (ring.far - ring.split) * r() };
        let bearing = r() * 2.0 * PI;
        let ground = r() < DREAD_CG_SHARE;
        out.push(Strike { at_ms, seed, bearing, distance, ground, strength: 0.8 + 0.2 * r() });
    }
    out
}

/// A strike placed round its centre (host metres) for the storm's lights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bolt {
    pub x: f64,
    pub z: f64,
    pub seed: u32,
    pub ground: bool,
    pub strength: f64,
}

/// Thunder due now: its clip, volume and place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub clip: u32,
    pub volume: f64,
    pub x: f64,
    pub z: f64,
}

/// createDreadStorm: the red storm on this client, ticked once an exterior frame.
#[derive(Clone, Debug, Default)]
pub struct DreadStorm {
    ring: Ring,
    last_ms: Option<f64>,
    /// (due ms, sound)
    thunder: Vec<(f64, Sound)>,
}

impl DreadStorm {
    pub fn new(ring: Ring) -> Self {
        DreadStorm { ring, last_ms: None, thunder: Vec::new() }
    }
    /// The strikes fired since the last tick round `centre` (else the eye), and the thunder due now. The first tick
    /// fires nothing; a clock that went back starts again from now.
    pub fn tick(
        &mut self,
        shared_ms: f64,
        eye: [f64; 3],
        weight: f64,
        centre: Option<[f64; 3]>,
    ) -> (Vec<Bolt>, Vec<Sound>) {
        let (mut strikes, mut sounds) = (Vec::new(), Vec::new());
        if self.last_ms.is_some_and(|l| shared_ms < l) {
            self.last_ms = None;
        }
        if let Some(last) = self.last_ms {
            let c = centre.unwrap_or(eye);
            for s in dread_strikes(last, shared_ms, weight, self.ring) {
                let (x, z) = (c[0] + sin(s.bearing) * s.distance, c[2] + cos(s.bearing) * s.distance);
                strikes.push(Bolt { x, z, seed: s.seed, ground: s.ground, strength: s.strength });
                let d = if centre.is_some() { hypot(&[x - eye[0], z - eye[2]]) } else { s.distance };
                if let Some((delay, volume, clip)) = thunder_of(d) {
                    self.thunder.push((s.at_ms + delay * 1000.0, Sound { clip, volume, x, z }));
                }
            }
        }
        self.last_ms = Some(shared_ms);
        for i in (0..self.thunder.len()).rev() {
            if self.thunder[i].0 > shared_ms {
                continue;
            }
            sounds.push(self.thunder.remove(i).1);
        }
        if self.thunder.len() > 32 {
            self.thunder.drain(..self.thunder.len() - 32);
        }
        (strikes, sounds)
    }
    /// Forgets the place (a jump, a load).
    pub fn reset(&mut self) {
        self.last_ms = None;
        self.thunder.clear();
    }
}

/// dreadCloudGlow: the deck's glow from the burning bolts, each (is it the dread's, its brightness); a storm's own
/// bolts light nothing.
pub fn dread_cloud_glow(bolts: &[(bool, f64)]) -> f64 {
    let best = bolts.iter().filter(|b| b.0).fold(0f64, |m, &(_, v)| if v > m { v } else { m });
    DREAD_CLOUD_GLOW * 1f64.min(best)
}
