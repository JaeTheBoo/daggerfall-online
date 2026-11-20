//! src/world/gate/gateSpew.js: a fallen boss's spoils leaving his chest, each piece on its own arc toward the player's side of him,
//! falling and bouncing with the thrown torch's own physics (src/scenes/droppedTorches.js stepProjectile) until it rests. The
//! server says what drops; this only draws the throw.

// `!(a > b)` as the JS's: a NaN reads as the comparison's false.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::makers::js::{cos, sin};
use crate::mesh::js_hypot as hypot;

/// src/scenes/droppedTorches.js PROJECTILE_FIXED_DT and PROJECTILE's gravity and rest fraction.
pub const PROJECTILE_FIXED_DT: f64 = 0.02;
const GRAVITY_ACCEL: f64 = -9.81;
const REST_FRACTION: f64 = 0.2;

/// A piece leaves this long after the one before it.
pub const SPEW_GAP_MS: f64 = 220.0;
/// The throw's speed range (m/s).
pub const SPEW_SPEED: [f64; 2] = [8.0, 13.0];
/// How far off the player's bearing a piece may leave (radians either side).
pub const SPEW_SPREAD: f64 = 1.6;
/// A piece's bearing stands this share of its slot's width in from either edge.
pub const SPEW_SLOT_MARGIN: f64 = 0.15;
/// How steeply up (rise over run).
pub const SPEW_RISE: [f64; 2] = [0.9, 1.5];
pub const SPEW_BOUNCE: f64 = 0.5;
pub const SPEW_GRAVITY_DRAG: f64 = 0.05;
/// A piece still in flight after this long is stood where it is.
pub const SPEW_FLIGHT_MAX_S: f64 = 6.0;
pub const SPEW_KEEP_TRIES: u32 = 10;
pub const SPEW_KEEP_EASE: f64 = 0.84;

type V3 = [f64; 3];

/// A piece's launch: when it leaves (ms after the fall), its unit direction and its speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Launch {
    pub at: f64,
    pub dir: V3,
    pub speed: f64,
}

/// spewLaunches: `n` launches from seeded `rolls`, fanned about `bearing` (atan2(dx, dz) toward the player), each in
/// its own slot of the fan, the slots dealt in the seed's order.
pub fn spew_launches(rolls: &mut dyn FnMut() -> f64, n: usize, bearing: f64) -> Vec<Launch> {
    let mut slots: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = (rolls() * (i + 1) as f64).floor() as usize;
        slots.swap(i, j);
    }
    (0..n)
        .map(|i| {
            let u = if n > 1 {
                (slots[i] as f64 + SPEW_SLOT_MARGIN + rolls() * (1.0 - 2.0 * SPEW_SLOT_MARGIN)) / n as f64
            } else {
                rolls()
            };
            let a = bearing + (u * 2.0 - 1.0) * SPEW_SPREAD;
            let rise = SPEW_RISE[0] + rolls() * (SPEW_RISE[1] - SPEW_RISE[0]);
            let l = hypot(&[1.0, rise]);
            let speed = SPEW_SPEED[0] + rolls() * (SPEW_SPEED[1] - SPEW_SPEED[0]);
            Launch { at: i as f64 * SPEW_GAP_MS, dir: [sin(a) / l, rise / l, cos(a) / l], speed }
        })
        .collect()
}

/// A piece in flight: where it is and the torch's own state.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub pos: V3,
    pub dir_start: V3,
    pub speed_start: f64,
    pub speed_current: f64,
    pub gravity: V3,
    pub t: f64,
    pub acc: f64,
    pub rest: bool,
    pub bounces: u32,
}

/// spewPiece.
pub fn spew_piece(from: V3, launch: &Launch) -> Piece {
    Piece {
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

/// What a step did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flight {
    Fly,
    Bounce,
    Rest,
}

/// A ray's hit: its distance and the face's normal (None: up).
pub type Hit = Option<(f64, Option<V3>)>;

/// stepSpew: one fixed step; `ray(from, dir, len)` the first face along it within `len`.
pub fn step_spew(p: &mut Piece, ray: &dyn Fn(V3, V3, f64) -> Hit) -> Flight {
    if p.rest {
        return Flight::Rest;
    }
    let dt = PROJECTILE_FIXED_DT;
    p.t += dt;
    p.gravity = [p.gravity[0], p.gravity[1] + GRAVITY_ACCEL * SPEW_GRAVITY_DRAG * dt, p.gravity[2]];
    let step: V3 = std::array::from_fn(|k| p.dir_start[k] * p.speed_current * dt + p.gravity[k]);
    let len = hypot(&step);
    if !(len > 0.0) {
        return Flight::Fly;
    }
    let dir = [step[0] / len, step[1] / len, step[2] / len];
    if let Some((dist, normal)) = ray(p.pos, dir, len).filter(|h| h.0.is_finite()) {
        let point: V3 = std::array::from_fn(|k| p.pos[k] + dir[k] * dist);
        if p.speed_current < p.speed_start * REST_FRACTION {
            p.pos = point;
            p.rest = true;
            return Flight::Rest;
        }
        let n = normal.unwrap_or([0.0, 1.0, 0.0]);
        let v = [p.dir_start[0], p.gravity[1], p.dir_start[2]];
        let vn = v[0] * n[0] + v[1] * n[1] + v[2] * n[2];
        p.dir_start = std::array::from_fn(|k| v[k] - 2.0 * vn * n[k]);
        p.speed_current *= SPEW_BOUNCE;
        p.gravity = [0.0; 3];
        p.bounces += 1;
        p.pos = std::array::from_fn(|k| point[k] + n[k] * 0.02);
        return Flight::Bounce;
    }
    p.pos = std::array::from_fn(|k| p.pos[k] + step[k]);
    if p.t >= SPEW_FLIGHT_MAX_S {
        p.rest = true;
        return Flight::Rest;
    }
    Flight::Fly
}

/// flySpew: `dt` seconds of the fixed clock; Bounce if it bounced, Rest if it came to rest, else Fly.
pub fn fly_spew(p: &mut Piece, dt: f64, ray: &dyn Fn(V3, V3, f64) -> Hit) -> Flight {
    let mut what = Flight::Fly;
    // Math.max(0, NaN) is NaN: the clock stops, as the JS's does
    p.acc += if dt.is_nan() { dt } else { 0f64.max(dt) };
    while p.acc >= PROJECTILE_FIXED_DT && !p.rest {
        p.acc -= PROJECTILE_FIXED_DT;
        match step_spew(p, ray) {
            Flight::Rest => what = Flight::Rest,
            Flight::Bounce if what != Flight::Rest => what = Flight::Bounce,
            _ => {}
        }
    }
    what
}

/// floorRayAt: a floor at height `y` as a ray.
pub fn floor_ray_at(y: f64) -> impl Fn(V3, V3, f64) -> Hit {
    move |from, dir, len| {
        if !(dir[1] < 0.0) {
            return None;
        }
        let d = (from[1] - y) / -dir[1];
        (d >= 0.0 && d <= len).then_some((d, Some([0.0, 1.0, 0.0])))
    }
}

/// restOf: where a launch from `from` comes to rest over a floor at `floor_y`.
pub fn rest_of(from: V3, launch: &Launch, floor_y: f64) -> V3 {
    let mut p = spew_piece(from, launch);
    let ray = floor_ray_at(floor_y);
    let steps = (SPEW_FLIGHT_MAX_S / PROJECTILE_FIXED_DT).ceil() as u32;
    let mut k = 0;
    while k <= steps && !p.rest {
        step_spew(&mut p, &ray);
        k += 1;
    }
    p.pos
}

/// The court a launch is kept on: its centre, how far from it a piece may rest, its floor's height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keep {
    pub centre: V3,
    pub r: f64,
    pub floor_y: f64,
}

/// keepLaunch: a launch whose piece rests within the court as it is; else thrown softer until it does; past the
/// tries, turned toward the centre at the softest throw.
pub fn keep_launch(from: V3, launch: Launch, keep: Option<Keep>) -> Launch {
    let Some(keep) = keep.filter(|k| k.r > 0.0 && k.floor_y.is_finite()) else { return launch };
    let inside = |l: &Launch| {
        let p = rest_of(from, l, keep.floor_y);
        hypot(&[p[0] - keep.centre[0], p[2] - keep.centre[2]]) <= keep.r
    };
    if inside(&launch) {
        return launch;
    }
    let mut speed = launch.speed;
    for _ in 0..SPEW_KEEP_TRIES {
        speed *= SPEW_KEEP_EASE;
        let l = Launch { speed, ..launch };
        if inside(&l) {
            return l;
        }
    }
    let (dx, dz) = (keep.centre[0] - from[0], keep.centre[2] - from[2]);
    let (h, run) = (hypot(&[dx, dz]), hypot(&[launch.dir[0], launch.dir[2]]));
    if !(h > 1e-6) {
        return Launch { speed, ..launch };
    }
    Launch { at: launch.at, dir: [(dx / h) * run, launch.dir[1], (dz / h) * run], speed }
}
