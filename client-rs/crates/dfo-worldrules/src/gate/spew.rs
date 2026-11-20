//! src/world/gate/gateSpew.js: a fallen boss's spoils leave his chest one at a time, each on its own slot of a fan toward
//! the player's side of him, and fall, bounce and come to rest on the thrown torch's flight (src/scenes/droppedTorches.js:
//! the fixed 0.02 s step, gravity gathered on its own vector, the struck face reflecting it, rest once a bounce leaves
//! it under a fifth of the throw's speed). A throw that would carry a piece off the court is thrown softer.

#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's `!(a > b)` reads NaN as false; kept as written

use dfo_motor::jsmath;

/// src/scenes/droppedTorches.js `PROJECTILE_FIXED_DT`: the flight's fixed step, seconds.
pub const PROJECTILE_FIXED_DT: f64 = 0.02;
/// src/scenes/droppedTorches.js `PROJECTILE.gravityAccel` and `PROJECTILE.restFraction`.
pub const PROJECTILE_GRAVITY_ACCEL: f64 = -9.81;
pub const PROJECTILE_REST_FRACTION: f64 = 0.2;

/// A piece leaves this long after the one before it, ms.
pub const SPEW_GAP_MS: f64 = 220.0;
/// The throw's speed range, metres a second.
pub const SPEW_SPEED_MIN: f64 = 8.0;
pub const SPEW_SPEED_MAX: f64 = 13.0;
/// How far off the player's bearing a piece may leave, radians either side.
pub const SPEW_SPREAD: f64 = 1.6;
/// A piece's bearing stands this share of its slot's width in from either edge of it.
pub const SPEW_SLOT_MARGIN: f64 = 0.15;
/// How steeply up a piece leaves (its rise over its run).
pub const SPEW_RISE_MIN: f64 = 0.9;
pub const SPEW_RISE_MAX: f64 = 1.5;
/// The bounce a floor gives back.
pub const SPEW_BOUNCE: f64 = 0.5;
/// The torch's gravity drag at the mod's default strength.
pub const SPEW_GRAVITY_DRAG: f64 = 0.05;
/// A piece still in flight after this long is stood where it is, seconds.
pub const SPEW_FLIGHT_MAX_S: f64 = 6.0;
/// How many softer throws a launch is given, and how much softer each.
pub const SPEW_KEEP_TRIES: usize = 10;
pub const SPEW_KEEP_EASE: f64 = 0.84;

/// One piece's launch: when it leaves (ms after the fall), its unit direction and its speed (m/s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Launch {
    pub at: f64,
    pub dir: [f64; 3],
    pub speed: f64,
}

/// `spewLaunches`: each of `n` pieces' launch. The fan is cut in `n` slots dealt out in the rolls' order, each piece
/// jittered inside its own; a lone piece goes anywhere in the fan. `bearing` is the angle from him to the player
/// (atan2(dx, dz)). `rolls` is a seeded [0, 1) source; a roll outside it picks the nearest slot.
pub fn spew_launches(rolls: &mut dyn FnMut() -> f64, n: usize, bearing: f64) -> Vec<Launch> {
    let mut slots: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = jsmath::floor(rolls() * (i + 1) as f64);
        // shortcut: a roll outside [0, 1) (the JS writes past the list) is held to a slot, upgrade if a caller needs it.
        let j = if j.is_nan() || j < 0.0 { 0 } else { (j as usize).min(i) };
        slots.swap(i, j);
    }
    let mut out = Vec::with_capacity(n);
    for (i, &slot) in slots.iter().enumerate() {
        let u = if n > 1 {
            (slot as f64 + SPEW_SLOT_MARGIN + rolls() * (1.0 - 2.0 * SPEW_SLOT_MARGIN)) / n as f64
        } else {
            rolls()
        };
        let a = bearing + (u * 2.0 - 1.0) * SPEW_SPREAD;
        let rise = SPEW_RISE_MIN + rolls() * (SPEW_RISE_MAX - SPEW_RISE_MIN);
        let l = jsmath::hypot2(1.0, rise);
        let speed = SPEW_SPEED_MIN + rolls() * (SPEW_SPEED_MAX - SPEW_SPEED_MIN);
        out.push(Launch { at: i as f64 * SPEW_GAP_MS, dir: [jsmath::sin(a) / l, rise / l, jsmath::cos(a) / l], speed });
    }
    out
}

/// A piece in flight: where it is, the throw's direction and speeds, the gravity it has gathered, its clock, the
/// fixed step's carry, whether it rests and how often it bounced.
#[derive(Clone, Debug, PartialEq)]
pub struct SpewPiece {
    pub pos: [f64; 3],
    pub dir_start: [f64; 3],
    pub speed_start: f64,
    pub speed_current: f64,
    pub gravity: [f64; 3],
    pub t: f64,
    pub acc: f64,
    pub rest: bool,
    pub bounces: u32,
}

/// `spewPiece`: a piece leaving `from` on `launch`.
pub fn spew_piece(from: [f64; 3], launch: &Launch) -> SpewPiece {
    SpewPiece {
        pos: from,
        dir_start: launch.dir,
        speed_start: launch.speed,
        speed_current: launch.speed,
        gravity: [0.0; 3],
        t: 0.0,
        acc: 0.0,
        rest: false,
        bounces: 0,
    }
}

/// The first face a ray meets: how far along, and its normal (none: straight up).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    pub dist: f64,
    pub normal: Option<[f64; 3]>,
}

/// What a step did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpewStep {
    Fly,
    Bounce,
    Rest,
}

impl SpewStep {
    /// The JS's word for it.
    pub fn word(self) -> &'static str {
        match self {
            SpewStep::Fly => "fly",
            SpewStep::Bounce => "bounce",
            SpewStep::Rest => "rest",
        }
    }
}

/// A ray question: from, unit direction, length - the first face within it.
pub type SpewRay<'a> = dyn FnMut([f64; 3], [f64; 3], f64) -> Option<RayHit> + 'a;

/// `stepSpew`: one fixed step of the torch's flight. A face struck under a fifth of the throw's speed stands the piece
/// on it; faster, it bounces (reflected over the face, the bounce on its speed, its gravity dropped).
pub fn step_spew(p: &mut SpewPiece, ray: &mut SpewRay) -> SpewStep {
    if p.rest {
        return SpewStep::Rest;
    }
    p.t += PROJECTILE_FIXED_DT;
    p.gravity =
        [p.gravity[0], p.gravity[1] + PROJECTILE_GRAVITY_ACCEL * SPEW_GRAVITY_DRAG * PROJECTILE_FIXED_DT, p.gravity[2]];
    let step: [f64; 3] = std::array::from_fn(|k| p.dir_start[k] * p.speed_current * PROJECTILE_FIXED_DT + p.gravity[k]);
    let len = jsmath::hypot3(step[0], step[1], step[2]);
    if !(len > 0.0) {
        return SpewStep::Fly;
    }
    let dir = [step[0] / len, step[1] / len, step[2] / len];
    if let Some(hit) = ray(p.pos, dir, len).filter(|h| h.dist.is_finite()) {
        let point = [p.pos[0] + dir[0] * hit.dist, p.pos[1] + dir[1] * hit.dist, p.pos[2] + dir[2] * hit.dist];
        if p.speed_current < p.speed_start * PROJECTILE_REST_FRACTION {
            p.pos = point;
            p.rest = true;
            return SpewStep::Rest;
        }
        let n = hit.normal.unwrap_or([0.0, 1.0, 0.0]);
        let v = [p.dir_start[0], p.gravity[1], p.dir_start[2]];
        let vn = v[0] * n[0] + v[1] * n[1] + v[2] * n[2];
        p.dir_start = [v[0] - 2.0 * vn * n[0], v[1] - 2.0 * vn * n[1], v[2] - 2.0 * vn * n[2]];
        p.speed_current *= SPEW_BOUNCE;
        p.gravity = [0.0; 3];
        p.bounces += 1;
        p.pos = [point[0] + n[0] * 0.02, point[1] + n[1] * 0.02, point[2] + n[2] * 0.02];
        return SpewStep::Bounce;
    }
    p.pos = [p.pos[0] + step[0], p.pos[1] + step[1], p.pos[2] + step[2]];
    if p.t >= SPEW_FLIGHT_MAX_S {
        p.rest = true;
        return SpewStep::Rest;
    }
    SpewStep::Fly
}

/// `flySpew`: a piece through `dt` seconds of the fixed clock; what happened on the way (rest over bounce over fly).
pub fn fly_spew(p: &mut SpewPiece, dt: f64, ray: &mut SpewRay) -> SpewStep {
    let mut what = SpewStep::Fly;
    p.acc += jsmath::max(0.0, dt);
    while p.acc >= PROJECTILE_FIXED_DT && !p.rest {
        p.acc -= PROJECTILE_FIXED_DT;
        match step_spew(p, ray) {
            SpewStep::Rest => what = SpewStep::Rest,
            SpewStep::Bounce if what != SpewStep::Rest => what = SpewStep::Bounce,
            _ => {}
        }
    }
    what
}

/// `floorRayAt`: a floor at height `y` as a ray (the court's floor is one plane).
pub fn floor_ray_at(y: f64, from: [f64; 3], dir: [f64; 3], len: f64) -> Option<RayHit> {
    if !(dir[1] < 0.0) {
        return None;
    }
    let d = (from[1] - y) / -dir[1];
    (d >= 0.0 && d <= len).then_some(RayHit { dist: d, normal: Some([0.0, 1.0, 0.0]) })
}

/// `restOf`: where a launch from `from` comes to rest over a floor at `floor_y`, flown ahead (at most its flight's time).
pub fn rest_of(from: [f64; 3], launch: &Launch, floor_y: f64) -> [f64; 3] {
    let mut p = spew_piece(from, launch);
    let mut ray = |f: [f64; 3], d: [f64; 3], l: f64| floor_ray_at(floor_y, f, d, l);
    let most = (SPEW_FLIGHT_MAX_S / PROJECTILE_FIXED_DT).ceil() as usize;
    for _ in 0..=most {
        if p.rest {
            break;
        }
        step_spew(&mut p, &mut ray);
    }
    p.pos
}

/// The court that keeps its spoils: its centre, how far from it a piece may rest, and its floor's height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keep {
    pub centre: [f64; 3],
    pub r: f64,
    pub floor_y: f64,
}

/// `keepLaunch`: a launch whose piece rests within `keep.r` of the centre as it is; else thrown softer (SPEW_KEEP_EASE
/// a try) until it does, and past SPEW_KEEP_TRIES turned toward the centre at the softest throw.
pub fn keep_launch(from: [f64; 3], launch: &Launch, keep: Option<&Keep>) -> Launch {
    let Some(keep) = keep.filter(|k| k.r > 0.0 && k.floor_y.is_finite()) else { return *launch };
    let inside = |l: &Launch| {
        let p = rest_of(from, l, keep.floor_y);
        jsmath::hypot2(p[0] - keep.centre[0], p[2] - keep.centre[2]) <= keep.r
    };
    if inside(launch) {
        return *launch;
    }
    let mut speed = launch.speed;
    for _ in 0..SPEW_KEEP_TRIES {
        speed *= SPEW_KEEP_EASE;
        let l = Launch { at: launch.at, dir: launch.dir, speed };
        if inside(&l) {
            return l;
        }
    }
    let (dx, dz) = (keep.centre[0] - from[0], keep.centre[2] - from[2]);
    let h = jsmath::hypot2(dx, dz);
    let run = jsmath::hypot2(launch.dir[0], launch.dir[2]);
    if !(h > 1e-6) {
        return Launch { at: launch.at, dir: launch.dir, speed };
    }
    Launch { at: launch.at, dir: [(dx / h) * run, launch.dir[1], (dz / h) * run], speed }
}
