//! The dragon's body and flight (`src/net/dragon/dragonBody.js`): its size, its paces, and its plan as legs - lines and
//! orbits - that every screen draws it on from the clock alone. The brain that lays the legs is the relay's.

use std::f64::consts::PI;

use dfo_motor::jsmath::{atan2, cos, hypot2, sin, sqrt};
use serde_json::{json, Value};

use crate::js::{round, JsMath};

use super::law::{dragon_roll, dragon_times, Omen};

pub const DRAGON_BODY_R: f64 = 4.5;
pub const DRAGON_BODY_H: f64 = 6.0;
pub const ROOST_ALT: f64 = 70.0;
pub const ROOST_R: f64 = 90.0;
pub const CIRCLE_ALT: f64 = 30.0;
pub const FLY_V: f64 = 18.0;
pub const WALK_V: f64 = 3.4;
pub const DRAGON_ARENA_R: f64 = 140.0;
pub const FALL_G: f64 = 9.8;
pub const FALL_MIN_MS: f64 = 600.0;
pub const CLIMB_ALT: f64 = 400.0;
/// The legs' kinds on the wire.
pub const LEG_LINE: f64 = 0.0;
pub const LEG_ORBIT: f64 = 1.0;
/// A line leg's ease: smooth at both ends, or a fall's.
pub const EASE_SMOOTH: f64 = 0.0;
pub const EASE_FALL: f64 = 1.0;

const TAU: f64 = 2.0 * PI;
fn wrap(a: f64) -> f64 {
    let mut x = (a + PI) % TAU;
    if x < 0.0 {
        x += TAU;
    }
    x - PI
}
fn r2(v: f64) -> f64 {
    round(v * 100.0) / 100.0
}
fn smooth(u: f64) -> f64 {
    u * u * (3.0 - 2.0 * u)
}

/// A leg of a plan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Leg {
    /// From (x, z, a) at `at` to (tx, tz, ta) at `at + ms`; `yw` its facing while it does not travel; `e` its ease.
    Line { at: f64, ms: f64, x: f64, z: f64, a: f64, tx: f64, tz: f64, ta: f64, yw: f64, e: f64 },
    /// About (cx, cz), radius `r`, at angle `a0` at `at`, turning `sd`; its height `a` eased to `ta` over `ams`.
    Orbit { at: f64, cx: f64, cz: f64, r: f64, a0: f64, sd: f64, a: f64, ta: f64, ams: f64 },
}

impl Leg {
    /// When it begins.
    pub fn at(&self) -> f64 {
        match *self {
            Leg::Line { at, .. } | Leg::Orbit { at, .. } => at,
        }
    }
    /// The leg as the wire carries it.
    pub fn to_json(&self) -> Value {
        match *self {
            Leg::Line { at, ms, x, z, a, tx, tz, ta, yw, e } => {
                json!({"k": 0, "at": at, "ms": ms, "x": x, "z": z, "a": a, "tx": tx, "tz": tz, "ta": ta, "yw": yw, "e": e})
            }
            Leg::Orbit { at, cx, cz, r, a0, sd, a, ta, ams } => {
                json!({"k": 1, "at": at, "cx": cx, "cz": cz, "r": r, "a0": a0, "sd": sd, "a": a, "ta": ta, "ams": ams})
            }
        }
    }
    /// A leg off the wire (a `validDragonOut` projection); fields missing read as NaN.
    pub fn from_json(v: &Value) -> Leg {
        let g = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
        if g("k") == LEG_ORBIT {
            Leg::Orbit {
                at: g("at"),
                cx: g("cx"),
                cz: g("cz"),
                r: g("r"),
                a0: g("a0"),
                sd: g("sd"),
                a: g("a"),
                ta: g("ta"),
                ams: g("ams"),
            }
        } else {
            Leg::Line {
                at: g("at"),
                ms: g("ms"),
                x: g("x"),
                z: g("z"),
                a: g("a"),
                tx: g("tx"),
                tz: g("tz"),
                ta: g("ta"),
                yw: g("yw"),
                e: g("e"),
            }
        }
    }
}

/// `lineLeg`: rounded to the centimetre, the wire's.
pub fn line_leg(at: f64, ms: f64, from: [f64; 3], to: [f64; 3], yw: f64, e: f64) -> Leg {
    Leg::Line {
        at: round(at),
        ms: 0f64.js_max(round(ms)),
        x: r2(from[0]),
        z: r2(from[1]),
        a: r2(from[2]),
        tx: r2(to[0]),
        tz: r2(to[1]),
        ta: r2(to[2]),
        yw: round(wrap(yw) * 1000.0) / 1000.0,
        e,
    }
}
/// `orbitLeg`.
#[allow(clippy::too_many_arguments)]
pub fn orbit_leg(at: f64, cx: f64, cz: f64, r: f64, a0: f64, sd: f64, a: f64, ta: f64, ams: f64) -> Leg {
    Leg::Orbit {
        at: round(at),
        cx: r2(cx),
        cz: r2(cz),
        r: r2(5f64.js_max(r)),
        a0: round(wrap(a0) * 1000.0) / 1000.0,
        sd: if sd < 0.0 { -1.0 } else { 1.0 },
        a: r2(a),
        ta: r2(ta),
        ams: 0f64.js_max(round(ams)),
    }
}

/// Where a plan holds the dragon: x, z, its height and its facing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f64,
    pub z: f64,
    pub a: f64,
    pub yw: f64,
}

/// `dragonLegAt`: where a leg holds the dragon at `t` (before its start, its start).
pub fn dragon_leg_at(l: &Leg, t: f64) -> Place {
    let dt = 0f64.js_max(t - l.at());
    match *l {
        Leg::Orbit { cx, cz, r, a0, sd, a, ta, ams, .. } => {
            let ang = a0 + sd * (FLY_V / r) * (dt / 1000.0);
            let u = if ams > 0.0 { 1f64.js_min(dt / ams) } else { 1.0 };
            Place {
                x: cx + sin(ang) * r,
                z: cz + cos(ang) * r,
                a: a + (ta - a) * smooth(u),
                yw: wrap(ang + (sd * PI) / 2.0),
            }
        }
        Leg::Line { ms, x, z, a, tx, tz, ta, yw, e, .. } => {
            let u = if ms > 0.0 { 1f64.js_min(dt / ms) } else { 1.0 };
            let k = if e == EASE_FALL { u * u } else { smooth(u) };
            let (dx, dz) = (tx - x, tz - z);
            let moving = hypot2(dx, dz) > 0.5;
            Place { x: x + dx * k, z: z + dz * k, a: a + (ta - a) * k, yw: if moving { atan2(dx, dz) } else { yw } }
        }
    }
}
/// `legOf`: the latest begun, else the first.
pub fn leg_of(legs: &[Leg], t: f64) -> Option<&Leg> {
    let mut best = legs.first();
    for l in legs {
        if l.at() <= t {
            best = Some(l);
        } else {
            break;
        }
    }
    best
}
/// `planAt`: where a plan holds the dragon at `t`, None for no legs.
pub fn plan_at(legs: &[Leg], t: f64) -> Option<Place> {
    leg_of(legs, t).map(|l| dragon_leg_at(l, t))
}
/// `planEnd`: when its last leg ends (an orbit never does).
pub fn plan_end(legs: &[Leg]) -> f64 {
    match legs.last() {
        None => f64::NEG_INFINITY,
        Some(Leg::Orbit { .. }) => f64::INFINITY,
        Some(Leg::Line { at, ms, .. }) => at + ms,
    }
}
/// `roostLeg`: an omen's roost before its fight - an orbit about its site, high, from its landing.
pub fn roost_leg(o: Omen) -> Leg {
    let a0 = (f64::from(dragon_roll(o, 3.0)) / 4_294_967_296.0) * TAU;
    let sd = if dragon_roll(o, 4.0) & 1 == 1 { 1.0 } else { -1.0 };
    orbit_leg(dragon_times(o).land_at, 0.0, 0.0, ROOST_R, a0, sd, ROOST_ALT, ROOST_ALT, 0.0)
}
/// `orbitFrom`: an orbit that takes up from where `p` stands at `at`, so it flies on with no jump.
pub fn orbit_from(p: Place, at: f64, r: f64, sd: f64, ta: f64, ams: f64) -> Leg {
    let h = hypot2(p.x, p.z);
    let d = if h == 0.0 || h.is_nan() { 1.0 } else { h };
    let cx = p.x - (p.x / d) * r.js_min(d);
    let cz = p.z - (p.z / d) * r.js_min(d);
    let hr = hypot2(p.x - cx, p.z - cz);
    let rr = 5f64.js_max(if hr == 0.0 || hr.is_nan() { r } else { hr });
    let ux = p.x - cx;
    let ux = if ux == 0.0 || ux.is_nan() { 0.0 } else { ux };
    let uz = p.z - cz;
    let uz = if uz == 0.0 || uz.is_nan() { rr } else { uz };
    orbit_leg(at, cx, cz, rr, atan2(ux, uz), sd, p.a, ta, ams)
}
/// `fallLeg`: its death's fall from where `p` stood, straight down.
pub fn fall_leg(p: Place, at: f64) -> Leg {
    let ms = FALL_MIN_MS.js_max(sqrt((2.0 * 0f64.js_max(p.a)) / FALL_G) * 1000.0);
    line_leg(at, ms, [p.x, p.z, p.a], [p.x, p.z, 0.0], p.yw, EASE_FALL)
}
/// `climbLeg`: its climb away, unslain, out of sight over `ms`.
pub fn climb_leg(p: Place, at: f64, ms: f64) -> Leg {
    orbit_from(p, at, 60.0, 1.0, CLIMB_ALT, ms)
}
