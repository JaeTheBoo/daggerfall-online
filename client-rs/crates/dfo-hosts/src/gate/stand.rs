//! The court stood into a built dungeon context (src/scenes/gate/gateStand.js), its display side: the walkways'
//! slabs and the floating shards, each a matrix moved every frame on the shared clocks, the floor's triangles for the
//! collider, and the name the way home wears. The meshes are dfo-scene::gate's (`arena`, `deadlands`); the night's
//! plan is the court's law.

use dfo_scene::gate::arena::{court_floor_tris, slab_matrix, walk_slabs, CourtLaw, CourtPlan};
use dfo_scene::gate::deadlands::{deadlands_shards, shard_matrix, DeadArena};

/// The collider's bucket for the court's floor.
pub const COURT_BUCKET: &str = "wb:court";
/// The name the way home wears (src/world/gate/gateArena.js COURT_TEXT.wayHome).
pub const WAY_HOME: &str = "The way back to Tamriel";

/// What the court stands into a context: each walkway slab's matrix, each shard's, the floor's triangles.
#[derive(Clone, Debug, PartialEq)]
pub struct CourtStand {
    pub slabs: Vec<[f32; 16]>,
    pub shards: Vec<[f32; 16]>,
    pub floor_tris: Vec<f32>,
}

/// standCourt and standDeadlands: the night's court at the relay's `now` with the crossings `xa` laid, its shards at
/// the sky's `seconds`.
pub fn stand_court(
    law: &CourtLaw,
    plan: &CourtPlan,
    arena: &DeadArena,
    xa: &[f64],
    now: f64,
    seconds: f64,
) -> CourtStand {
    CourtStand {
        slabs: walk_slabs(law, plan).iter().map(|s| slab_matrix(law, s, xa, now)).collect(),
        shards: deadlands_shards(arena).iter().map(|s| shard_matrix(arena, s, seconds)).collect(),
        floor_tris: court_floor_tris(law, plan),
    }
}

/// The court's activation names: an exit's is the way home.
pub fn court_namer(key: &str) -> Option<&'static str> {
    key.starts_with("exit:").then_some(WAY_HOME)
}
