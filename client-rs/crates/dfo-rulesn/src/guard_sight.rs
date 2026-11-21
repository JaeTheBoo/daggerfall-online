//! The guard who sees the player (`src/scenes/cityGuards.js` guardSeesPlayer): the witness arm's own eye asked of the
//! town's guard persons alone - within `GUARD_NPC_SPAWN_RANGE`, facing within `GUARD_SEEN_ANGLE`, and the line from
//! the guard's eye to the player's chest clear of wall and cover. The watch's stop (standingHost.js) asks it.
//!
//! The collider is the host's: its ray and its cover come in as closures.

use dfo_motor::jsmath::{acos, cos, hypot2, hypot3, max, min, sin};

/// `GUARD_NPC_SPAWN_RANGE`.
pub const GUARD_NPC_SPAWN_RANGE: f64 = 77.5;
/// `GUARD_SEEN_ANGLE`: a person facing the player within this many degrees sees a crime.
pub const GUARD_SEEN_ANGLE: f64 = 95.0;

/// One person of the host's pool: whether a guard, where it stands and which way it faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Watcher {
    pub guard: bool,
    pub pos: [f64; 3],
    pub fwd_yaw: f64,
}

/// `angleDeg(v, fwd)`: the angle on the ground between two directions, in degrees.
fn angle_deg(v: [f64; 3], fwd: [f64; 3]) -> f64 {
    let l = hypot2(v[0], v[2]);
    let l = if l == 0.0 || l.is_nan() { 1e-9 } else { l };
    let f = hypot2(fwd[0], fwd[2]);
    let f = if f == 0.0 || f.is_nan() { 1e-9 } else { f };
    let c = (v[0] * fwd[0] + v[2] * fwd[2]) / (l * f);
    acos(max(-1.0, min(1.0, c))) * 180.0 / std::f64::consts::PI
}

/// CLIENT-DECIDES: src/scenes/cityGuards.js:704 - whether a guard sees a known criminal.
///
/// guardSeesPlayer: the first guard of `pool` who sees `player_feet`, by its index. `raycast(eye, dir, dist)` is the
/// collider's wall (non-finite for none); `cover(eye, dir, dist)` is coverDistance with `sight` (Infinity for none).
pub fn guard_sees_player(
    player_feet: [f64; 3],
    pool: &[Watcher],
    mut raycast: impl FnMut([f64; 3], [f64; 3], f64) -> f64,
    mut cover: impl FnMut([f64; 3], [f64; 3], f64) -> f64,
) -> Option<usize> {
    for (i, p) in pool.iter().enumerate() {
        if !p.guard {
            continue;
        }
        let to = [player_feet[0] - p.pos[0], player_feet[1] - p.pos[1], player_feet[2] - p.pos[2]];
        let dist = hypot3(to[0], to[1], to[2]);
        // a NaN distance passes, as `dist > range` is false in the JS
        if dist > GUARD_NPC_SPAWN_RANGE {
            continue;
        }
        if angle_deg(to, [sin(p.fwd_yaw), 0.0, cos(p.fwd_yaw)]) > GUARD_SEEN_ANGLE {
            continue;
        }
        let eye = [p.pos[0], p.pos[1] + 0.7, p.pos[2]];
        let d = if dist == 0.0 || dist.is_nan() { 1.0 } else { dist };
        let dir = [to[0] / d, (to[1] + 0.6) / d, to[2] / d];
        let hit = raycast(eye, dir, dist);
        if (!hit.is_finite() || hit >= dist - 1e-3)
            && cover(eye, dir, dist).partial_cmp(&(dist - 1e-3)) != Some(std::cmp::Ordering::Less)
        {
            return Some(i);
        }
    }
    None
}
