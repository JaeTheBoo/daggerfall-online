//! `src/systems/naval/shotKinds.js`, the parts dfo-sea (gunnery, captain, tables) leaves: a load's fire chance, whether
//! it fires the rig, and the next load a deck's choice cycles to. The loads' table and `shotGun` are dfo-sea's.

use dfo_motor::jsmath::min;
use dfo_sea::gunnery::shot_id;
use dfo_sea::tables::SHOT_ORDER;

/// The most a captain's fire share lifts a load's fire chance to.
pub const FIRE_MOST: f64 = 0.9;
/// `SHOT_CODES`: each load's row.
pub fn shot_code(s: &str) -> Option<usize> {
    SHOT_ORDER.iter().position(|&o| o == s)
}

/// The fire a load sets of itself (heated shot's), None for a load that sets none.
fn own_fire(shot: &str) -> Option<f64> {
    (shot_id(shot) == "heated").then_some(0.45)
}

/// `shotFireChance(shot, fireChance, k)`: a hit's chance to set her afire - the load's own, else the gun's; scaled
/// by `k` up to FIRE_MOST.
pub fn shot_fire_chance(shot: Option<&str>, fire_chance: f64, k: f64) -> f64 {
    let c = shot.map_or(fire_chance, |s| own_fire(s).unwrap_or(fire_chance));
    if k == 1.0 {
        c
    } else {
        min(FIRE_MOST, c * k)
    }
}

/// `shotRigFire(shot)`: whether the load sets her rig afire.
pub fn shot_rig_fire(shot: Option<&str>) -> bool {
    shot.is_some_and(|s| shot_id(s) == "heated")
}

/// `nextShot(shot, dir)`: the load after (or, `dir` < 0, before) this one.
pub fn next_shot(shot: &str, dir: f64) -> &'static str {
    let i = shot_code(shot_id(shot)).unwrap_or(0);
    let n = SHOT_ORDER.len();
    SHOT_ORDER[(i + if dir < 0.0 { n - 1 } else { 1 }) % n]
}
