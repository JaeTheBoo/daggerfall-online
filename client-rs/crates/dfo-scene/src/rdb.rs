//! An RDB dungeon block laid out as `src/world/rdbLayout.js` `layoutRdbBlock` lays it out (DFU's RDBLayout.cs), the
//! parts a picture needs: every model (action doors too, closed, where the JS places them), every drawn flat, the
//! start marker and the lights (`src/world/dungeon/dungeonLights.js` `collectDungeonLights`).
//!
//! Left out because they move or decide, and the client only displays what the server decides: actions and their chains, door motion and locks, foes and treasure markers (archives 199
//! and 216 are markers, never drawn), the static-door list, and `dungeonLayout.js`'s RemoveOverlappingDoors, which
//! only matters where two blocks of one dungeon meet.

use dfo_assets::blocks::{
    RdbBlock, RdbObject, RDB_RESOURCE_FLAT, RDB_RESOURCE_LIGHT, RDB_RESOURCE_MODEL, ROTATION_DIVISOR,
};

use crate::mat::{multiply, trs, Mat4};
use crate::GLOBAL_SCALE;

/// The dungeon exit door's model (RDBLayout.ExitDoorModelID); it stands only in a dungeon's starting block.
pub const EXIT_DOOR_MODEL_ID: u32 = 70300;
/// Not an action door, despite its DOR tag (RDBLayout.RedBrickDoorModelID).
const RED_BRICK_DOOR_MODEL_ID: u32 = 72100;
const EDITOR_FLATS_ARCHIVE: u16 = 199;
/// The fixed treasure flats (loot.js RANDOM_TREASURE_ARCHIVE): markers, restored by the loot rules.
const FIXED_TREASURE_FLATS_ARCHIVE: u16 = 216;
/// The editor flat that marks where the player starts.
const START_MARKER_RECORD: u16 = 10;

/// A placed model: its ARCH3D id and its block-local matrix.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub model_id: u32,
    pub matrix: Mat4,
}

/// A drawn flat: its TEXTURE archive and record and the point the JS hands the scene (an RDB flat's pivot is its
/// centre; the scene lowers it by half the sprite's height, see `crate::build`).
#[derive(Clone, Debug, PartialEq)]
pub struct Flat {
    pub archive: u16,
    pub record: u16,
    pub pos: [f64; 3],
}

/// A dungeon point light (block-local): position and range in metres.
#[derive(Clone, Debug, PartialEq)]
pub struct Light {
    pub pos: [f64; 3],
    pub range: f64,
}

/// What a scene draws of one RDB block.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RdbLayout {
    /// Static models in object order (`placements`).
    pub placements: Vec<Placed>,
    /// Action doors, closed (`actionDoors`).
    pub action_doors: Vec<Placed>,
    pub flats: Vec<Flat>,
    /// The first start marker (`startMarkers[0]`), where a dungeon's player starts.
    pub start_marker: Option<[f64; 3]>,
    pub lights: Vec<Light>,
}

/// getModelMatrix: T(x, -y, z) * scale, then Rz, Rx, Ry by the record's negated rotations.
pub fn model_matrix(obj: &RdbObject) -> Mat4 {
    let mr = &obj.resources.model_resource;
    let deg = |r: i32| -(r as f64) / ROTATION_DIVISOR;
    let t = trs(
        [obj.x_pos as f64 * GLOBAL_SCALE, -(obj.y_pos as f64) * GLOBAL_SCALE, obj.z_pos as f64 * GLOBAL_SCALE],
        0.0,
        0.0,
        0.0,
        [1.0; 3],
    );
    let rz = trs([0.0; 3], 0.0, 0.0, deg(mr.z_rotation), [1.0; 3]);
    let rx = trs([0.0; 3], deg(mr.x_rotation), 0.0, 0.0, [1.0; 3]);
    let ry = trs([0.0; 3], 0.0, deg(mr.y_rotation), 0.0, [1.0; 3]);
    multiply(&multiply(&multiply(&t, &rz), &rx), &ry)
}

/// isActionDoor: DOR, DDR, NEW or CAV tagged models, except the red brick door.
fn is_action_door(rdb: &RdbBlock, model_reference: usize) -> bool {
    let r = &rdb.model_reference_list[model_reference];
    r.model_id_num != RED_BRICK_DOOR_MODEL_ID && matches!(r.description.as_str(), "DOR" | "DDR" | "NEW" | "CAV")
}

/// layoutRdbBlock (its drawn parts) plus collectDungeonLights. `allow_exit_doors` is the JS's `isStartingBlock`.
pub fn layout_rdb_block(rdb: &RdbBlock, allow_exit_doors: bool) -> RdbLayout {
    let mut out = RdbLayout::default();
    let objects = rdb.object_root_list.iter().filter_map(|g| g.rdb_objects.as_ref()).flatten();
    for obj in objects {
        let scaled =
            [obj.x_pos as f64 * GLOBAL_SCALE, -(obj.y_pos as f64) * GLOBAL_SCALE, obj.z_pos as f64 * GLOBAL_SCALE];
        match obj.object_type {
            RDB_RESOURCE_MODEL => {
                let reference = obj.resources.model_resource.model_index as usize;
                let Some(model_id) = rdb.model_reference_list.get(reference).map(|r| r.model_id_num) else {
                    continue; // the JS would throw on the missing reference; no real block has one
                };
                if model_id == EXIT_DOOR_MODEL_ID && !allow_exit_doors {
                    continue;
                }
                let placed = Placed { model_id, matrix: model_matrix(obj) };
                if is_action_door(rdb, reference) {
                    out.action_doors.push(placed);
                } else {
                    out.placements.push(placed);
                }
            }
            RDB_RESOURCE_FLAT => {
                let fr = &obj.resources.flat_resource;
                if fr.texture_archive == EDITOR_FLATS_ARCHIVE {
                    if fr.texture_record == START_MARKER_RECORD && out.start_marker.is_none() {
                        out.start_marker = Some(scaled);
                    }
                } else if fr.texture_archive != FIXED_TREASURE_FLATS_ARCHIVE {
                    out.flats.push(Flat { archive: fr.texture_archive, record: fr.texture_record, pos: scaled });
                }
            }
            RDB_RESOURCE_LIGHT => out
                .lights
                .push(Light { pos: scaled, range: obj.resources.light_resource.radius as f64 * GLOBAL_SCALE * 3.0 }),
            _ => {}
        }
    }
    out
}
