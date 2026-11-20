//! What the serpent's blows do to a ship, ported from `src/systems/serpent/serpentStrike.js`: whether an attack's
//! shape meets her, the ram's head, the fleet's share, the hurts (each carried in whole points blow to blow), the
//! throw, the Maelstrom's pull, the spit's glob and its venom pool. Resolved on her own machine.

use serde::Serialize;

use super::brain::{
    attack, attack_by_id, ram_len, serpent_wrap_yaw, Attack, Blow, CRUSH, GRIP, MAEL_EYE_R, MAEL_GRIND, MAEL_PULL,
    MAEL_R, MAEL_SWIRL, RAM_V, SPIT_FLIGHT_MS,
};
use crate::js::{round, to_int32, JsMath};
use dfo_motor::jsmath::{atan2, cos, hypot2, sin};

use std::f64::consts::PI;

/// A ship as a blow reads her: her helm, heading, half length and half beam.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Boat {
    pub x: f64,
    pub z: f64,
    pub yw: f64,
    pub hl: f64,
    pub hw: f64,
}
/// An attack's word: which (`a`), when it lands, where its head was and faced, and its marks on the sea.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Atk {
    pub a: f64,
    pub at: f64,
    pub x: f64,
    pub z: f64,
    pub yw: f64,
    pub tg: Vec<[f64; 2]>,
}

/// Her bow, middle and stern.
pub fn ship_points(b: &Boat) -> [[f64; 2]; 3] {
    let (fx, fz) = (sin(b.yw) * b.hl, cos(b.yw) * b.hl);
    [[b.x + fx, b.z + fz], [b.x, b.z], [b.x - fx, b.z - fz]]
}

/// Does the attack's shape meet her at `t`?
pub fn shape_meets(atk: &Atk, b: &Boat, t: f64) -> bool {
    let Some(a) = attack_by_id(atk.a) else { return false };
    let Some(&[cx, cz]) = atk.tg.first() else { return false };
    let pts = ship_points(b);
    let r = a.r.unwrap_or(f64::NAN);
    match a.shape {
        "disc" => pts.iter().any(|[x, z]| hypot2(x - cx, z - cz) <= r + b.hw),
        "rings" => pts.iter().any(|[x, z]| {
            let d = hypot2(x - cx, z - cz);
            d >= a.r0.unwrap_or(f64::NAN) - b.hw && d <= a.r1.unwrap_or(f64::NAN) + b.hw
        }),
        "sector" => pts.iter().any(|[x, z]| {
            let d = hypot2(x - cx, z - cz);
            d <= r + b.hw
                && (d < 1.0
                    || serpent_wrap_yaw(atan2(x - cx, z - cz) - atk.yw).abs()
                        <= (a.arc.unwrap_or(f64::NAN) * PI) / 360.0)
        }),
        "lane" => {
            let [bx, bz] = atk.tg.get(1).copied().unwrap_or([cx, cz]);
            let len = match hypot2(bx - cx, bz - cz) {
                l if l == 0.0 || l.is_nan() => 1.0,
                l => l,
            };
            let (ux, uz) = ((bx - cx) / len, (bz - cz) / len);
            let run = 0.0f64.js_max(len.js_min(((t - atk.at) / 1000.0) * RAM_V));
            let half = a.width.unwrap_or(f64::NAN) / 2.0;
            pts.iter().any(|[x, z]| {
                let along = (x - cx) * ux + (z - cz) * uz;
                let side = ((x - cx) * uz - (z - cz) * ux).abs();
                along >= -b.hw && along <= run + b.hw && side <= half + b.hw
            })
        }
        "ring" => pts.iter().any(|[x, z]| hypot2(x - cx, z - cz) <= r),
        _ => false,
    }
}
/// Where the ram's head is along its lane at `t`, or None outside its run.
pub fn ram_head(atk: &Atk, t: f64) -> Option<[f64; 2]> {
    let a = attack_by_id(atk.a)?;
    if a.key != "ram" || t < atk.at || t > atk.at + a.active {
        return None;
    }
    let ([ax, az], [bx, bz]) = (*atk.tg.first()?, *atk.tg.get(1)?);
    let k = 1.0f64.js_min((((t - atk.at) / 1000.0) * RAM_V) / 1.0f64.js_max(ram_len()));
    Some([ax + (bx - ax) * k, az + (bz - az) * k])
}

pub const SERPENT_PAIR_SHARE: f64 = 2.0 / 3.0;
/// The share of a blow a fleet of `n` ships takes on each.
pub fn fleet_share(n: f64) -> f64 {
    if n == 2.0 {
        SERPENT_PAIR_SHARE
    } else {
        1.0
    }
}
/// What a ship carries of her shared hurts, the part of a point each blow left.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct Carry {
    pub hull: f64,
    pub sail: f64,
    pub crew: f64,
    pub venom: f64,
}
/// `Math.round` with its sign: -0.5..0 rounds to -0, which a hurt's wire number keeps (`crate::js::round` gives +0).
fn js_round(x: f64) -> f64 {
    let r = round(x);
    if r == 0.0 && x.is_sign_negative() {
        -0.0
    } else {
        r
    }
}
fn shared(x: f64, k: f64, carry: Option<&mut f64>) -> f64 {
    let round = js_round;
    match carry {
        Some(c) if k != 1.0 => {
            let v = x * k + *c;
            let n = round(v);
            *c = v - n;
            n
        }
        _ => round(x * k),
    }
}
/// The whole of her: hull and canvas.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Whole {
    pub max_hull: f64,
    pub max_sail: f64,
}
/// A hurt on her, in whole points.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Hurt {
    pub hull: f64,
    pub sail: f64,
    pub crew: f64,
}
pub const SERPENT_THROW_X: f64 = 0.5;
pub const SERPENT_CANVAS_X: f64 = 0.5;
/// What a blow does to her at the fleet's share `k`.
pub fn ship_hurt(a: &Blow, whole: &Whole, k: f64, mut carry: Option<&mut Carry>) -> Hurt {
    Hurt {
        hull: shared(a.hull * whole.max_hull + a.base, k, carry.as_deref_mut().map(|c| &mut c.hull)),
        sail: shared(a.sail * SERPENT_CANVAS_X * whole.max_sail, k, carry.as_deref_mut().map(|c| &mut c.sail)),
        crew: shared(f64::from(to_int32(a.crew)), k, carry.map(|c| &mut c.crew)),
    }
}
/// An attack's blow, as `ship_hurt` takes it.
pub fn blow_of(a: &Attack) -> Blow {
    Blow { hull: a.hull, base: a.base, sail: a.sail, crew: a.crew, shove: a.shove }
}
pub fn crush_hurt(whole: &Whole, k: f64, carry: Option<&mut Carry>) -> Hurt {
    ship_hurt(&CRUSH, whole, k, carry)
}
/// The venom's whole bite on a body of `max_health`, never under 1.
pub fn venom_bite(pct: f64, base: f64, max_health: f64) -> f64 {
    1.0f64.js_max(round(pct * 0.0f64.js_max(max_health) + base))
}
pub fn venom_hurt(whole: f64, k: f64, carry: Option<&mut Carry>) -> f64 {
    shared(whole, k, carry.map(|c| &mut c.venom))
}
/// The coil's grip for `dt_s` seconds: the hurt and what it carries `(hull, crew)`.
pub fn grip_hurt(whole: &Whole, dt_s: f64, carry: (f64, f64), k: f64) -> (Hurt, (f64, f64)) {
    let hull = carry.0 + (GRIP.hull * whole.max_hull + GRIP.base) * dt_s * k;
    let crew = carry.1 + GRIP.crew * dt_s * k;
    let out = Hurt { hull: hull.floor(), sail: 0.0, crew: crew.floor() };
    (out, (hull - out.hull, crew - out.crew))
}
/// The Maelstrom's eye grinding for `dt_s` seconds: the hurt and what it carries.
pub fn grind_hurt(whole: &Whole, dt_s: f64, carry: f64, k: f64) -> (Hurt, f64) {
    let hull = carry + (MAEL_GRIND[0] * whole.max_hull + MAEL_GRIND[1]) * dt_s * k;
    (Hurt { hull: hull.floor(), sail: 0.0, crew: 0.0 }, hull - hull.floor())
}

/// How far and which way a blow throws her (m/s): from its mark, or off the ram's lane to her side.
pub fn shove_of(atk: &Atk, b: &Boat) -> [f64; 2] {
    let Some(a) = attack_by_id(atk.a) else { return [0.0, 0.0] };
    let Some(&[tx, tz]) = atk.tg.first() else { return [0.0, 0.0] };
    if !(a.shove > 0.0) {
        return [0.0, 0.0];
    }
    let (mut dx, mut dz) = (b.x - tx, b.z - tz);
    if let (true, Some(&[ex, ez])) = (a.shape == "lane", atk.tg.get(1)) {
        let (lx, lz) = (ex - tx, ez - tz);
        let l = nonzero(hypot2(lx, lz));
        let side = match js_sign(dx * (lz / l) - dz * (lx / l)) {
            s if s == 0.0 || s.is_nan() => 1.0,
            s => s,
        };
        dx = (lz / l) * side;
        dz = (-lx / l) * side;
    }
    let d = nonzero(hypot2(dx, dz));
    let v = a.shove * SERPENT_THROW_X;
    [(dx / d) * v, (dz / d) * v]
}
fn nonzero(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        1.0
    } else {
        x
    }
}
fn js_sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}
pub const SHOVE_S: f64 = 2.5;
/// What is left of a throw `age_s` seconds on.
pub fn shove_left(v: [f64; 2], age_s: f64) -> [f64; 2] {
    let k = 0.0f64.js_max(1.0 - age_s / SHOVE_S);
    [v[0] * k, v[1] * k]
}

pub const MAEL_GROW_MS: f64 = 4000.0;
/// The Maelstrom: where it formed, and when.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mael {
    pub at: f64,
    pub x: f64,
    pub z: f64,
}
/// Its pull on a ship at `(x, z)`: the drift (m/s), whether she is in its eye, and how grown it is.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Pull {
    pub v: [f64; 2],
    pub eye: bool,
    pub k: f64,
}
pub fn mael_pull(mael: Option<&Mael>, x: f64, z: f64, t: f64) -> Pull {
    let none = Pull { v: [0.0, 0.0], eye: false, k: 0.0 };
    let Some(m) = mael else { return none };
    if t < m.at {
        return none;
    }
    let (dx, dz) = (m.x - x, m.z - z);
    let d = hypot2(dx, dz);
    if !d.is_nan() && !(1e-6..=MAEL_R).contains(&d) {
        return Pull { eye: d <= MAEL_EYE_R, ..none };
    }
    let grow = 1.0f64.js_min((t - m.at) / MAEL_GROW_MS);
    let near = 1.0 - d / MAEL_R;
    let inward = (MAEL_PULL[0] + (MAEL_PULL[1] - MAEL_PULL[0]) * near) * grow;
    let swirl = MAEL_SWIRL * near * grow;
    let (ux, uz) = (dx / d, dz / d);
    Pull { v: [ux * inward + uz * swirl, uz * inward - ux * swirl], eye: d <= MAEL_EYE_R, k: grow }
}

/// The spit's glob in the air at `t`: `[x, y, z]` from the jaws (`jaw_y` up) to its mark, or None.
pub fn glob_at(atk: &Atk, t: f64, jaw_y: f64) -> Option<[f64; 3]> {
    if attack_by_id(atk.a)?.key != "spit" {
        return None;
    }
    let &[bx, bz] = atk.tg.first()?;
    let from = atk.at - SPIT_FLIGHT_MS;
    if t < from || t > atk.at {
        return None;
    }
    let k = (t - from) / SPIT_FLIGHT_MS;
    Some([atk.x + (bx - atk.x) * k, jaw_y * (1.0 - k) + 22.0 * k * (1.0 - k), atk.z + (bz - atk.z) * k])
}
/// The venom pool a spit leaves.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Pool {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub at: f64,
    pub until: f64,
    pub pct: f64,
    pub base: f64,
}
pub fn pool_of(atk: &Atk) -> Option<Pool> {
    let p = attack("spit")?.pool?;
    let &[x, z] = atk.tg.first()?;
    Some(Pool { x, z, r: p.r, at: atk.at, until: atk.at + p.ms, pct: p.pct, base: p.base })
}
pub fn pool_bites(p: &Pool, x: f64, z: f64, t: f64) -> bool {
    t >= p.at && t < p.until && hypot2(x - p.x, z - p.z) <= p.r
}
