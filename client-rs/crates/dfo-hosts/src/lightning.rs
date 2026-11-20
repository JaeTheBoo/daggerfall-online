//! The lightning itself (src/systems/lightning.js): a strike's kind and its train of return strokes, its brightness
//! over time, a cloud-to-ground channel as a stepped leader with branches, the hosts' store of the strikes burning now
//! and the light the nearest one throws, and the storm overhead's own strikes. Every strike is a function of its seed,
//! so everyone who sees a storm sees the same channel and the same flicker. Display only.
// `!(x > 0.0)` keeps the JS's NaN arm: a NaN is not past the line.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use std::f64::consts::PI;

/// The share of strikes that reach the ground.
pub const CG_SHARE: f64 = 0.3;
/// Real seconds a strike can burn.
pub const BOLT_LIFE_S: f64 = 1.0;
/// A return stroke's peak falls away over this (seconds), and glows on over GLOW_DECAY_S at GLOW_SHARE of it.
pub const STROKE_DECAY_S: f64 = 0.035;
pub const GLOW_DECAY_S: f64 = 0.18;
pub const GLOW_SHARE: f64 = 0.18;
/// A leader's step, metres, and how far a step kinks sideways as a share of it.
pub const LEADER_STEP_M: f64 = 30.0;
pub const LEADER_KINK: f64 = 0.55;
/// The chance a branch splits off a step of the main channel.
pub const BRANCH_CHANCE: f64 = 0.14;
pub const FLASH_TOWARD_M: f64 = 300.0;
pub const FLASH_UP_M: f64 = 250.0;
pub const FLASH_RANGE_M: f64 = 900.0;
pub const FLASH_REACH_M: f64 = 3500.0;
pub const FLASH_COLOR: [f64; 3] = [0.78, 0.84, 1.0];
/// The Earth's mean radius, metres: how far a distant strike's foot drops below the eye's level.
pub const EARTH_R: f64 = 6371000.0;
pub const LOCAL_CG_SHARE: f64 = 0.6;
/// The base of a thunderstorm's cloud above the eye, metres.
pub const STORM_BASE_M: f64 = 500.0;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrikeKind {
    /// Cloud to ground: a channel below the cloud.
    Cg,
    /// In the cloud: no channel.
    Ic,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub t: f64,
    pub peak: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Strike {
    pub kind: StrikeKind,
    pub strokes: Vec<Stroke>,
    pub seed: u32,
}

/// src/systems/lightning.js strikeOf: a strike's kind and its strokes from its seed; `force` sets the kind.
pub fn strike_of(seed: u32, force: Option<StrikeKind>) -> Strike {
    let mut r = seeded_rng(seed);
    let kind = force.unwrap_or_else(|| if r() < CG_SHARE { StrikeKind::Cg } else { StrikeKind::Ic });
    let mut strokes = Vec::new();
    let mut t = 0.0;
    if kind == StrikeKind::Cg {
        let n = 2 + (r() * 3.0).floor() as usize;
        for i in 0..n {
            strokes.push(Stroke { t, peak: if i == 0 { 1.0 } else { 0.45 + 0.4 * r() } });
            t += 0.04 + 0.07 * r();
        }
    } else {
        let n = 2 + (r() * 4.0).floor() as usize;
        for _ in 0..n {
            strokes.push(Stroke { t, peak: 0.35 + 0.45 * r() });
            t += 0.06 + 0.18 * r();
        }
    }
    Strike { kind, strokes, seed }
}

/// src/systems/lightning.js flickerAt: the strike's brightness `age` seconds after it fired, 0..1.
pub fn flicker_at(strike: &Strike, age: f64) -> f64 {
    if !(age >= 0.0) || age >= BOLT_LIFE_S {
        return 0.0;
    }
    let mut b = 0.0;
    for s in &strike.strokes {
        let a = age - s.t;
        if a < 0.0 {
            continue;
        }
        b += s.peak * ((-a / STROKE_DECAY_S).exp() + GLOW_SHARE * (-a / GLOW_DECAY_S).exp());
    }
    b.min(1.0)
}

/// src/systems/lightning.js boltPath: a cloud-to-ground channel from `top` down to `ground_y`, as segments of seven floats
/// [x0, y0, z0, x1, y1, z1, weight] (1 the main channel, less along a branch). The main channel ends on the ground.
pub fn bolt_path(seed: u32, top: [f64; 3], ground_y: f64) -> Vec<f32> {
    let mut r = seeded_rng(seed ^ 0x5bd1e995);
    let mut out: Vec<f64> = Vec::new();
    let height = (top[1] - ground_y).max(1.0);
    let n = ((height / LEADER_STEP_M + 0.5).floor()).clamp(6.0, 80.0) as usize;
    let dy = height / n as f64;
    let (mut x, mut y, mut z, mut hx, mut hz) = (top[0], top[1], top[2], 0.0, 0.0);
    for i in 0..n {
        hx = 0.45 * hx + (r() - 0.5) * 2.0 * LEADER_KINK * dy;
        hz = 0.45 * hz + (r() - 0.5) * 2.0 * LEADER_KINK * dy;
        let ey = if i == n - 1 {
            ground_y
        } else {
            ground_y.max(y - ((y - ground_y) / (n - i) as f64) * (0.75 + 0.5 * r()))
        };
        let (nx, nz) = (x + hx, z + hz);
        out.extend_from_slice(&[x, y, z, nx, ey, nz, 1.0]);
        if (i as f64) < n as f64 * 0.8 && r() < BRANCH_CHANCE {
            let steps = (((n - i) as f64) * (0.2 + 0.4 * r()) + 0.5).floor() as usize;
            branch(&mut r, &mut out, dy, ground_y, [nx, ey, nz], hx, hz, steps, 0.55, 1);
        }
        x = nx;
        y = ey;
        z = nz;
        if y <= ground_y {
            break;
        }
    }
    out.into_iter().map(|v| v as f32).collect()
}

#[allow(clippy::too_many_arguments)]
fn branch(
    r: &mut impl FnMut() -> f64,
    out: &mut Vec<f64>,
    dy: f64,
    ground_y: f64,
    at: [f64; 3],
    px: f64,
    pz: f64,
    steps: usize,
    w: f64,
    depth: u32,
) {
    let [mut bx, mut by, mut bz] = at;
    let ox = (r() - 0.5) * 2.0;
    let oz = (r() - 0.5) * 2.0;
    let l = ox.hypot(oz);
    let l = if l == 0.0 { 1.0 } else { l };
    let mut ax = px * 0.5 + (ox / l) * dy * 0.6;
    let mut az = pz * 0.5 + (oz / l) * dy * 0.6;
    for k in 0..steps {
        ax = 0.5 * ax + (r() - 0.5) * 2.0 * LEADER_KINK * dy;
        az = 0.5 * az + (r() - 0.5) * 2.0 * LEADER_KINK * dy;
        let (cx, cz) = (bx + ax, bz + az);
        let cy = (ground_y + dy).max(by - dy * (0.4 + 0.5 * r()));
        let wk = w * (1.0 - k as f64 / (steps.max(1) as f64));
        out.extend_from_slice(&[bx, by, bz, cx, cy, cz, wk]);
        if depth < 2 && r() < BRANCH_CHANCE * 0.6 {
            let s = (((steps - k) as f64) * 0.5 + 0.5).floor() as usize;
            branch(r, out, dy, ground_y, [cx, cy, cz], ax, az, s, wk * 0.6, depth + 1);
        }
        bx = cx;
        by = cy;
        bz = cz;
    }
}

/// A strike handed to the field: at (x, z) in host metres, its cloud's base and its ground there.
#[derive(Clone, Debug, PartialEq)]
pub struct StrikeAt {
    pub x: f64,
    pub z: f64,
    pub ground_y: f64,
    pub base_y: f64,
    pub seed: u32,
    /// A storm's envelope, 0..1.
    pub strength: f64,
    pub kind: Option<StrikeKind>,
    /// The real second it fired.
    pub at: f64,
    /// A tagged strike replaces its own.
    pub tag: Option<&'static str>,
    /// A strike's own colour for its channel, and for the light it throws.
    pub color: Option<[f64; 3]>,
    pub flash_color: Option<[f64; 3]>,
}

/// A channel to draw this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Bolt {
    pub segs: Vec<f32>,
    pub bright: f64,
    pub color: Option<[f64; 3]>,
}

/// The renderer's flash light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flash {
    pub at: [f64; 3],
    pub range: f64,
    pub color: [f64; 3],
}

struct Live {
    s: StrikeAt,
    strike: Strike,
    segs: Option<Vec<f32>>,
}

/// src/systems/lightning.js createBoltField: the strikes burning now (at most 16).
#[derive(Default)]
pub struct BoltField {
    live: Vec<Live>,
}

impl BoltField {
    pub fn add(&mut self, s: StrikeAt) -> Strike {
        if let Some(tag) = s.tag {
            self.live.retain(|l| l.s.tag != Some(tag));
        }
        let strike = strike_of(s.seed, s.kind);
        let segs = (strike.kind == StrikeKind::Cg).then(|| bolt_path(strike.seed, [s.x, s.base_y, s.z], s.ground_y));
        self.live.push(Live { s, strike: strike.clone(), segs });
        if self.live.len() > 16 {
            self.live.remove(0);
        }
        strike
    }

    /// The channels to draw and the light the nearest burning ground strike throws, seen from `eye`.
    pub fn tick(&mut self, seconds: f64, eye: Option<[f64; 3]>) -> (Vec<Bolt>, Option<Flash>) {
        self.live.retain(|l| !(seconds - l.s.at >= BOLT_LIFE_S || seconds < l.s.at - 1.0));
        let (mut bolts, mut flash, mut best) = (Vec::new(), None, 0.0);
        for b in &self.live {
            let bright = flicker_at(&b.strike, seconds - b.s.at) * b.s.strength;
            if !(bright > 0.0) {
                continue;
            }
            if let Some(segs) = &b.segs {
                bolts.push(Bolt { segs: segs.clone(), bright, color: b.s.color });
            }
            let Some(eye) = eye else { continue };
            if b.strike.kind != StrikeKind::Cg {
                continue;
            }
            let d = (b.s.x - eye[0]).hypot(b.s.z - eye[2]);
            let reach = bright * (1.0 - d / FLASH_REACH_M);
            if reach > best {
                best = reach;
                let k = 3.0 * reach;
                let t = d.min(FLASH_TOWARD_M) / d.max(1e-6);
                let fc = b.s.flash_color.unwrap_or(FLASH_COLOR);
                flash = Some(Flash {
                    at: [eye[0] + (b.s.x - eye[0]) * t, eye[1] + FLASH_UP_M, eye[2] + (b.s.z - eye[2]) * t],
                    range: FLASH_RANGE_M,
                    color: [fc[0] * k, fc[1] * k, fc[2] * k],
                });
            }
        }
        (bolts, flash)
    }

    pub fn count(&self) -> usize {
        self.live.len()
    }

    pub fn reset(&mut self) {
        self.live.clear();
    }
}

/// src/systems/lightning.js strikeColumn: (base_y, ground_y) of a strike at (x, z) seen from `eye`, both dropped by the
/// Earth's curve at that distance.
pub fn strike_column(eye: [f64; 3], x: f64, z: f64, base_above: f64, eye_height: f64) -> (f64, f64) {
    let d = (x - eye[0]).hypot(z - eye[2]);
    let drop = (d * d) / (2.0 * EARTH_R);
    (eye[1] + base_above - drop, eye[1] - eye_height - drop)
}

/// The storm overhead's strike: where it lands from the eye and its kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalStrike {
    pub dx: f64,
    pub dz: f64,
    pub distance: f64,
    pub kind: StrikeKind,
}

/// src/systems/lightning.js localStrike: a crack lands 600 m to 4 km off, a roll (`far`) 2.5 to 8 km.
pub fn local_strike(seed: u32, far: bool) -> LocalStrike {
    let mut r = seeded_rng(seed ^ 0x2545f491);
    let distance = if far { 2500.0 + 5500.0 * r() } else { 600.0 + 3400.0 * r() };
    let bearing = r() * 2.0 * PI;
    let kind = if r() < if far { CG_SHARE * 0.5 } else { LOCAL_CG_SHARE } { StrikeKind::Cg } else { StrikeKind::Ic };
    LocalStrike { dx: bearing.sin() * distance, dz: bearing.cos() * distance, distance, kind }
}

/// A distant storm's strike fired this frame, in host metres.
#[derive(Clone, Debug, PartialEq)]
pub struct DistantStrike {
    pub x: f64,
    pub z: f64,
    pub seed: u32,
    pub kind: Option<StrikeKind>,
    pub strength: f64,
    pub color: Option<[f64; 3]>,
    pub flash_color: Option<[f64; 3]>,
}

/// The storm overhead's LightningPlayer, as far as the lights read it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StormPlayer {
    pub strikes: u32,
    /// Its last clip was a far roll.
    pub last_roll: bool,
}

/// What a frame hands the storm lights.
pub struct StormFrame<'a> {
    pub seconds: f64,
    pub eye: [f64; 3],
    pub eye_height: f64,
    pub distant: &'a [DistantStrike],
    pub player: Option<StormPlayer>,
    /// Whether the overhead storm is the one shown.
    pub shown: bool,
    /// The `?bolttest=<metres>` door: one ground strike that far east, held at its first peak.
    pub test: f64,
}

/// src/systems/lightning.js createStormLights: the hosts' one call a frame.
#[derive(Default)]
pub struct StormLights {
    field: BoltField,
    seen: Option<u32>,
}

impl StormLights {
    pub fn frame(&mut self, f: &StormFrame) -> (Vec<Bolt>, Option<Flash>) {
        let column = |x: f64, z: f64| strike_column(f.eye, x, z, STORM_BASE_M, f.eye_height);
        let strike = |x: f64, z: f64, seed: u32, kind: Option<StrikeKind>, strength: f64| {
            let (base_y, ground_y) = column(x, z);
            StrikeAt {
                x,
                z,
                ground_y,
                base_y,
                seed,
                strength,
                kind,
                at: f.seconds,
                tag: None,
                color: None,
                flash_color: None,
            }
        };
        if f.test > 0.0 {
            let s = strike(f.eye[0] + f.test, f.eye[2], 0x51f15eed, Some(StrikeKind::Cg), 1.0);
            self.field.add(StrikeAt { tag: Some("test"), ..s });
        }
        for s in f.distant {
            let a = strike(s.x, s.z, s.seed, s.kind, s.strength);
            self.field.add(StrikeAt { color: s.color, flash_color: s.flash_color, ..a });
        }
        let count = f.player.map(|p| p.strikes);
        if let (Some(c), Some(seen), Some(p)) = (count, self.seen, f.player) {
            if c != seen && f.shown {
                let seed = c.wrapping_mul(0x9e3779b1) ^ ((f.seconds * 1000.0).floor() as i64 as u32);
                let l = local_strike(seed, p.last_roll);
                self.field.add(strike(f.eye[0] + l.dx, f.eye[2] + l.dz, seed, Some(l.kind), 1.0));
            }
        }
        self.seen = count;
        self.field.tick(f.seconds, Some(f.eye))
    }

    pub fn reset(&mut self) {
        self.field.reset();
        self.seen = None;
    }
}
