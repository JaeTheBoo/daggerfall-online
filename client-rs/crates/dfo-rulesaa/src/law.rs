//! The watch's numbers and its two geometric laws (`src/scenes/cityGuards.js`): the angle a person faces from the
//! player (`angleDeg`) and the indoor watch's fan into a room (`indoorWatchSpot`).
//!
//! The collider is the host's: `indoor_watch_spot` takes its down ray and its capsule walk as closures.

use dfo_actors::enemy::spacing::DOORWAY_DEPTH;
use dfo_actors::player::doors::{CAPSULE_HEIGHT, CAPSULE_RADIUS};
use dfo_motor::jsmath::{acos, ceil, hypot2, max, min};

/// `KNIGHT_CITY_WATCH`: the watch's mobile type.
pub const GUARD_MOBILE_TYPE: u32 = 146;
/// `MAX_ACTIVE_GUARD_SPAWNS`.
pub const MAX_ACTIVE_GUARD_SPAWNS: usize = 5;
/// `FRIGHTENED_RUN_SECONDS`: how long a watchman frightened off by a beast runs before he is gone.
pub const FRIGHTENED_RUN_SECONDS: f64 = 5.0;
/// `DEFENDER_LEAVE_LEG_SECONDS`: one leg of a stood-down defender's walk off.
pub const DEFENDER_LEAVE_LEG_SECONDS: f64 = 3.0;
/// `GUARD_NPC_SPAWN_RANGE`.
pub const GUARD_NPC_SPAWN_RANGE: f64 = 77.5;
/// `GUARD_BEHIND_ANGLE`: a passer-by this far behind the player may be turned.
pub const GUARD_BEHIND_ANGLE: f64 = 105.469;
/// `GUARD_SEEN_ANGLE`: a person facing the player within this many degrees sees a crime.
pub const GUARD_SEEN_ANGLE: f64 = 95.0;
/// `GUARD_FALLBACK_MIN_DIST` (encounters.js `SPAWNER_ARMS.cityGuards`).
pub const GUARD_FALLBACK_MIN_DIST: f64 = 12.8;
/// `GUARD_FALLBACK_MAX_DIST`.
pub const GUARD_FALLBACK_MAX_DIST: f64 = 51.2;
/// `GUARD_PLACE_ATTEMPTS`: tries at the ring per watchman.
pub const GUARD_PLACE_ATTEMPTS: usize = 12;
/// `GUARD_INDOOR_DOOR_OFFSET`: one player radius and a little clear of the door plane.
pub const GUARD_INDOOR_DOOR_OFFSET: f64 = CAPSULE_RADIUS + 0.1;
/// `GUARD_INDOOR_INSET`: how far into the room past the threshold the indoor watch stands.
pub const GUARD_INDOOR_INSET: f64 = DOORWAY_DEPTH + 0.6;
/// `GUARD_INDOOR_LANE`: the gap between the lanes of the indoor fan.
pub const GUARD_INDOOR_LANE: f64 = 0.9;
/// `CRIME_ASSAULT` and `CRIME_MURDER` (court.js's enum).
pub const CRIME_ASSAULT: u32 = 4;
pub const CRIME_MURDER: u32 = 5;
/// The tripled give-up timer a crime's watchman pursues with (`makeHostileToPlayer(600, ...)`).
pub const PURSUIT_TICKS: f64 = 600.0;

/// `angleDeg(v, fwd)`: the angle on the ground between two directions, in degrees.
pub fn angle_deg(v: [f64; 3], fwd: [f64; 3]) -> f64 {
    let or = |x: f64| if x == 0.0 || x.is_nan() { 1e-9 } else { x };
    let l = or(hypot2(v[0], v[2]));
    let f = or(hypot2(fwd[0], fwd[2]));
    let c = (v[0] * fwd[0] + v[2] * fwd[2]) / (l * f);
    acos(max(-1.0, min(1.0, c))) * 180.0 / std::f64::consts::PI
}

/// A collider's ray: (origin, direction, reach) to the hit's distance.
pub type Ray<'a> = &'a mut dyn FnMut([f64; 3], [f64; 3], f64) -> f64;
/// A capsule walk: moves the spot by (dx, dz) at a height, answers its `grounded`.
pub type CapsuleWalk<'a> = &'a mut dyn FnMut(&mut [f64; 3], f64, f64, f64) -> Option<bool>;

/// `indoorWatchSpot(at, normal, i, collider)`: the i-th watchman's spot - from the door's arrival point, down to the
/// floor, then along the door's into-the-room normal past the threshold and out to its lane.
///
/// `ray(origin, dir, reach)` is `collider.raycast` (non-finite for none), `None` with no collider. `walk(spot, dx, dz)`
/// is `collider.move(spot, dx, 0, dz, CAPSULE_HEIGHT, true)` moving `spot` in place and answering its `grounded`
/// (`None` when the move answers nothing); `None` steps straight.
pub fn indoor_watch_spot(
    at: [f64; 3],
    normal: [f64; 3],
    i: usize,
    ray: Option<Ray<'_>>,
    mut walk: Option<CapsuleWalk<'_>>,
) -> [f64; 3] {
    let nl = hypot2(normal[0], normal[2]);
    let nl = if nl == 0.0 || nl.is_nan() { 1.0 } else { nl };
    let (nx, nz) = (normal[0] / nl, normal[2] / nl);
    let lane =
        if i == 0 { 0.0 } else { (if i % 2 == 1 { 1.0 } else { -1.0 }) * ceil(i as f64 / 2.0) * GUARD_INDOOR_LANE };
    let inset = GUARD_INDOOR_INSET - GUARD_INDOOR_DOOR_OFFSET;
    let mut spot = at;
    if let Some(ray) = ray {
        let down = ray([spot[0], spot[1] + 0.1, spot[2]], [0.0, -1.0, 0.0], 3.5);
        if down.is_finite() {
            spot[1] = spot[1] + 0.1 - down;
        }
    }
    for (dx, dz) in [(nx * inset, nz * inset), (-nz * lane, nx * lane)] {
        if !(hypot2(dx, dz) > 1e-6) {
            continue;
        }
        match walk.as_mut() {
            None => {
                spot[0] += dx;
                spot[2] += dz;
            }
            Some(walk) => {
                let was = spot;
                if walk(&mut spot, dx, dz, CAPSULE_HEIGHT) == Some(false) {
                    spot = was;
                }
            }
        }
    }
    spot
}
