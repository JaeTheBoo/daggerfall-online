//! src/world/standingHorses.js: which flats are a town's standing horses, and each one's heading and idle seed off its
//! key, the same on every machine. Standing them in 3D (the rig, the budget) is the drawing host's.

use crate::js::imul;

/// The most standing horses a host stands in 3D at once, nearest first.
pub const STANDING_HORSES_MAX: usize = 8;
/// How far from the eye a standing horse stands in 3D, metres.
pub const STANDING_HORSE_RANGE: f64 = 60.0;
/// A horse already standing keeps its place this much past the cut.
pub const STANDING_HORSE_HOLD: f64 = 1.15;
/// TEXTURE.201, the animals' flats; records 0 and 1 are the horses (src/systems/soundClips.js ANIMAL_SOUND_BY_RECORD).
pub const ANIMALS_ARCHIVE: u32 = 201;

/// Is this flat one of Daggerfall's town horses?
pub fn is_standing_horse_flat(archive: u32, record: u32) -> bool {
    archive == ANIMALS_ARCHIVE && (record == 0 || record == 1)
}

/// FNV-1a over a key's UTF-16 code units, as the JS hashes a string.
fn hash_of(key: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for c in key.encode_utf16() {
        h ^= u32::from(c);
        h = imul(h, 0x0100_0193);
    }
    h
}

/// A standing horse's heading in radians (0 looks down +Z).
pub fn standing_horse_yaw(key: &str) -> f64 {
    (f64::from(hash_of(key) % 3600) / 3600.0) * 2.0 * std::f64::consts::PI
}

/// A standing horse's idle phase seed, 1..=65535.
pub fn standing_horse_seed(key: &str) -> u32 {
    1 + hash_of(&format!("seed:{key}")) % 65535
}
