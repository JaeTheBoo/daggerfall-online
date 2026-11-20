//! A room's encounters on the relay host (`src/systems/dungeon/roomEncounters.js`): the rest ask's pacing, the check
//! of an asker's spot, the host's own search. `readRestAsk` and its bounds are dfo-wire's (gs).

use super::Raycast;
use dfo_motor::jsmath;

/// `REST_ASK_WAIT_MS`.
pub const REST_ASK_WAIT_MS: f64 = 15_000.0;
/// `REST_ASK_GAP_MS`.
pub const REST_ASK_GAP_MS: f64 = 20_000.0;
/// `REST_ASK_SPOT_SLACK`.
pub const REST_ASK_SPOT_SLACK: f64 = 0.05;
/// `ENCOUNTER_PLACE_ATTEMPTS`.
pub const ENCOUNTER_PLACE_ATTEMPTS: usize = 12;
/// `SHARED_FOES_MAX`.
pub const SHARED_FOES_MAX: usize = 32;
/// `XF_WHOLE`, `XF_STANDING`.
pub const XF_WHOLE: i64 = 1;
/// One of the table above, as the JS names it.
pub const XF_STANDING: i64 = 2;

/// `PLACE_FOE_DEFAULTS` (src/systems/quest/sceneMount.js), the parts the check reads.
// shortcut: private copy of src/systems/quest/sceneMount.js:PLACE_FOE_DEFAULTS, dedupe at merge.
pub const OVERLAP_SPHERE_RADIUS: f64 = 0.65;
/// One of the table above, as the JS names it.
pub const SEPARATION_DISTANCE: f64 = 1.25;
/// One of the table above, as the JS names it.
pub const MAX_FLOOR_DISTANCE: f64 = 4.0;

/// `restAskDue(askedAt, who, nowMs)`: one ask a REST_ASK_GAP_MS for each asker; stamps it when due.
pub fn rest_ask_due<K: PartialEq + Clone>(asked_at: &mut Vec<(K, f64)>, who: &K, now_ms: f64) -> bool {
    let last = asked_at.iter().find(|(k, _)| k == who).map_or(f64::NEG_INFINITY, |(_, t)| *t);
    if now_ms - last < REST_ASK_GAP_MS {
        return false;
    }
    match asked_at.iter_mut().find(|(k, _)| k == who) {
        Some(e) => e.1 = now_ms,
        None => asked_at.push((who.clone(), now_ms)),
    }
    true
}

/// The room the check reads: its walls, what stands in it, a fire's ward.
pub trait Room: Raycast {
    fn sphere_overlaps(&self, at: [f64; 3], r: f64) -> bool;
    fn occupied(&self, at: [f64; 3], r: f64) -> bool;
    fn warded(&self, at: [f64; 3]) -> bool;
}

/// `askedSpotStands(spot, band, feet, room)`: the spot where it holds, or `None`.
pub fn asked_spot_stands(
    spot: [f64; 3],
    min_distance: f64,
    max_distance: f64,
    feet: [f64; 3],
    room: &dyn Room,
) -> Option<[f64; 3]> {
    let slack = REST_ASK_SPOT_SLACK;
    let origin = [feet[0], feet[1] + 0.9, feet[2]];
    let (dx, dz) = (spot[0] - origin[0], spot[2] - origin[2]);
    let dist = jsmath::hypot2(dx, dz);
    if !(dist >= min_distance - slack && dist <= max_distance + slack) || dist < slack {
        return None;
    }
    // a hit's `dist` that is not a number reads as no wall
    let wall = room.raycast_hit(origin, [dx / dist, 0.0, dz / dist], dist, None).unwrap_or(f64::NAN);
    if wall < dist - slack {
        return None;
    }
    let floor = room.raycast_hit(spot, [0.0, -1.0, 0.0], MAX_FLOOR_DISTANCE, None).unwrap_or(f64::NAN);
    if !((floor - SEPARATION_DISTANCE).abs() <= slack) {
        return None;
    }
    if room.sphere_overlaps(spot, OVERLAP_SPHERE_RADIUS) || room.occupied(spot, OVERLAP_SPHERE_RADIUS) {
        return None;
    }
    if room.warded(spot) {
        return None;
    }
    Some(spot)
}

/// `encounterSpotIn(env, band, warded, tries)`: the host's search (`place` is PlaceFoeFreely), a warded spot tried again.
pub fn encounter_spot_in(
    place: &mut dyn FnMut() -> Option<[f64; 3]>,
    warded: &dyn Fn([f64; 3]) -> bool,
    tries: usize,
) -> Option<[f64; 3]> {
    let mut spot = None;
    let mut i = 0;
    while i < tries && spot.is_none() {
        spot = place().filter(|s| !warded(*s));
        i += 1;
    }
    spot
}
