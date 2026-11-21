//! Where the faithful's rite stands in the scene (src/scenes/riteHost.js `createRiteHost`: `enter`, `placeHeart` and
//! `stand`): the circle's heart, the way it faces, and the scene point and yaw each of the faithful is stood at. The
//! omen's site is the nearest lane's gate (src/scenes/gate/gateLanes.js `nearCurrent`, `near_current` here).
//!
//! The right input for `dfo_scenerules::scenes::top::rite_host::RiteHost::frame`: it measures `feet` against
//! `rite_local_of(day)`, which is metres from the gate pixel's south-west corner, not the scene. Hand it the feet in the
//! pixel's frame, `feet_in_pixel(feet, pixelTranslation(px, py))`; the JS measures scene feet against `rite_heart`,
//! the same distance. The host's foes door stands each `RiteDo::Spawn { index, .. }` at `faithful_spot(day, heart,
//! index)`.
//!
//! The rest of the host (the words, the stand's law, the tend, the pass) is `dfo_scenerules`' `rite_host`; the circle's
//! roster and spot are `dfo_events::gate`'s; the layout is `dfo_scene::gate::rite::RiteLayout`.

use dfo_events::gate::law::gate_spot_local;
use dfo_events::gate::rite::{rite_faithful_of, rite_local_of};
use dfo_motor::jsmath::atan2;
use dfo_scene::gate::rite::RiteLayout;
use dfo_scenerules::scenes::gate::gate_lanes::nearest_lane;

/// `enter`'s `facing`: from the circle toward the gate.
pub fn rite_facing(day: f64) -> f64 {
    let [e, n] = rite_local_of(day);
    let [gx, gz] = gate_spot_local(day);
    atan2(gx - e, gz - n)
}

/// `placeHeart`'s x and z: the pixel's scene translation plus the circle's local [east, north]. The y is the ground's
/// (the host's `groundAt` there, else its coarse ground, else the translation's y).
pub fn rite_heart_xz(day: f64, translation: [f64; 3]) -> [f64; 2] {
    let [e, n] = rite_local_of(day);
    [translation[0] + e, translation[2] + n]
}

/// Scene feet in the gate pixel's frame (`rite_local_of`'s), for `RiteHost::frame`.
pub fn feet_in_pixel(feet: [f64; 3], translation: [f64; 3]) -> [f64; 3] {
    [feet[0] - translation[0], feet[1], feet[2] - translation[2]]
}

/// `stand`: where roster place `index` (`rite_faithful_of(day)`'s) is stood, a scene [x, z] about `heart` ([x, z]),
/// and its yaw - the Summoner behind the altar, the rest round the ring. None past the roster.
pub fn faithful_spot(day: f64, heart: [f64; 2], index: usize) -> Option<([f64; 2], f64)> {
    let roster = rite_faithful_of(day);
    let m = roster.get(index)?;
    let layout = RiteLayout::new(rite_facing(day));
    let [x, z, yaw] =
        if m.summoner { layout.summoner } else { *layout.ring(roster.len() as u32 - 1).get(index.checked_sub(1)?)? };
    Some(([heart[0] + x, heart[1] + z], yaw))
}

/// `nearCurrent`: of each lane's gate (`lanes`, each with its current state's site pixel, or None), the nearest to the
/// player's pixel `here` - else the Bay lane's state (`bay`, the index of the Bay's lane in `lanes`).
pub fn near_current(lanes: &[i64], sites: &[Option<(f64, f64)>], here: Option<(f64, f64)>, bay: usize) -> usize {
    nearest_lane(lanes, sites, here).unwrap_or(bay)
}
