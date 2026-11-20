//! The dungeon's client rules, from `src/systems/dungeon/` and `src/net/madeDungeonIds.js`: the sense pulse and the
//! echoes, a foe's marks and levels, the respawn clock, a room's encounters, the tiers' words, the made dungeons' ids.

// The JS's own `!(a <= b)` tests are kept: each is false for NaN, which the rules lean on.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::needless_range_loop)]

pub mod echo;
pub mod made_ids;
pub mod marks;
pub mod respawn;
pub mod room;
pub mod sense;
pub mod tier;

/// A box: its least and most corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    /// The JS record's `min`.
    pub min: [f64; 3],
    /// The JS record's `max`.
    pub max: [f64; 3],
}

/// `isVec3`: an array of at least three finite numbers.
pub fn vec3(v: Option<&serde_json::Value>) -> Option<[f64; 3]> {
    let a = v?.as_array()?;
    if a.len() < 3 {
        return None;
    }
    let x = crate::js::finite_num(a.first())?;
    let y = crate::js::finite_num(a.get(1))?;
    let z = crate::js::finite_num(a.get(2))?;
    Some([x, y, z])
}

/// A box from JSON `{ min, max }`, each a vec3.
pub fn aabb(v: Option<&serde_json::Value>) -> Option<Aabb> {
    let v = v?;
    Some(Aabb { min: vec3(v.get("min"))?, max: vec3(v.get("max"))? })
}

/// What a ray meets (`collider.raycastHit(origin, dir, len, { skip })`): the distance to the hit, or `None` (no hit, or
/// a distance that is not finite).
pub trait Raycast {
    fn raycast_hit(&self, origin: [f64; 3], dir: [f64; 3], len: f64, skip: Option<&str>) -> Option<f64>;
}
