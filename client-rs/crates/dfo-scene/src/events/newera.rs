//! The New Era's show (`src/world/newEraEvent.js`): its phases on the shared clock, the gunship's orbit round the eye,
//! the bombs and their mushroom clouds, the shake, the sky's cracks and the shards the picture peels away in.

use super::m::{self, atan2, cos, sin};
use super::{clamp01, cross, lerp, seed_of, seeded_rng, smooth, stage_seed, unit3, Weight, V3};
use crate::makers::js::{hypot, PI};

pub const NEWERA_EVENT: &str = "newera";
pub const NEWERA_FADE_S: f64 = 3.0;

/// The show's phases and their real seconds; it plays once.
pub const NEWERA_PHASES: [(&str, f64); 7] = [
    ("rumble", 6.0),
    ("flyin", 12.0),
    ("bombs", 30.0),
    ("crack", 14.0),
    ("peel", 16.0),
    ("canvas", 18.0),
    ("dawn", 10.0),
];
pub const NEWERA_SHOW_S: f64 = 106.0;
/// The second each phase starts.
pub mod at {
    pub const RUMBLE: f64 = 0.0;
    pub const FLYIN: f64 = 6.0;
    pub const BOMBS: f64 = 18.0;
    pub const CRACK: f64 = 48.0;
    pub const PEEL: f64 = 62.0;
    pub const CANVAS: f64 = 78.0;
    pub const DAWN: f64 = 96.0;
}
pub const NEWERA_SCREEN_CRACK_AT: f64 = 59.0;
pub const NEWERA_SCREEN_CRACK_S: f64 = 5.0;
pub const NEWERA_PEEL_EACH: f64 = 0.3;
pub const SHARD_COLS: usize = 7;
pub const SHARD_ROWS: usize = 5;
pub const SHARD_JITTER: f64 = 0.38;

/// The gunship: its scale, its orbit (radius, height, bank, seconds a turn), its way in and its leaving.
pub mod plane {
    pub const SCALE: f64 = 7.0;
    pub const ORBIT_R: f64 = 950.0;
    pub const ALT: f64 = 420.0;
    pub const BANK_DEG: f64 = 18.0;
    pub const ORBIT_S: f64 = 48.0;
    pub const IN_FROM: f64 = 4000.0;
    pub const IN_ALT: f64 = 760.0;
    pub const IN_SPEED: f64 = 540.0;
    pub const OUT_AT: f64 = 50.0;
    pub const OUT_S: f64 = 12.0;
    pub const OUT_ACCEL: f64 = 50.0;
    pub const OUT_CLIMB: f64 = 600.0;
}
pub const NEWERA_NEIGHS: [f64; 3] = [8.0, 30.0, 51.0];
pub const NEWERA_DROPS: [f64; 5] = [21.0, 26.0, 31.5, 37.0, 42.5];
pub const NEWERA_FALL_S: f64 = 6.0;
pub const NEWERA_BLAST_R: [f64; 2] = [2000.0, 3100.0];
pub const NEWERA_SHOCK_SPEED: f64 = 480.0;
pub const NEWERA_BOMB_SCALE: f64 = 9.0;
/// The mushroom cloud's measures.
pub mod cloud {
    pub const H: f64 = 1300.0;
    pub const CLIMB_S: f64 = 5.0;
    pub const CAP_R: f64 = 430.0;
    pub const STEM_R: f64 = 95.0;
    pub const BASE_R: [f64; 2] = [140.0, 900.0];
    pub const COOL_S: f64 = 3.5;
    pub const STEM: u32 = 12;
    pub const CAP: u32 = 20;
    pub const CROWN: u32 = 6;
    pub const SKIRT: u32 = 14;
}
pub const NEWERA_FLASH_PEAK: f64 = 0.92;
pub const NEWERA_FLASH_FADE: f64 = 2.2;
pub const NEWERA_GLOW_S: f64 = 6.0;
/// The ground's cracks: reach, grid cells, a cell's metres, the walk before the grid is laid again.
pub const NEWERA_GROUND: [f64; 4] = [150.0, 48.0, 12.0, 25.0];
pub const NEWERA_SKY_CRACKS: u32 = 3;

pub const NEWERA_HULL: V3 = [0.36, 0.38, 0.4];
pub const NEWERA_HULL_DARK: V3 = [0.22, 0.23, 0.25];
pub const NEWERA_GUN: V3 = [0.12, 0.12, 0.13];
pub const NEWERA_COAT: V3 = [0.45, 0.27, 0.13];
pub const NEWERA_MANE: V3 = [0.08, 0.06, 0.05];
pub const NEWERA_BLAZE: V3 = [0.93, 0.91, 0.87];
pub const NEWERA_EYE: V3 = [0.03, 0.03, 0.03];
pub const NEWERA_BOMB: V3 = [0.55, 0.52, 0.2];
pub const NEWERA_FIRE: [V3; 3] = [[1.0, 0.98, 0.9], [1.0, 0.78, 0.35], [0.92, 0.36, 0.08]];
pub const NEWERA_SMOKE: V3 = [0.4, 0.34, 0.3];
pub const NEWERA_BURN: V3 = [0.95, 0.5, 0.2];
pub const NEWERA_WHITE: V3 = [1.0, 1.0, 1.0];
pub const NEWERA_PAPER: V3 = [0.93, 0.92, 0.9];
pub const NEWERA_PAPER_FOLD: V3 = [0.62, 0.6, 0.58];
pub const NEWERA_INK: V3 = [0.06, 0.06, 0.07];

/// The cues (keys of the lines the text core says) and the second each is said.
pub const NEWERA_CUES: [(&str, f64); 7] = [
    ("rumble", 0.0),
    ("plane", 7.0),
    ("bombs", NEWERA_DROPS[0]),
    ("crack", at::CRACK),
    ("peel", at::PEEL),
    ("voice", 80.0),
    ("dawn", at::DAWN),
];
/// The deep voice's phrases: the second each is spoken (keys newera.voice1, newera.voice2).
pub const NEWERA_VOICE: [f64; 2] = [80.0, 84.5];
pub const NEWERA_CAPTION_IN_S: f64 = 1.2;
pub const NEWERA_CAPTION_OUT_S: f64 = 3.0;

const SEED0: u32 = 0x9e7e4a;

/// The event's weight and owed cue (createNewEra).
pub fn create_new_era() -> Weight {
    Weight::new(NEWERA_FADE_S)
}

/// The show at a second (newEraPhase).
#[derive(Clone, Debug, PartialEq)]
pub struct Phase {
    pub t: f64,
    pub index: usize,
    pub phase: &'static str,
    pub into: f64,
    pub done: bool,
    pub world: bool,
    pub crack: f64,
    pub screen_crack: f64,
    pub peel: f64,
    pub white: f64,
    pub burn: f64,
    pub caption: [f64; 2],
}

/// The show `since_s` real seconds after the stage; a time before it is its first moment.
pub fn new_era_phase(since_s: f64) -> Phase {
    let sec = if since_s.is_finite() && since_s > 0.0 { since_s } else { 0.0 };
    let done = sec >= NEWERA_SHOW_S;
    let (mut start, mut index) = (0.0, 0);
    while index < NEWERA_PHASES.len() - 1 && sec >= start + NEWERA_PHASES[index].1 {
        start += NEWERA_PHASES[index].1;
        index += 1;
    }
    let (phase, length) = NEWERA_PHASES[index];
    let into = sec - start;
    let world = !done && sec < at::CANVAS;
    let crack = if world { smooth((sec - at::CRACK) / NEWERA_PHASES[3].1) } else { 0.0 };
    let screen_crack = if world { clamp01((sec - NEWERA_SCREEN_CRACK_AT) / NEWERA_SCREEN_CRACK_S) } else { 0.0 };
    let peel = if world { clamp01((sec - at::PEEL) / NEWERA_PHASES[4].1) } else { 0.0 };
    let white = if !done && phase == "canvas" {
        1.0
    } else if !done && phase == "dawn" {
        1.0 - smooth(into / length)
    } else {
        0.0
    };
    let first_land = NEWERA_DROPS[0] + NEWERA_FALL_S;
    let burn = if world { 0.6 * smooth((sec - first_land) / 6.0) + 0.4 * smooth((sec - at::CRACK) / 8.0) } else { 0.0 };
    let caption = NEWERA_VOICE.map(|row| {
        if done || sec < row {
            return 0.0;
        }
        smooth((sec - row) / NEWERA_CAPTION_IN_S) * (1.0 - smooth((sec - at::DAWN) / NEWERA_CAPTION_OUT_S))
    });
    Phase { t: sec, index, phase, into, done, world, crack, screen_crack, peel, white, burn, caption }
}

/// The newest cue's index at `sec`.
pub fn new_era_cue(sec: f64) -> usize {
    let mut i = 0;
    while i < NEWERA_CUES.len() - 1 && sec >= NEWERA_CUES[i + 1].1 {
        i += 1;
    }
    i
}

/// The orbit's first angle (radians from +z toward +x), seeded by the stage's moment.
pub fn new_era_bearing(at: f64) -> f64 {
    seeded_rng(seed_of(SEED0, &[stage_seed(at), 7.0]))() * 2.0 * PI
}

/// The gunship's place round the eye at `sec`, eye-relative metres.
fn plane_spot(sec: f64, theta0: f64) -> V3 {
    use plane::*;
    let omega = (2.0 * PI) / ORBIT_S;
    let orbit_at = at::BOMBS;
    let orbit = |th: f64| [ORBIT_R * sin(th), ALT, ORBIT_R * cos(th)];
    let tangent = |th: f64| [cos(th), 0.0, -sin(th)];
    if sec < orbit_at {
        // in along the orbit's tangent: a Hermite ease that meets the orbit at its own speed
        let span = orbit_at - at::FLYIN;
        let k = clamp01((sec - at::FLYIN) / span);
        let speed = omega * ORBIT_R;
        let (k2, k3) = (k * k, k * k * k);
        let along = (k3 - 2.0 * k2 + k) * IN_SPEED * span + (-2.0 * k3 + 3.0 * k2) * IN_FROM + (k3 - k2) * speed * span;
        let (entry, way) = (orbit(theta0), tangent(theta0));
        let back = IN_FROM - along;
        return [entry[0] - way[0] * back, lerp(IN_ALT, ALT, smooth(k)), entry[2] - way[2] * back];
    }
    if sec < OUT_AT {
        return orbit(theta0 + omega * (sec - orbit_at));
    }
    let exit_theta = theta0 + omega * (OUT_AT - orbit_at);
    let gone = sec - OUT_AT;
    let (exit, way) = (orbit(exit_theta), tangent(exit_theta));
    let along = omega * ORBIT_R * gone + 0.5 * OUT_ACCEL * gone * gone;
    let climb = OUT_CLIMB * m::pow(gone / OUT_S, 2.0);
    [exit[0] + way[0] * along, ALT + climb, exit[2] + way[2] * along]
}

/// Where the gunship is at `sec` (newEraPlane).
#[derive(Clone, Debug, PartialEq)]
pub struct Plane {
    pub on: bool,
    pub pos: V3,
    pub forward: V3,
    pub up: V3,
    pub left: V3,
    pub bank: f64,
}

/// The gunship at `sec` for the stage at `at` (ms): its place, its frame banked toward the orbit's middle.
pub fn new_era_plane(sec: f64, at: f64) -> Plane {
    use plane::*;
    let on = (at::FLYIN..OUT_AT + OUT_S).contains(&sec);
    let theta0 = new_era_bearing(at);
    let pos = plane_spot(sec, theta0);
    let (ahead, behind) = (plane_spot(sec + 0.05, theta0), plane_spot(sec - 0.05, theta0));
    let forward = unit3([ahead[0] - behind[0], ahead[1] - behind[1], ahead[2] - behind[2]]);
    let middle = unit3([-pos[0], 0.0, -pos[2]]);
    let bank_in = smooth((sec - (at::BOMBS - 2.0)) / 2.0) * (1.0 - smooth((sec - OUT_AT) / 2.0));
    let bank = ((BANK_DEG * PI) / 180.0) * bank_in;
    let leaned = unit3([middle[0] * sin(bank), cos(bank), middle[2] * sin(bank)]);
    let left = unit3(cross(leaned, forward));
    let up = unit3(cross(forward, left));
    Plane { on, pos, forward, up, left, bank }
}

/// One bomb of a stage (newEraDrops).
#[derive(Clone, Debug, PartialEq)]
pub struct Drop {
    pub index: usize,
    pub drop_at: f64,
    pub land_at: f64,
    pub boom_at: f64,
    pub from: V3,
    pub to: [f64; 2],
    pub dist: f64,
    pub seed: u32,
}

/// The drops of a stage: where each lets go, where it lands and when its shock reaches the eye.
pub fn new_era_drops(at: f64) -> Vec<Drop> {
    NEWERA_DROPS
        .iter()
        .enumerate()
        .map(|(index, &drop_at)| {
            let seed = seed_of(SEED0, &[stage_seed(at), 300.0 + index as f64]);
            let mut draw = seeded_rng(seed);
            let from = new_era_plane(drop_at, at).pos;
            let bearing = atan2(from[0], from[2]) + (draw() - 0.5) * 1.1;
            let dist = lerp(NEWERA_BLAST_R[0], NEWERA_BLAST_R[1], draw());
            let land_at = drop_at + NEWERA_FALL_S;
            Drop {
                index,
                drop_at,
                land_at,
                boom_at: land_at + dist / NEWERA_SHOCK_SPEED,
                from,
                to: [dist * sin(bearing), dist * cos(bearing)],
                dist,
                seed,
            }
        })
        .collect()
}

/// A bomb `k` through its fall from `start` to `end`: [pos, dir].
pub fn new_era_bomb_at(start: V3, end: V3, k: f64) -> [V3; 2] {
    let s = clamp01(k);
    let pos = [lerp(start[0], end[0], s), start[1] + (end[1] - start[1]) * s * s, lerp(start[2], end[2], s)];
    let dir = unit3([end[0] - start[0], 2.0 * s.max(0.08) * (end[1] - start[1]), end[2] - start[2]]);
    [pos, dir]
}

/// A blast's flash on the picture `age` seconds after it lands.
pub fn new_era_flash_of(age: f64) -> f64 {
    if age >= 0.0 && age.is_finite() {
        NEWERA_FLASH_PEAK * m::exp(-age * NEWERA_FLASH_FADE)
    } else {
        0.0
    }
}

/// Every blast's flash at `sec`, together (at most 1).
pub fn new_era_flash(drops: &[Drop], sec: f64) -> f64 {
    1f64.min(drops.iter().fold(0.0, |sum, d| sum + new_era_flash_of(sec - d.land_at)))
}

/// How hard the camera shakes at `sec` (0..10).
pub fn new_era_shake(sec: f64, drops: &[Drop]) -> f64 {
    if !(0.0..NEWERA_SHOW_S).contains(&sec) {
        return 0.0;
    }
    let mut shake = 0.0;
    if sec < at::FLYIN {
        shake = 1.5 + 2.5 * smooth(sec / at::FLYIN) + 0.8 * sin(sec * 9.0);
    } else if sec < at::BOMBS {
        shake = 1.2 * (1.0 - smooth((sec - at::FLYIN) / 6.0));
    } else if sec < at::CRACK {
        shake = 0.4;
    } else if sec < at::PEEL {
        shake = 2.0 + 4.0 * ((sec - at::CRACK) / (at::PEEL - at::CRACK));
    } else if sec < at::CANVAS {
        shake = 2.5 * (1.0 - (sec - at::PEEL) / (at::CANVAS - at::PEEL));
    }
    for d in drops {
        let age = sec - d.boom_at;
        if (0.0..4.0).contains(&age) {
            shake = f64::max(shake, 9.0 * m::exp(-age * 1.6));
        }
    }
    for row in NEWERA_VOICE {
        let age = sec - row;
        if (0.0..1.5).contains(&age) {
            shake = f64::max(shake, 3.0 * m::exp(-age * 3.0));
        }
    }
    shake.clamp(0.0, 10.0)
}

/// A puff of a mushroom cloud: metres from ground zero (y up), its radius, its heat (fire 1 to smoke 0), its alpha.
#[derive(Clone, Debug, PartialEq)]
pub struct Puff {
    pub at: V3,
    pub size: f64,
    pub heat: f64,
    pub alpha: f64,
}

/// The mushroom cloud `age` seconds after its bomb lands: the fireball, the stem, the cap's ring and crown, the skirt.
#[allow(clippy::approx_constant)] // the JS turns by its own 6.283
pub fn new_era_cloud(age: f64, seed: u32) -> Vec<Puff> {
    use cloud::*;
    let mut out = Vec::new();
    if age.is_nan() || age < 0.0 {
        return out;
    }
    let grow = 1.0 - m::exp(-age / CLIMB_S);
    let height = H * (0.12 + 0.88 * grow);
    let cap_r = CAP_R * (0.3 + 0.7 * (1.0 - m::exp(-age / 4.0)));
    let heat0 = m::exp(-age / COOL_S);
    let alpha = clamp01(age / 0.25);
    let turn = (seed % 997) as f64 / 997.0;
    if age < 2.5 {
        let a = alpha * (1.0 - smooth((age - 1.5) / 1.0));
        out.push(Puff { at: [0.0, height * 0.9, 0.0], size: cap_r * 1.3, heat: 1.0, alpha: a });
    }
    for k in 0..STEM {
        let y = height * ((k as f64 + 0.5) / STEM as f64) * 0.92;
        let widen = 1.0 + 1.4 * m::pow(1.0 - y / height, 3.0);
        let radius = STEM_R * (0.6 + 0.4 * grow) * widen;
        let wobble = turn * 6.283 + k as f64 * 1.7 + age * 0.5;
        out.push(Puff {
            at: [sin(wobble) * radius * 0.25, y, cos(wobble) * radius * 0.25],
            size: radius * 1.9,
            heat: heat0 * (0.4 + 0.6 * (y / height)),
            alpha: alpha * 0.9,
        });
    }
    for j in 0..CAP {
        let around = (2.0 * PI * j as f64) / CAP as f64 + turn * 6.283;
        let roll = age * 0.35 + j as f64 * 0.9;
        let ring = cap_r * 0.62 + cos(roll) * cap_r * 0.36;
        out.push(Puff {
            at: [cos(around) * ring, height + sin(roll) * cap_r * 0.29, sin(around) * ring],
            size: cap_r * 0.55,
            heat: heat0 * if sin(roll) < 0.0 { 1.0 } else { 0.7 },
            alpha: alpha * 0.95,
        });
    }
    for j in 0..CROWN {
        let around = (2.0 * PI * j as f64) / CROWN as f64 + turn * 3.1;
        out.push(Puff {
            at: [cos(around) * cap_r * 0.3, height + cap_r * 0.28, sin(around) * cap_r * 0.3],
            size: cap_r * 0.62,
            heat: heat0 * 0.9,
            alpha: alpha * 0.95,
        });
    }
    let spread = BASE_R[0] + (BASE_R[1] - BASE_R[0]) * (1.0 - m::exp(-age / 7.0));
    for j in 0..SKIRT {
        let around = (2.0 * PI * j as f64) / SKIRT as f64 + turn * 2.3;
        out.push(Puff {
            at: [cos(around) * spread, 30.0 + 20.0 * grow, sin(around) * spread],
            size: 160.0 + 80.0 * grow,
            heat: heat0 * 0.3,
            alpha: alpha * 0.75 * (1.0 - 0.3 * grow),
        });
    }
    out
}

/// The shock's dome `age` seconds after its bomb lands `dist` from the eye: [radius, alpha].
pub fn new_era_dome(age: f64, dist: f64) -> [f64; 2] {
    if age.is_nan() || age < 0.0 {
        return [0.0, 0.0];
    }
    let radius = NEWERA_SHOCK_SPEED * age;
    let reach = dist + 600.0;
    [radius, if radius < reach { 0.55 * (1.0 - radius / reach) } else { 0.0 }]
}

/// The sky's cracks of a stage: the unit ways they start from, and the crack pattern's offset.
pub fn new_era_sky_cracks(at: f64) -> (Vec<V3>, V3) {
    let mut draw = seeded_rng(seed_of(SEED0, &[stage_seed(at), 900.0]));
    let from = (0..NEWERA_SKY_CRACKS)
        .map(|_| {
            let around = draw() * 2.0 * PI;
            let elev = ((15.0 + 45.0 * draw()) * PI) / 180.0;
            [cos(elev) * sin(around), sin(elev), cos(elev) * cos(around)]
        })
        .collect();
    let offset = [draw() * 40.0, draw() * 40.0, draw() * 40.0];
    (from, offset)
}

/// A convex polygon clipped to the half plane where dot(point - mid, way) <= 0.
fn clip_half(poly: &[[f64; 2]], mid: [f64; 2], way: [f64; 2]) -> Vec<[f64; 2]> {
    let side = |p: [f64; 2]| (p[0] - mid[0]) * way[0] + (p[1] - mid[1]) * way[1];
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let (here, next) = (poly[i], poly[(i + 1) % poly.len()]);
        let (sh, sn) = (side(here), side(next));
        if sh <= 0.0 {
            out.push(here);
        }
        if (sh <= 0.0) != (sn <= 0.0) {
            let k = sh / (sh - sn);
            out.push([lerp(here[0], next[0], k), lerp(here[1], next[1], k)]);
        }
    }
    out
}

/// A shard the picture peels away in.
#[derive(Clone, Debug, PartialEq)]
pub struct Shard {
    pub poly: Vec<[f64; 2]>,
    pub centre: [f64; 2],
    pub start: f64,
    pub way: [f64; 2],
    pub delay: f64,
}

/// The Voronoi cells of a jittered grid over the unit square (x right, y down), each with its peel's start, the way
/// its fold travels and its edges' crack delay. Seeded.
pub fn new_era_shards(seed: f64) -> Vec<Shard> {
    let mut draw = seeded_rng(seed_of(SEED0, &[seed, 77.0]));
    let mut sites = Vec::new();
    for row in 0..SHARD_ROWS {
        for col in 0..SHARD_COLS {
            let x = (col as f64 + 0.5 + (draw() - 0.5) * 2.0 * SHARD_JITTER) / SHARD_COLS as f64;
            let y = (row as f64 + 0.5 + (draw() - 0.5) * 2.0 * SHARD_JITTER) / SHARD_ROWS as f64;
            sites.push([x, y]);
        }
    }
    let last_start = 1.0 - NEWERA_PEEL_EACH;
    let sqrt1_2 = std::f64::consts::FRAC_1_SQRT_2;
    sites
        .iter()
        .enumerate()
        .map(|(i, &site)| {
            let mut poly = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            for (j, &other) in sites.iter().enumerate() {
                if i != j {
                    let mid = [(site[0] + other[0]) / 2.0, (site[1] + other[1]) / 2.0];
                    poly = clip_half(&poly, mid, [other[0] - site[0], other[1] - site[1]]);
                }
            }
            let n = poly.len() as f64;
            let centre = poly.iter().fold([0.0, 0.0], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
            let tilt = (draw() - 0.5) * 1.2;
            let from_middle = hypot(&[centre[0] - 0.5, centre[1] - 0.5]) / sqrt1_2;
            let start = last_start * clamp01(0.72 * centre[1] + 0.28 * draw());
            Shard { poly, centre, start, way: [sin(tilt), cos(tilt)], delay: 0.6 * clamp01(from_middle) }
        })
        .collect()
}

/// How far a shard has peeled at the peel's progress.
pub fn new_era_peel_of(shard: &Shard, peel: f64) -> f64 {
    smooth((peel - shard.start) / NEWERA_PEEL_EACH)
}
