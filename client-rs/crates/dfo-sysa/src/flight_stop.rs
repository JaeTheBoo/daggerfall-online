//! `src/systems/flightStop.js`: where a missile's step stops and how far it flies - the one law the hosts and the game
//! server share. The cover's distance (src/ai/cover.js coverDistance over src/systems/spellcast.js struckPoints) is the caller's;
//! the wall ray and the terrain are read through dfo-combat's `World`.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // NaN reads as the JS's negated compares read it

use dfo_combat::technique::world::{ground_hit, World};

use crate::js::jsmath;

/// How near the terrain must be for a missile's sphere to touch it.
pub const GROUND_TOUCH_M: f64 = 0.02;

/// A missile's step: `stop` a distance along the unit ray (Infinity for none), `advance` the share of the step to fly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub stop: f64,
    pub advance: f64,
}

/// src/ai/cover.js coverStep: cover met by touch, a wall at the step's reach; `swept` meets a wall by touch too.
pub fn cover_step(cov: f64, wall: f64, reach: f64, radius: f64, step_len: f64, swept: bool) -> Step {
    if swept {
        return cover_step(jsmath::min(cov, wall), f64::INFINITY, reach, radius, step_len, false);
    }
    let wall_in = wall.is_finite() && wall <= reach;
    if wall_in && !(cov < wall) {
        return Step { stop: wall, advance: 1.0 };
    }
    if !(cov <= reach) {
        return Step { stop: if wall_in { wall } else { f64::INFINITY }, advance: 1.0 };
    }
    if cov <= radius + 1e-6 {
        return Step { stop: cov, advance: 1.0 };
    }
    let advance = if step_len > 1e-9 { jsmath::min(1.0, (cov - radius) / step_len) } else { 1.0 };
    Step { stop: f64::INFINITY, advance }
}

/// `flightStop(collider, pos, unit, reach, stepLen, swept, bodies)`: `cov` the cover's distance along the ray within
/// `reach` (coverDistance, Infinity where the collider has no cover on). `reach - step_len` is the missile's radius.
pub fn flight_stop<W: World + ?Sized>(
    w: &W,
    pos: [f64; 3],
    unit: [f64; 3],
    reach: f64,
    step_len: f64,
    swept: bool,
    cov: f64,
) -> Step {
    let radius = reach - step_len;
    let met = cover_step(cov, w.raycast(pos, unit, reach), reach, radius, step_len, swept);
    let ground = ground_hit(pos, unit, jsmath::min(reach, met.stop), w);
    if !(ground < met.stop) {
        return met;
    }
    if ground <= radius + GROUND_TOUCH_M {
        return Step { stop: ground, advance: 1.0 };
    }
    let share = if step_len > 1e-9 { jsmath::min(1.0, (ground - radius) / step_len) } else { 1.0 };
    Step { stop: f64::INFINITY, advance: jsmath::min(met.advance, share) }
}
