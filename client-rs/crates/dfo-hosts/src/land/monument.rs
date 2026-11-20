//! The monuments' pool (src/scenes/lefayMonumentHost.js): where a monument's stone stands on the ground, when its collider
//! may rise, the eye's boxes, what a press does, and the flowers thrown at it in flight and laid. The flowers are the
//! character's own pile and are never sent; the stone's mesh and pictures are dfo-scene's (`lefay`).
//!
//! The flower geometry (rings, the throw's rest and arc) is src/world/lefayMonument.js's, restated here because no crate
//! holds that file's display half yet.

/// The ground under it is read again every this many frames.
pub const LEFAY_GROUND_EVERY: u32 = 30;
/// The press reaches it as it reaches a static NPC (src/player/activate.js STATIC_NPC_ACTIVATION_DISTANCE).
pub const LEFAY_REACH: f64 = 256.0 * 0.025;
/// src/player/activate.js RAY_DISTANCE.
pub const RAY_DISTANCE: f64 = 3072.0 * 0.025;
/// A thrown flower leaves the hand this far under the eye, metres.
pub const TOSS_HAND_DROP: f64 = 0.35;
/// src/player/motor.js's capsule.
pub const CAPSULE_RADIUS: f64 = 0.35;
pub const CAPSULE_HEIGHT: f64 = 1.8;
/// The lowest step's corner radius, the steps' tops, the sunk foot and the gilt point (src/world/lefayMonument.js).
pub const STEP0_R: f64 = 2.8;
pub const STEP_TOPS: [f64; 3] = [0.3, 0.6, 0.9];
pub const MONUMENT_FOOT: f64 = 0.4;
pub const OBELISK_APEX: f64 = 6.95;
pub const CORNICE_HALF: f64 = 0.84;
/// The eye's two boxes round its middle: the steps, and the column (min x, y, z, max x, y, z).
pub const MONUMENT_BOXES: [[f64; 6]; 2] = [
    [-STEP0_R, 0.0, -STEP0_R, STEP0_R, STEP_TOPS[2], STEP0_R],
    [-CORNICE_HALF, 0.0, -CORNICE_HALF, CORNICE_HALF, OBELISK_APEX, CORNICE_HALF],
];
/// The flowers thrown: TEXTURE.254's records (src/systems/arena/arenaCrowd.js THROWN_FLOWERS), drawn at FLOWER_SCALE.
pub const LEFAY_FLOWERS: [(u32, u32); 5] = [(254, 26), (254, 27), (254, 11), (254, 12), (254, 29)];
pub const FLOWER_SCALE: f64 = 0.55;
/// A throw's flight (ms), its arc over the line (m), and the least time between two throws (ms).
pub const TOSS_MS: f64 = 850.0;
pub const TOSS_ARC: f64 = 0.9;
pub const TOSS_EVERY_MS: f64 = 1200.0;
pub const TOSS_SPREAD: f64 = 0.7;
/// Where a flower rests: each ring's height, radii and share of the throws.
pub const FLOWER_RINGS: [(f64, f64, f64, f64); 4] =
    [(0.9, 1.22, 1.32, 0.35), (0.6, 1.6, 1.9, 0.3), (0.3, 2.25, 2.5, 0.2), (0.0, 2.95, 3.3, 0.15)];

/// bodyTrapped: would its stone, stood with its middle at `at`, rise round a body whose feet are at `f`?
pub fn body_trapped(at: [f64; 3], f: [f64; 3]) -> bool {
    (f[0] - at[0]).hypot(f[2] - at[2]) < STEP0_R + CAPSULE_RADIUS
        && f[1] < at[1] + OBELISK_APEX
        && f[1] + CAPSULE_HEIGHT > at[1] - MONUMENT_FOOT
}

/// tossRest: a throw's rest `[deg, kind, ring, across]` from the thrower's bearing and four draws in [0, 1).
pub fn toss_rest(bearing: f64, mut rand: impl FnMut() -> f64) -> [i32; 4] {
    let mut pick = rand();
    let mut ring = FLOWER_RINGS.len() - 1;
    for (i, r) in FLOWER_RINGS.iter().enumerate() {
        if pick < r.3 {
            ring = i;
            break;
        }
        pick -= r.3;
    }
    let a = bearing + (rand() * 2.0 - 1.0) * TOSS_SPREAD;
    let deg = ((a * 180.0 / std::f64::consts::PI).round() as i32).rem_euclid(360);
    let kind = ((rand() * LEFAY_FLOWERS.len() as f64).floor() as i32).min(LEFAY_FLOWERS.len() as i32 - 1);
    let across = ((rand() * 10.0).floor() as i32).min(9);
    [deg, kind, ring as i32, across]
}

/// flowerPlace: a laid entry's place in the monument's frame (y up from its ground).
pub fn flower_place(e: [i32; 4]) -> [f64; 3] {
    let r = FLOWER_RINGS.get(e[2] as usize).copied().unwrap_or(FLOWER_RINGS[3]);
    let a = e[0] as f64 * std::f64::consts::PI / 180.0;
    let d = r.1 + (r.2 - r.1) * e[3] as f64 / 9.0;
    [a.sin() * d, r.0, a.cos() * d]
}

/// tossPoint: a flight's point at `k` from `from` to `to`, arced TOSS_ARC at its middle.
pub fn toss_point(from: [f64; 3], to: [f64; 3], k: f64) -> [f64; 3] {
    let t = k.clamp(0.0, 1.0);
    let u = 1.0 - t;
    let arc = if t > 0.0 && t < 1.0 { (std::f64::consts::PI * t).sin() * TOSS_ARC } else { 0.0 };
    [from[0] * u + to[0] * t, from[1] * u + to[1] * t + arc, from[2] * u + to[2] * t]
}

/// What a press on it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Read the inscription aloud.
    Read,
    /// Steal takes nothing.
    Steal,
    /// Throw a flower.
    Throw,
}

/// activate: the Read row (or Info mode with no row lit) reads, Steal mode takes nothing, anything else throws.
pub fn press_of(mode: &str, verb: Option<&str>) -> Press {
    match (verb, mode) {
        (Some("read"), _) | (None, "info") => Press::Read,
        (None, "steal") => Press::Steal,
        _ => Press::Throw,
    }
}

/// A flower in flight, in the monument's frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Toss {
    pub entry: [i32; 4],
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub at_ms: f64,
    /// The restore count when it was thrown: a save loaded since means it lands nowhere.
    pub gen: u32,
    pub pos: [f64; 3],
}

/// One monument's pool: where it stands and the flowers in flight.
#[derive(Default)]
pub struct Monument {
    /// Its middle on the ground ([x, y, z]), or None.
    pub at: Option<[f64; 3]>,
    ground_y: f64,
    frame_n: u32,
    ground_at: Option<([f64; 2], f64, u32)>,
    /// Its collider's place, or None while it is down.
    pub collider: Option<[f64; 3]>,
    pub tosses: Vec<Toss>,
    last_toss: Option<f64>,
}

impl Monument {
    /// One frame: `site` the scene x, z of its middle and the vertical compensation (None where it does not stand);
    /// `ground_at` the ground's height; `feet` the body's. Answers where it stands and the entries landed this frame
    /// (kept by the caller in the character's pile when their gen is the restore count).
    pub fn frame(
        &mut self,
        site: Option<[f64; 3]>,
        ground_at: impl Fn(f64, f64) -> f64,
        feet: Option<[f64; 3]>,
        now_ms: f64,
    ) -> (Option<[f64; 3]>, Vec<Toss>) {
        self.frame_n += 1;
        let Some(s) = site else {
            self.ground_y = f64::NAN;
            self.ground_at = None;
            self.at = None;
            self.collider = None;
            return (None, std::mem::take(&mut self.tosses));
        };
        let stale = match self.ground_at {
            Some((xz, comp, n)) => {
                xz != [s[0], s[1]]
                    || comp != s[2]
                    || !self.ground_y.is_finite()
                    || self.frame_n - n >= LEFAY_GROUND_EVERY
            }
            None => true,
        };
        if stale {
            self.ground_y = ground_at(s[0], s[1]);
            self.ground_at = Some(([s[0], s[1]], s[2], self.frame_n));
        }
        if !self.ground_y.is_finite() {
            self.at = None;
            self.collider = None;
            return (None, Vec::new());
        }
        let at = [s[0], self.ground_y, s[1]];
        self.at = Some(at);
        // the collider: moved with the land, or held back while a body stands where it would first rise
        if self.collider != Some(at) {
            let moved = self.collider.is_some();
            self.collider = None;
            if moved || !feet.is_some_and(|f| body_trapped(at, f)) {
                self.collider = Some(at);
            }
        }
        let mut landed = Vec::new();
        self.tosses.retain_mut(|f| {
            let k = (now_ms - f.at_ms) / TOSS_MS;
            if k >= 1.0 || now_ms < f.at_ms {
                landed.push(f.clone());
                return false;
            }
            f.pos = toss_point(f.from, f.to, k);
            true
        });
        (Some(at), landed)
    }

    /// throwFlower: at most one every TOSS_EVERY_MS, from under the eye toward its rest on the thrower's side.
    pub fn throw(&mut self, eye: Option<[f64; 3]>, now_ms: f64, gen: u32, rand: impl FnMut() -> f64) -> bool {
        let Some(at) = self.at else { return false };
        if self.last_toss.is_some_and(|t| now_ms - t < TOSS_EVERY_MS) {
            return false;
        }
        self.last_toss = Some(now_ms);
        let b = eye.map_or(0.0, |e| (e[0] - at[0]).atan2(e[2] - at[2]));
        let entry = toss_rest(if b.is_finite() { b } else { 0.0 }, rand);
        let to = flower_place(entry);
        let from = match eye {
            Some(e) => [e[0] - at[0], e[1] - TOSS_HAND_DROP - at[1], e[2] - at[2]],
            None => [to[0] * 1.6, to[1] + 1.5, to[2] * 1.6],
        };
        self.tosses.push(Toss { entry, from, to, at_ms: now_ms, gen, pos: [0.0; 3] });
        true
    }

    /// targets: the eye's boxes in the scene (min, max), none while it does not stand.
    pub fn targets(&self) -> Vec<([f64; 3], [f64; 3])> {
        let Some(a) = self.at else { return Vec::new() };
        MONUMENT_BOXES
            .iter()
            .map(|b| ([a[0] + b[0], a[1] + b[1], a[2] + b[2]], [a[0] + b[3], a[1] + b[4], a[2] + b[5]]))
            .collect()
    }

    /// A transition takes its collider down and lands what is in flight.
    pub fn destroy_all(&mut self) -> Vec<Toss> {
        self.at = None;
        self.collider = None;
        std::mem::take(&mut self.tosses)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trapped_bodies_hold_the_collider() {
        assert!(body_trapped([0.0; 3], [1.0, 0.0, 1.0]));
        assert!(!body_trapped([0.0; 3], [3.2, 0.0, 0.0]));
        assert!(!body_trapped([0.0; 3], [0.0, 7.0, 0.0]));
        let mut m = Monument::default();
        let (at, _) = m.frame(Some([10.0, 20.0, 0.0]), |_, _| 5.0, Some([10.0, 5.0, 20.0]), 0.0);
        assert_eq!(at, Some([10.0, 5.0, 20.0]));
        assert_eq!(m.collider, None);
        m.frame(Some([10.0, 20.0, 0.0]), |_, _| 5.0, Some([20.0, 5.0, 20.0]), 0.0);
        assert_eq!(m.collider, Some([10.0, 5.0, 20.0]));
        // moved with the land: a body on its steps keeps it
        m.frame(Some([11.0, 20.0, 0.0]), |_, _| 5.0, Some([11.0, 5.0, 20.0]), 0.0);
        assert_eq!(m.collider, Some([11.0, 5.0, 20.0]));
        assert_eq!(m.targets()[1].1, [11.0 + CORNICE_HALF, 5.0 + OBELISK_APEX, 20.0 + CORNICE_HALF]);
    }

    #[test]
    fn flowers_fly_and_land() {
        let mut m = Monument::default();
        m.frame(Some([0.0, 0.0, 0.0]), |_, _| 0.0, None, 0.0);
        let draws = [0.1, 0.5, 0.99, 0.95];
        let mut i = 0;
        assert!(m.throw(Some([0.0, 1.7, 5.0]), 1000.0, 0, || {
            i += 1;
            draws[i - 1]
        }));
        assert_eq!(m.tosses[0].entry, [0, 4, 0, 9]);
        assert!(!m.throw(Some([0.0, 1.7, 5.0]), 1500.0, 0, || 0.0));
        let (_, landed) = m.frame(Some([0.0, 0.0, 0.0]), |_, _| 0.0, None, 1425.0);
        assert!(landed.is_empty());
        assert!(m.tosses[0].pos[1] > 1.32);
        let (_, landed) = m.frame(Some([0.0, 0.0, 0.0]), |_, _| 0.0, None, 1850.0);
        assert_eq!(landed.len(), 1);
        assert_eq!(flower_place([0, 4, 0, 9]), [0.0, 0.9, 1.32]);
        assert_eq!(toss_point([0.0; 3], [1.0, 0.0, 0.0], 0.5), [0.5, TOSS_ARC, 0.0]);
    }

    #[test]
    fn presses() {
        assert_eq!(press_of("info", None), Press::Read);
        assert_eq!(press_of("grab", Some("read")), Press::Read);
        assert_eq!(press_of("steal", None), Press::Steal);
        assert_eq!(press_of("steal", Some("flowers")), Press::Throw);
        assert_eq!(press_of("grab", None), Press::Throw);
    }
}
