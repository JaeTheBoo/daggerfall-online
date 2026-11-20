//! Each dungeon's own model, enlarged, under the overworld travel view (src/systems/travel/travelDungeonModels.js):
//! which dungeons stand as models, which of their exterior's models is drawn (the one carrying DFU's dungeon-entrance
//! door, else the biggest), how much it grows and the matrix it is drawn by.

// `!(x > y)`: a NaN reads as the JS's own test reads it.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::mat::{multiply, trs, Mat4};
use crate::mesh::{sub_mesh_door_type, DoorType};

/// How many dungeons stand as models at once, the nearest.
pub const TV_DUNGEON_MODELS_MAX: usize = 12;
/// The height every dungeon's model stands at, metres - one size in the world.
pub const TV_DUNGEON_ICON_M: f64 = 24.0;
/// Never more than twelve times its own size.
pub const TV_DUNGEON_GROW_MAX: f64 = 12.0;
/// How many dungeons' models start loading in one frame.
pub const TV_DUNGEON_LOADS_PER_FRAME: usize = 1;
/// A model grown no more than this over a built pixel is the world's own, left to it.
pub const TV_DUNGEON_GROWN_MIN: f64 = 1.05;

/// A dungeon near the traveller: its key and its distance.
pub trait Near {
    fn key(&self) -> &str;
    fn d(&self) -> f64;
}

/// dungeonModelSet: nearest first (ties by key), at most `max`.
pub fn dungeon_model_set<T: Near + Clone>(list: &[T], max: usize) -> Vec<T> {
    let mut v = list.to_vec();
    dfo_js::sort_by(&mut v, |a, b| match a.d() - b.d() {
        d if d != 0.0 && !d.is_nan() => d,
        _ => f64::from(dfo_js::utf16_cmp(a.key(), b.key()) as i8),
    });
    v.truncate(max);
    v
}

/// startDungeonLoads: hands `start` the nearest of the set not yet `held`, at most `max`, none while the view is not
/// fully up. Answers how many it started.
pub fn start_dungeon_loads<T: Near>(
    list: &[T],
    held: impl Fn(&str) -> bool,
    up: bool,
    mut start: impl FnMut(&T),
    max: usize,
) -> usize {
    if !up {
        return 0;
    }
    let mut n = 0;
    for g in list {
        if n >= max {
            break;
        }
        if held(g.key()) {
            continue;
        }
        start(g);
        n += 1;
    }
    n
}

/// A sub-mesh as the entrance test reads it: its picture and whether it has a plane to be the door.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubMeshDoor {
    pub archive: u32,
    pub record: u32,
    pub has_plane: bool,
}

/// meshHasDungeonEntrance: DFU's door law on a sub-mesh with a plane.
pub fn mesh_has_dungeon_entrance(subs: &[SubMeshDoor]) -> bool {
    subs.iter().any(|s| s.has_plane && sub_mesh_door_type(s.archive, s.record) == Some(DoorType::DungeonEntrance))
}

/// A model a block places.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub model_id: u32,
    pub matrix: Mat4,
    pub enhanced_only: bool,
}

/// A laid block: its origin and its placed models.
#[derive(Clone, Debug, PartialEq)]
pub struct LaidBlock {
    pub origin_x: f64,
    pub origin_z: f64,
    pub models: Vec<Placed>,
}

/// An ARCH3D mesh as the pick reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshInfo {
    pub subs: Vec<SubMeshDoor>,
    pub total_triangles: u32,
}

/// The pick: its model, its placement (location level 0) and whether it carries the entrance.
#[derive(Clone, Debug, PartialEq)]
pub struct EntranceModel {
    pub model_id: u32,
    pub local: Mat4,
    pub entrance: bool,
}

/// dungeonEntranceModel: the first placed model whose mesh carries a dungeon entrance, else the one of the most
/// triangles; its matrix the pixel build's own. `mesh_of` answers None where the player's ARCH3D has no such model.
pub fn dungeon_entrance_model(
    blocks: &[LaidBlock],
    loc_x: f64,
    loc_z: f64,
    mesh_of: impl Fn(u32) -> Option<MeshInfo>,
    enhanced: bool,
) -> Option<EntranceModel> {
    let mut best = None;
    let mut most: i64 = -1;
    for b in blocks {
        for placed in &b.models {
            if placed.enhanced_only && !enhanced {
                continue;
            }
            let Some(mesh) = mesh_of(placed.model_id) else { continue };
            let entrance = mesh_has_dungeon_entrance(&mesh.subs);
            let tris = mesh.total_triangles as i64;
            if !entrance && tris <= most {
                continue;
            }
            let local =
                multiply(&trs([loc_x + b.origin_x, 0.0, loc_z + b.origin_z], 0.0, 0.0, 0.0, [1.0; 3]), &placed.matrix);
            if entrance {
                return Some(EntranceModel { model_id: placed.model_id, local, entrance: true });
            }
            most = tris;
            best = Some(EntranceModel { model_id: placed.model_id, local, entrance: false });
        }
    }
    best
}

/// owDungeonGrow: the times its own size a model `h` metres tall is drawn - to TV_DUNGEON_ICON_M, never smaller than
/// itself nor past TV_DUNGEON_GROW_MAX - eased in by the view's `blend` (0 the head, 1 the sky).
pub fn ow_dungeon_grow(h: f64, blend: f64) -> f64 {
    if !(h > 0.0) {
        return 1.0;
    }
    let b = if blend.is_finite() { blend.clamp(0.0, 1.0) } else { 1.0 };
    let full = TV_DUNGEON_GROW_MAX.min(TV_DUNGEON_ICON_M / h).max(1.0);
    1.0 + (full - 1.0) * b
}

/// grownModelMatrix: `local` grown `g` times about its foot (the middle of its box's plan on the level), the foot
/// stood on `at`: T(at) S(g) T(-foot) local, for an affine placement.
pub fn grown_model_matrix(local: &Mat4, bx: &[f64; 6], at: [f64; 3], g: f64) -> Mat4 {
    let fx = (bx[0] + bx[3]) / 2.0;
    let fz = (bx[2] + bx[5]) / 2.0;
    let mut out = [0f32; 16];
    for c in 0..3 {
        for r in 0..3 {
            out[4 * c + r] = (g * local[4 * c + r] as f64) as f32;
        }
    }
    out[12] = (g * (local[12] as f64 - fx) + at[0]) as f32;
    out[13] = (g * local[13] as f64 + at[1]) as f32;
    out[14] = (g * (local[14] as f64 - fz) + at[2]) as f32;
    out[15] = 1.0;
    out
}

/// owDungeonDrawn: always past the built grid, over it only once grown past the world's.
pub fn ow_dungeon_drawn(g: f64, built: bool) -> bool {
    !built || g > TV_DUNGEON_GROWN_MIN
}

/// modelFoot: the middle of a box's plan, on the location's level.
pub fn model_foot(bx: &[f64; 6]) -> [f64; 3] {
    [(bx[0] + bx[3]) / 2.0, 0.0, (bx[2] + bx[5]) / 2.0]
}
