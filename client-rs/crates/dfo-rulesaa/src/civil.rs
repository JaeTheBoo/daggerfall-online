//! The player's swing in the street (`src/scenes/cityGuards.js` resolveCivilianHit, resolvePlayerHit's watch half):
//! which walker a swing meets and what crime it is - a townsperson killed by one blow (Murder), a walking guard struck
//! (Assault, and he turns) - or a spared body stopping it; and how a swing sees a watchman (his capsule's centre, the
//! line to it). The selection among the watchmen a swing reaches is dfo-combat's resolveHit.
//!
//! CLIENT-DECIDES: src/scenes/cityGuards.js:1662 - the swing's crime is the client's, as the JS's is.

use dfo_motor::jsmath::hypot3;
use dfo_rulesg::road_strike::ray_person_distance;

/// src/combat/playerWeapon.js `WEAPON_REACH`: DEFAULT_WEAPON_REACH + SPHERE_CAST_RADIUS.
pub const WEAPON_REACH: f64 = 2.25 + 0.25;

/// What a swing at the street's walkers did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CivilHit {
    /// It met nobody (the hosts offer it to the doors behind).
    Missed,
    /// A spared body stood first on the ray: the swing stopped on him, nobody struck (`SWING_SPARED`).
    Spared,
    /// A townsperson, by pool index: one blow kills him - Murder, the Brotherhood's five, and the watch comes.
    Murder(usize),
    /// A walking guard, by pool index: Assault, he turns into a watchman and the swing carries onto him.
    Assault(usize),
}

/// CLIENT-DECIDES: src/scenes/cityGuards.js:1662 - resolveCivilianHit's outcome.
///
/// `walkers` are the pool's (feet, guard); `defenders` the live defenders' feet; `wall(eye, dir, dist)` the collider's
/// ray; `spares` `playerSparesPerson` (a raid here, or the protection in a fight).
pub fn civilian_hit(
    eye: [f64; 3],
    look: [f64; 3],
    walkers: &[([f64; 3], bool)],
    defenders: &[[f64; 3]],
    mut wall: impl FnMut([f64; 3], [f64; 3], f64) -> f64,
    spares: bool,
) -> CivilHit {
    let (mut best, mut best_d) = (None, f64::INFINITY);
    for (i, (feet, _)) in walkers.iter().enumerate() {
        let d = ray_person_distance(eye, look, *feet);
        if d < best_d {
            best = Some(i);
            best_d = d;
        }
    }
    let Some(best) = best.filter(|_| best_d <= WEAPON_REACH) else { return CivilHit::Missed };
    let w = wall(eye, look, best_d);
    if w.is_finite() && w < best_d - 1e-3 {
        return CivilHit::Missed;
    }
    if defenders.iter().any(|f| ray_person_distance(eye, look, *f) < best_d) || spares {
        return CivilHit::Spared;
    }
    if walkers[best].1 {
        CivilHit::Assault(best)
    } else {
        CivilHit::Murder(best)
    }
}

/// A watchman as a swing sees him (resolvePlayerHit's `canSee`): his capsule's centre, how far, and whether the line
/// is clear of walls. Whether the centre is in the camera's view is the host's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwingView {
    pub centre: [f64; 3],
    pub dist: f64,
    pub los_clear: bool,
}

/// `canSee(g)`: `height` his capsule's (`ai.height`, 1.8 when he has none).
pub fn swing_view(
    eye: [f64; 3],
    feet: [f64; 3],
    height: Option<f64>,
    mut raycast: impl FnMut([f64; 3], [f64; 3], f64) -> f64,
) -> SwingView {
    let c = [feet[0], feet[1] + height.unwrap_or(1.8) / 2.0, feet[2]];
    let (dx, dy, dz) = (c[0] - eye[0], c[1] - eye[1], c[2] - eye[2]);
    let dist = hypot3(dx, dy, dz);
    let l = if dist == 0.0 || dist.is_nan() { 1.0 } else { dist };
    let hit = raycast(eye, [dx / l, dy / l, dz / l], dist);
    SwingView { centre: c, dist, los_clear: !hit.is_finite() || hit >= dist - 1e-3 }
}
