//! The pure rules of `src/combat/blood/bloodMarks.js`: a droplet's arc and where it is along it, and the pool's
//! constants. The pool itself (decal ring, ray casts against the live collider, the draw) is drawing; the other
//! blood files are `dfo_combat::blood`.

use crate::shared::jsmath;

pub const WALL_RUN_LEAN: f64 = 0.12;
pub const MARK_DROP: f64 = 3.0;
pub const DRIP_FROM: f64 = 0.5;
pub const BLEED_DROPS_CAP: f64 = 8.0;
pub const MAX_SPREADS: f64 = 16.0;
pub const TRACK_STEPS: f64 = 6.0;
pub const TRACK_WET_STAGE: f64 = 2.0;
pub const PRINT_SIZE: f64 = 0.34;
pub const PRINT_SPREAD: f64 = 0.13;
pub const STEP_ABOVE: f64 = 0.25;
pub const CEILING_REACH: f64 = 4.0;
pub const MAX_BODIES: f64 = 4.0;
pub const MAX_DRIPS: f64 = 64.0;
pub const DROP_GRAVITY: f64 = 9.81;
pub const MAX_FLYING: f64 = 256.0;

/// A launch band `{ min, max }` (m/s up).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub min: f64,
    pub max: f64,
}

/// `DROP_LAUNCH`.
pub const DROP_LAUNCH: Band = Band { min: 0.3, max: 1.8 };
/// `DRIP_LAUNCH`.
pub const DRIP_LAUNCH: Band = Band { min: 0.0, max: 0.25 };
/// `DROP_CEILING_SPARE`: how much harder than the bare need a drop going up is thrown.
pub const DROP_CEILING_SPARE: Band = Band { min: 1.05, max: 1.3 };

/// `dropArc`'s answer: the upward launch and the flight time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arc {
    pub vy: f64,
    pub t: f64,
}

/// `dropArc(from, to, rng, g, launch)`: the launch and time that land a drop at `to`, or None. Draws one roll.
pub fn drop_arc(from: [f64; 3], to: [f64; 3], rng: &mut dyn FnMut() -> f64, g: f64, launch: Band) -> Option<Arc> {
    let dy = to[1] - from[1];
    if !dy.is_finite() {
        return None;
    }
    if dy > 0.0 {
        let need = jsmath::sqrt(2.0 * g * dy);
        let vy = need * (DROP_CEILING_SPARE.min + rng() * (DROP_CEILING_SPARE.max - DROP_CEILING_SPARE.min));
        let t = (vy - jsmath::sqrt(jsmath::max(0.0, vy * vy - 2.0 * g * dy))) / g;
        return (t > 0.0).then_some(Arc { vy, t });
    }
    let vy = launch.min + rng() * (launch.max - launch.min);
    let t = (vy + jsmath::sqrt(vy * vy - 2.0 * g * dy)) / g;
    (t > 0.0).then_some(Arc { vy, t })
}

/// `dropAt(f, t, out, g)`: where a drop flying `from` to `to` on `arc` is `t` seconds in.
pub fn drop_at(from: [f64; 3], to: [f64; 3], arc: Arc, t: f64, g: f64) -> [f64; 3] {
    let k = jsmath::max(0.0, jsmath::min(1.0, t / arc.t));
    let tt = k * arc.t;
    [
        from[0] + (to[0] - from[0]) * k,
        if k >= 1.0 { to[1] } else { from[1] + arc.vy * tt - 0.5 * g * tt * tt },
        from[2] + (to[2] - from[2]) * k,
    ]
}
