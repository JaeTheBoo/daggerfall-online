//! `src/world/sunbabySky.js`: the sun baby live event's sky, its law. The event's weight on this client, the sun's
//! faces in turn on the shared clock (the baby, its wrath, Todd), the wrath's fireballs on seeded slots so every client
//! sees the same, where the sun stands, and the land's haze, ambient, key light and water sky under it. Drawn only:
//! nothing here is applied to a player.
//!
//! The flower sky's own shader (the JS's SUNBABY_GLSL) is the renderer's, not this module's.

use crate::makers::js::{cos, sin};
use crate::makers::paint::rng;
use std::f64::consts::PI;

pub type Rgb = [f64; 3];

/// The live event this draws (src/net/wire.js LIVE_EVENTS).
pub const SUNBABY_EVENT: &str = "sunbaby";
/// Real seconds the sun takes to rise on a player watching the event begin, and to set as it ends.
pub const SUNBABY_FADE_S: f64 = 8.0;
/// The weather the land wears while the event is up.
pub const SUNBABY_WEATHER: &str = "sunny";

pub const SUNBABY_ZENITH: Rgb = [0.18, 0.52, 0.93];
pub const SUNBABY_HORIZON: Rgb = [0.7, 0.88, 1.0];
pub const SUNBABY_PETALS: [Rgb; 6] =
    [[1.0, 0.56, 0.74], [1.0, 0.9, 0.36], [1.0, 0.98, 0.95], [0.78, 0.6, 1.0], [1.0, 0.36, 0.34], [0.55, 0.8, 1.0]];
pub const SUNBABY_HEART: Rgb = [1.0, 0.72, 0.16];
pub const SUNBABY_DENSITY: [f64; 2] = [0.72, 0.6];

pub const SUNBABY_SUN_RADIUS: f64 = 0.19;
pub const SUNBABY_SUN_ELEV_DEG: f64 = 30.0;
pub const SUNBABY_SUN_SET_DEG: f64 = -24.0;
/// The sun's bearing, radians from +x toward +z.
pub const SUNBABY_SUN_BEARING: f64 = 0.4;
pub const SUNBABY_SKIN: Rgb = [1.0, 0.84, 0.7];
pub const SUNBABY_RIM: Rgb = [1.0, 0.8, 0.18];
pub const SUNBABY_RAY: Rgb = [1.0, 0.86, 0.3];
pub const SUNBABY_BLUSH: Rgb = [1.0, 0.52, 0.58];
pub const SUNBABY_MOUTH: Rgb = [0.55, 0.12, 0.14];
pub const SUNBABY_TONGUE: Rgb = [1.0, 0.45, 0.52];
pub const SUNBABY_EYE: Rgb = [0.3, 0.16, 0.1];
/// The ambient the land is lifted toward at full weight: noon's, warmed.
pub const SUNBABY_AMBIENT: Rgb = [0.95, 0.92, 0.84];

/// A face of the sun.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Baby,
    Evil,
    Todd,
}

impl Face {
    pub fn key(self) -> &'static str {
        match self {
            Face::Baby => "baby",
            Face::Evil => "evil",
            Face::Todd => "todd",
        }
    }
}

/// One cycle of the faces from the stage's moment: each face and its real seconds; the cycle wraps.
pub const SUNBABY_PHASES: [(Face, f64); 4] =
    [(Face::Baby, 60.0), (Face::Evil, 45.0), (Face::Baby, 30.0), (Face::Todd, 30.0)];
pub const SUNBABY_CYCLE_S: f64 = 165.0;
/// Real seconds one face takes to morph into the next.
pub const SUNBABY_MORPH_S: f64 = 1.0;

/// What a watching player is told when the face changes.
pub fn sunbaby_face_line(face: Face) -> &'static str {
    match face {
        Face::Evil => "The sun baby stops laughing. Its eyes burn, and fire rains on Daggerfall!",
        Face::Baby => "The sun baby giggles again.",
        Face::Todd => "The sun baby becomes Todd Howard. Sixteen times the flowers. It just works.",
    }
}

pub const SUNBABY_WRATH_ZENITH: Rgb = [0.22, 0.02, 0.03];
pub const SUNBABY_WRATH_HORIZON: Rgb = [0.92, 0.32, 0.1];
pub const SUNBABY_EMBERS: [Rgb; 2] = [[0.18, 0.03, 0.02], [1.0, 0.42, 0.06]];
pub const SUNBABY_WRATH_HEART: Rgb = [1.0, 0.86, 0.32];
pub const SUNBABY_WRATH_SKIN: Rgb = [0.84, 0.18, 0.12];
pub const SUNBABY_WRATH_RIM: Rgb = [0.45, 0.04, 0.03];
pub const SUNBABY_WRATH_RAY: Rgb = [1.0, 0.34, 0.06];
pub const SUNBABY_WRATH_EYE: Rgb = [1.0, 0.88, 0.22];
pub const SUNBABY_WRATH_DARK: Rgb = [0.14, 0.01, 0.01];
pub const SUNBABY_WRATH_FIRE: Rgb = [1.0, 0.48, 0.08];
pub const SUNBABY_WRATH_TOOTH: Rgb = [1.0, 0.95, 0.82];
pub const SUNBABY_WRATH_HORN: Rgb = [0.32, 0.05, 0.04];
pub const SUNBABY_WRATH_TINT: Rgb = [1.0, 0.52, 0.4];
pub const SUNBABY_TODD_SKIN: Rgb = [0.96, 0.78, 0.64];
pub const SUNBABY_TODD_HAIR: Rgb = [0.25, 0.17, 0.11];
pub const SUNBABY_TODD_IRIS: Rgb = [0.35, 0.24, 0.16];
pub const SUNBABY_TODD_LIP: Rgb = [0.7, 0.36, 0.34];
pub const SUNBABY_TODD_TOOTH: Rgb = [0.98, 0.97, 0.93];
pub const SUNBABY_TODD_DETAIL: u32 = 4;
pub const SUNBABY_TODD_PHOTO_FIT: f64 = 0.9;

pub const SUNBABY_FIRE_SLOT_MS: f64 = 250.0;
pub const SUNBABY_FIRE_CHANCE: f64 = 0.7;
pub const SUNBABY_FIRE_SLOTS_MAX: f64 = 8.0;
pub const SUNBABY_FIRE_SALT: u32 = 0x5b0b;
pub const SUNBABY_FIRE_NEAR_M: f64 = 8.0;
pub const SUNBABY_FIRE_SPLIT_M: f64 = 30.0;
pub const SUNBABY_FIRE_FAR_M: f64 = 120.0;
pub const SUNBABY_FIRE_NEAR_SHARE: f64 = 0.35;
pub const SUNBABY_FIRE_SPREAD: f64 = 0.6;
pub const SUNBABY_FIRE_ELEV_DEG: [f64; 2] = [58.0, 80.0];
pub const SUNBABY_FIRE_FALL_M: f64 = 90.0;

fn clamp01(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x.clamp(0.0, 1.0)
    }
}

fn mix3(a: Rgb, b: Rgb, t: f64) -> Rgb {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// src/world/dreadSky.js slotHash: one hash for the shared clock's slot (its int32).
pub fn slot_hash(slot: f64) -> u32 {
    let mut h = (slot as i64 as u32).wrapping_mul(0x9e3779b1) ^ 0x7f4a7c15;
    h = (h ^ (h >> 15)).wrapping_mul(0x85ebca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2ae35);
    h ^ (h >> 16)
}

/// The sun's face at a moment: the faces' weights (the baby the rest) and whether the wrath is whole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Phase {
    pub index: usize,
    pub face: Face,
    pub evil: f64,
    pub todd: f64,
    pub fire: bool,
}

/// sunbabyPhase: the face `since_s` real seconds after the stage, smoothed over SUNBABY_MORPH_S at each phase's head;
/// the first phase of the first cycle comes whole, and a time before the stage (or none) is its first moment.
pub fn sunbaby_phase(since_s: f64) -> Phase {
    let n = SUNBABY_PHASES.len();
    let since = if since_s.is_finite() && since_s > 0.0 { since_s } else { 0.0 };
    let t = since % SUNBABY_CYCLE_S;
    let (mut start, mut index) = (0.0, 0);
    while index < n - 1 && t >= start + SUNBABY_PHASES[index].1 {
        start += SUNBABY_PHASES[index].1;
        index += 1;
    }
    let face = SUNBABY_PHASES[index].0;
    let from = if index == 0 && since < SUNBABY_CYCLE_S { face } else { SUNBABY_PHASES[(index + n - 1) % n].0 };
    let x = clamp01((t - start) / SUNBABY_MORPH_S);
    let k = x * x * (3.0 - 2.0 * x);
    let w = |f: Face| (if from == f { 1.0 - k } else { 0.0 }) + (if face == f { k } else { 0.0 });
    Phase { index, face, evil: w(Face::Evil), todd: w(Face::Todd), fire: face == Face::Evil && k == 1.0 }
}

/// The event's weight on this client (0..1) and the face last framed.
#[derive(Clone, Debug)]
pub struct Sunbaby {
    target: f64,
    weight: f64,
    at: f64,
    seen: Option<Face>,
}

impl Default for Sunbaby {
    fn default() -> Self {
        Sunbaby { target: 0.0, weight: 0.0, at: f64::NAN, seen: None }
    }
}

impl Sunbaby {
    pub fn new() -> Sunbaby {
        Sunbaby::default()
    }

    /// The hub's word: the live event's kind and its moment (ms on the shared clock), or none. A change the player
    /// watched (`live`) fades over SUNBABY_FADE_S; one they did not is whole at once.
    pub fn set(&mut self, ev: Option<(&str, f64)>, live: bool) {
        self.target = if ev.is_some_and(|e| e.0 == SUNBABY_EVENT) { 1.0 } else { 0.0 };
        if !live {
            self.weight = self.target;
        }
        if self.target == 1.0 {
            self.at = ev.map_or(f64::NAN, |e| e.1);
        }
        self.seen = None;
    }

    /// The phase at `shared_ms`, and the line for a face that changed under a player who saw the last one.
    pub fn frame(&mut self, shared_ms: f64) -> (Phase, Option<&'static str>) {
        let p = sunbaby_phase((shared_ms - self.at) / 1000.0);
        let on = self.target == 1.0;
        let line = (on && self.seen.is_some_and(|s| s != p.face)).then(|| sunbaby_face_line(p.face));
        self.seen = on.then_some(p.face);
        (p, line)
    }

    /// Walk the weight toward the word by `dt` seconds and answer it.
    pub fn tick(&mut self, dt: f64) -> f64 {
        let step = (if dt.is_nan() { 0.0 } else { dt.max(0.0) }) / SUNBABY_FADE_S;
        self.weight = if self.weight < self.target {
            self.target.min(self.weight + step)
        } else {
            self.target.max(self.weight - step)
        };
        self.weight
    }

    pub fn weight(&self) -> f64 {
        self.weight
    }

    /// The word itself: what the weather follows at once while the sky fades.
    pub fn on(&self) -> bool {
        self.target == 1.0
    }
}

/// A scheduled fireball: where it lands round the eye (`bearing` radians from +z toward +x, `distance` metres) and the
/// line it falls down (`az` radians from +x toward +z, `elev` radians).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireSlot {
    pub at_ms: f64,
    pub seed: u32,
    pub bearing: f64,
    pub distance: f64,
    pub az: f64,
    pub elev: f64,
}

/// sunbabyFireballs: the fireballs of the slots in (from_ms, to_ms] of the shared clock, the latest
/// SUNBABY_FIRE_SLOTS_MAX slots at most.
pub fn sunbaby_fireballs(from_ms: f64, to_ms: f64) -> Vec<FireSlot> {
    let mut out = Vec::new();
    if to_ms.is_nan() || from_ms.is_nan() || to_ms <= from_ms {
        return out;
    }
    let last = (to_ms / SUNBABY_FIRE_SLOT_MS).floor();
    let first = (from_ms / SUNBABY_FIRE_SLOT_MS).floor().max(last - SUNBABY_FIRE_SLOTS_MAX + 1.0);
    let [e0, e1] = SUNBABY_FIRE_ELEV_DEG;
    let mut slot = first;
    while slot <= last {
        let seed = slot_hash(slot) ^ SUNBABY_FIRE_SALT;
        let mut r = rng(seed);
        let s = slot;
        slot += 1.0;
        if r() >= SUNBABY_FIRE_CHANCE {
            continue;
        }
        let at_ms = (s + r()) * SUNBABY_FIRE_SLOT_MS;
        if at_ms <= from_ms || at_ms > to_ms {
            continue;
        }
        let distance = if r() < SUNBABY_FIRE_NEAR_SHARE {
            SUNBABY_FIRE_NEAR_M + (SUNBABY_FIRE_SPLIT_M - SUNBABY_FIRE_NEAR_M) * r()
        } else {
            SUNBABY_FIRE_SPLIT_M + (SUNBABY_FIRE_FAR_M - SUNBABY_FIRE_SPLIT_M) * r()
        };
        let bearing = r() * 2.0 * PI;
        let az = SUNBABY_SUN_BEARING + (r() - 0.5) * 2.0 * SUNBABY_FIRE_SPREAD;
        let elev = ((e0 + (e1 - e0) * r()) * PI) / 180.0;
        out.push(FireSlot { at_ms, seed, bearing, distance, az, elev });
    }
    out
}

/// A fireball's fall: from SUNBABY_FIRE_FALL_M up its line to the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fireball {
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub seed: u32,
}

/// sunbabyFireball: a scheduled fireball placed round `eye`, landing on `ground(x, z)` (the eye's height where it
/// answers nothing finite).
pub fn sunbaby_fireball(s: &FireSlot, eye: [f64; 3], ground: Option<&dyn Fn(f64, f64) -> f64>) -> Fireball {
    let x = eye[0] + sin(s.bearing) * s.distance;
    let z = eye[2] + cos(s.bearing) * s.distance;
    let g = ground.map_or(f64::NAN, |g| g(x, z));
    let y = if g.is_finite() { g } else { eye[1] };
    let (c, f) = (cos(s.elev), SUNBABY_FIRE_FALL_M);
    let up = [c * cos(s.az), sin(s.elev), c * sin(s.az)];
    Fireball { from: [x + up[0] * f, y + up[1] * f, z + up[2] * f], to: [x, y, z], seed: s.seed }
}

/// The fire on this client: each exterior frame's new fireballs while the wrath burns, no backlog after.
#[derive(Clone, Debug, Default)]
pub struct SunbabyRain {
    last_ms: Option<f64>,
}

impl SunbabyRain {
    pub fn tick(
        &mut self,
        shared_ms: f64,
        eye: [f64; 3],
        fire: bool,
        ground: Option<&dyn Fn(f64, f64) -> f64>,
    ) -> Vec<Fireball> {
        if self.last_ms.is_some_and(|l| shared_ms < l) {
            self.last_ms = None; // the clock went back: start again from now
        }
        let out = match self.last_ms {
            Some(l) if fire => {
                sunbaby_fireballs(l, shared_ms).iter().map(|s| sunbaby_fireball(s, eye, ground)).collect()
            }
            _ => Vec::new(),
        };
        self.last_ms = Some(shared_ms);
        out
    }

    /// Forget the place (a jump, a load).
    pub fn reset(&mut self) {
        self.last_ms = None;
    }
}

/// sunbabySunDir: the sun's unit direction (y up) at weight `w`, eased so it slows as it climbs.
pub fn sunbaby_sun_dir(w: f64) -> [f64; 3] {
    let k = clamp01(w);
    let e = 1.0 - libm::pow(1.0 - k, 3.0);
    let elev = ((SUNBABY_SUN_SET_DEG + (SUNBABY_SUN_ELEV_DEG - SUNBABY_SUN_SET_DEG) * e) * PI) / 180.0;
    let c = cos(elev);
    [c * cos(SUNBABY_SUN_BEARING), sin(elev), c * sin(SUNBABY_SUN_BEARING)]
}

/// sunbabyHaze: the fog toward the flower sky's horizon by `w`, the burning horizon's by `evil`.
pub fn sunbaby_haze(rgb: Rgb, w: f64, evil: f64) -> Rgb {
    mix3(rgb, mix3(SUNBABY_HORIZON, SUNBABY_WRATH_HORIZON, clamp01(evil)), clamp01(w))
}

/// sunbabyLight: the ambient lifted toward SUNBABY_AMBIENT by `w` (never darkened), reddened by `evil`.
pub fn sunbaby_light(rgb: Rgb, w: f64, evil: f64) -> [f32; 3] {
    let k = clamp01(w);
    let e = clamp01(evil) * k;
    std::array::from_fn(|i| {
        ((rgb[i] + (SUNBABY_AMBIENT[i] - rgb[i]).max(0.0) * k) * (1.0 + (SUNBABY_WRATH_TINT[i] - 1.0) * e)) as f32
    })
}

/// sunbabyKey: the sun's key light reddened toward SUNBABY_WRATH_TINT by `w` x `evil`.
pub fn sunbaby_key(rgb: Rgb, w: f64, evil: f64) -> [f32; 3] {
    let e = clamp01(evil) * clamp01(w);
    std::array::from_fn(|i| (rgb[i] * (1.0 + (SUNBABY_WRATH_TINT[i] - 1.0) * e)) as f32)
}

/// The sky the water mirrors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterSky {
    pub zenith: Rgb,
    pub horizon: Rgb,
}

/// sunbabyWaterSky: the water's sky toward the flower sky's by `w`, the burning sky's by `evil`.
pub fn sunbaby_water_sky(ws: Option<WaterSky>, w: f64, evil: f64) -> Option<WaterSky> {
    let (k, e) = (clamp01(w), clamp01(evil));
    match ws {
        Some(ws) if k > 0.0 => Some(WaterSky {
            zenith: mix3(ws.zenith, mix3(SUNBABY_ZENITH, SUNBABY_WRATH_ZENITH, e), k),
            horizon: mix3(ws.horizon, mix3(SUNBABY_HORIZON, SUNBABY_WRATH_HORIZON, e), k),
        }),
        _ => ws,
    }
}
