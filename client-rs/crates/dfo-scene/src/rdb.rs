//! An RDB dungeon block laid out as `src/world/rdbLayout.js` `layoutRdbBlock` lays it out (DFU's RDBLayout.cs), the
//! parts a picture needs: every model (action doors too, closed, where the JS places them), every drawn flat, the
//! start marker and the lights (`src/world/dungeon/dungeonLights.js` `collectDungeonLights`).
//!
//! Doors and action objects are display data: each action door's lock and action, each acting model's or flat's action
//! record and its chain links, and the static doors (`src/world/staticDoors.js`). What they do when used, and door
//! motion, are the server's. Left out because the server decides them: foes and treasure (archives 199 and 216 are
//! markers, never drawn). A whole dungeon's blocks, and its overlapping doors, are `crate::dungeon`'s.

use dfo_assets::blocks::{
    RdbBlock, RdbObject, RDB_RESOURCE_FLAT, RDB_RESOURCE_LIGHT, RDB_RESOURCE_MODEL, ROTATION_DIVISOR,
};

use std::collections::BTreeMap;

use crate::doors::{static_doors, StaticDoor};
use crate::mat::{multiply, trs, Mat4};
use crate::mesh::ModelDoor;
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
/// The editor flat that marks where the player enters.
const ENTER_MARKER_RECORD: u16 = 8;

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

/// A point light (block- or room-local): position and range in metres, colour times intensity.
#[derive(Clone, Debug, PartialEq)]
pub struct Light {
    pub pos: [f64; 3],
    pub range: f64,
    pub color: [f32; 3],
}

impl Light {
    /// A dungeon light: the lantern colour (src/world/dungeon/dungeonLights.js DUNGEON_LIGHT_COLOR).
    pub fn lantern(pos: [f64; 3], range: f64) -> Light {
        Light { pos, range, color: [crate::build::DUNGEON_LIGHT_INTENSITY; 3] }
    }
}

/// What a scene draws of one RDB block, and its doors and actions as display data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RdbLayout {
    /// Static models in object order (`placements`).
    pub placements: Vec<Placed>,
    /// Each placement's object position and action, in the same order.
    pub placement_info: Vec<ObjectInfo>,
    /// Action doors, closed (`actionDoors`).
    pub action_doors: Vec<Placed>,
    /// Each action door's lock, action and whether a dungeon's overlap pass took it out, in the same order.
    pub door_info: Vec<DoorInfo>,
    pub flats: Vec<Flat>,
    /// Each drawn flat's object position and action, in the same order.
    pub flat_info: Vec<ObjectInfo>,
    /// The first start marker (`startMarkers[0]`), where a dungeon's player starts.
    pub start_marker: Option<[f64; 3]>,
    /// The first enter marker (`enterMarkers[0]`).
    pub enter_marker: Option<[f64; 3]>,
    pub lights: Vec<Light>,
    /// Every door face of every static model (`exitDoors`, DFU's name): only a dungeon-exit one leaves the dungeon.
    pub exit_doors: Vec<StaticDoor>,
    /// The water's height in native units (10000: no water), off the first start marker.
    pub water_level: i32,
    pub castle_block: bool,
}

/// An object's place in its block's object list (`position`, the action chains' key) and its action, if it acts.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectInfo {
    pub position: usize,
    pub action: Option<Action>,
}

/// An action door's record: `loadID` (block position + object position), its starting lock (`LOCK_VALUES`, `None`
/// past the table) and its action. `disabled` is RemoveOverlappingDoors' verdict (`crate::dungeon`).
#[derive(Clone, Debug, PartialEq)]
pub struct DoorInfo {
    pub position: usize,
    pub load_id: usize,
    pub starting_lock: Option<u8>,
    pub action: Option<Action>,
    pub disabled: bool,
}

/// buildAction: a model's or flat's action record. Rotation is degrees, translation metres; `next_object` and
/// `previous_object` are the linked objects' positions, -1 when the link names no acting object of the block.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub description: String,
    pub sound_index: u32,
    pub duration: u32,
    pub magnitude: u32,
    pub axis_raw: u32,
    pub trigger_flag: u32,
    pub action_flag: u32,
    pub is_flat: bool,
    pub rotation: [f64; 3],
    pub translation: [f64; 3],
    pub next_object: i64,
    pub previous_object: i64,
}

/// src/world/rdbLayout.js ACTION_FLAGS' values: an undefined one reads as None (0).
const ACTION_FLAG_VALUES: [u32; 32] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0b, 0x0c, 0x0e, 0x10, 0x11, 0x12, 0x14, 0x15, 0x16,
    0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x32, 0x63, 0x64,
];
const TRIGGER_FLAG_VALUES: [u32; 9] = [0x00, 0x01, 0x02, 0x03, 0x05, 0x06, 0x08, 0x09, 0x0a];
const LOCK_VALUES: [u8; 16] =
    [0x00, 0x02, 0x04, 0x06, 0x08, 0x0a, 0x0c, 0x0e, 0x10, 0x12, 0x14, 0x19, 0x1e, 0x32, 0x80, 0xff];
/// The axes (src/world/rdbLayout.js AXES): NegativeX 1, PositiveX 2, NegativeY 3, PositiveY 4, NegativeZ 5, PositiveZ 6.
const AXIS_SIGNS: [[f64; 3]; 7] =
    [[0.0; 3], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0], [0.0, 0.0, 1.0]];

/// buildAction, with rotationActionVector and translationActionVector and the coffin-lid and wheel turns.
#[allow(clippy::too_many_arguments)]
fn build_action(
    description: &str,
    sound_index: u32,
    duration: u32,
    magnitude: u32,
    axis_raw: u32,
    trigger_raw: u32,
    action_raw: u32,
    is_flat: bool,
) -> Action {
    let mut a = Action {
        description: description.to_string(),
        sound_index,
        duration,
        magnitude,
        axis_raw,
        trigger_flag: if TRIGGER_FLAG_VALUES.contains(&trigger_raw) { trigger_raw } else { 0 },
        action_flag: if ACTION_FLAG_VALUES.contains(&action_raw) { action_raw } else { 0 },
        is_flat,
        rotation: [0.0; 3],
        translation: [0.0; 3],
        next_object: -1,
        previous_object: -1,
    };
    let sign = |axis: u32| AXIS_SIGNS.get(axis as usize).copied().unwrap_or([0.0; 3]);
    // translationActionVector: x and z run against their axis, y with it.
    let translate = |a: &mut Action, axis: u32| {
        let s = sign(axis);
        let m = a.magnitude as f64;
        // Each untouched axis stays +0; a moved one keeps the JS's sign, -0 included.
        let flip = [-1.0, 1.0, -1.0];
        a.translation = [0, 1, 2].map(|i| if s[i] == 0.0 { 0.0 } else { flip[i] * s[i] * m * GLOBAL_SCALE });
    };
    match a.action_flag {
        0x01 => translate(&mut a, axis_raw),
        0x08 => {
            let mut axis = axis_raw;
            if axis_raw == 13 && description == "TRP" {
                axis = 1;
                a.magnitude = 400; // classic's 392 lets the player stick to the slope
            }
            let m = a.magnitude as f64;
            a.rotation = sign(axis).map(|s| if s == 0.0 { 0.0 } else { s * m / ROTATION_DIVISOR });
        }
        f @ 0x02..=0x07 => {
            a.duration = 50;
            a.magnitude = axis_raw * 8;
            // PositiveX 0x02 .. NegativeZ 0x07 map to the axes PositiveX 2, NegativeX 1, PositiveY 4, NegativeY 3,
            // PositiveZ 6, NegativeZ 5.
            translate(&mut a, [2, 1, 4, 3, 6, 5][(f - 2) as usize]);
        }
        _ => {}
    }
    match description {
        "LID" => a.rotation = [0.0, 0.0, -90.0],
        "WHE" => a.rotation = [0.0, -360.0, 0.0],
        _ => {}
    }
    a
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

/// layoutRdbBlock (its drawn parts) plus collectDungeonLights, without static doors. `allow_exit_doors` is the JS's
/// `isStartingBlock`.
pub fn layout_rdb_block(rdb: &RdbBlock, allow_exit_doors: bool) -> RdbLayout {
    layout_rdb_block_doors(rdb, 0, 0, allow_exit_doors, |_| Vec::new())
}

/// Where an acting object's action lives, for the chain pass.
#[derive(Clone, Copy)]
enum Slot {
    Placement(usize),
    Door(usize),
    Flat(usize),
    Marker,
}

/// layoutRdbBlock whole: `block_index` and `block_position` are the block's BLOCKS.BSA index and its record offset
/// (`dfBlock.position`, the doors' `loadID` base); `doors_of` answers a model's door faces (dfMeshToModel `doors`).
pub fn layout_rdb_block_doors(
    rdb: &RdbBlock,
    block_index: usize,
    block_position: usize,
    allow_exit_doors: bool,
    mut doors_of: impl FnMut(u32) -> Vec<ModelDoor>,
) -> RdbLayout {
    let mut out = RdbLayout { water_level: 10000, ..RdbLayout::default() };
    // position -> (next key, previous key, the action's slot), first object at a position wins.
    let mut links: BTreeMap<i64, (i64, i64, Option<Slot>)> = BTreeMap::new();
    let mut start_position = None;
    let objects = rdb.object_root_list.iter().filter_map(|g| g.rdb_objects.as_ref()).flatten();
    for obj in objects {
        let scaled =
            [obj.x_pos as f64 * GLOBAL_SCALE, -(obj.y_pos as f64) * GLOBAL_SCALE, obj.z_pos as f64 * GLOBAL_SCALE];
        let pos = obj.position as i64;
        match obj.object_type {
            RDB_RESOURCE_MODEL => {
                let mr = &obj.resources.model_resource;
                let reference = mr.model_index as usize;
                let Some(model_ref) = rdb.model_reference_list.get(reference) else {
                    continue; // the JS would throw on the missing reference; no real block has one
                };
                let model_id = model_ref.model_id_num;
                if model_id == EXIT_DOOR_MODEL_ID && !allow_exit_doors {
                    continue;
                }
                let matrix = model_matrix(obj);
                let ar = &mr.action_resource;
                let action = (ar.flags != 0).then(|| {
                    build_action(
                        &model_ref.description,
                        mr.sound_index as u32,
                        ar.duration as u32,
                        ar.magnitude as u32,
                        ar.axis as u32,
                        mr.trigger_flag_starting_lock,
                        ar.flags as u32,
                        false,
                    )
                });
                let acts = action.is_some();
                let placed = Placed { model_id, matrix };
                let slot = if is_action_door(rdb, reference) {
                    out.action_doors.push(placed);
                    out.door_info.push(DoorInfo {
                        position: obj.position,
                        load_id: block_position + obj.position,
                        starting_lock: LOCK_VALUES.get((mr.trigger_flag_starting_lock >> 4) as usize).copied(),
                        action,
                        disabled: false,
                    });
                    Slot::Door(out.door_info.len() - 1)
                } else {
                    out.exit_doors.extend(static_doors(&doors_of(model_id), block_index, 0, &matrix));
                    out.placements.push(placed);
                    out.placement_info.push(ObjectInfo { position: obj.position, action });
                    Slot::Placement(out.placement_info.len() - 1)
                };
                if acts {
                    links.entry(pos).or_insert((ar.next_object_offset as i64, ar.previous_object_offset, Some(slot)));
                }
            }
            RDB_RESOURCE_FLAT => {
                let fr = &obj.resources.flat_resource;
                let action = (fr.action > 0).then(|| {
                    build_action(
                        "FLT",
                        fr.sound_index as u32,
                        0,
                        fr.magnitude as u32,
                        fr.magnitude as u32,
                        fr.flags as u32,
                        fr.action as u32,
                        true,
                    )
                });
                let acts = action.is_some();
                let slot = if fr.texture_archive == EDITOR_FLATS_ARCHIVE {
                    if fr.texture_record == START_MARKER_RECORD && out.start_marker.is_none() {
                        out.start_marker = Some(scaled);
                        start_position = Some(fr);
                    } else if fr.texture_record == ENTER_MARKER_RECORD && out.enter_marker.is_none() {
                        out.enter_marker = Some(scaled);
                    }
                    // Every editor marker is a chain link, acting or not.
                    links.entry(pos).or_insert((fr.next_object_offset as i64, -1, acts.then_some(Slot::Marker)));
                    None
                } else if fr.texture_archive == FIXED_TREASURE_FLATS_ARCHIVE {
                    Some(Slot::Marker)
                } else {
                    out.flats.push(Flat { archive: fr.texture_archive, record: fr.texture_record, pos: scaled });
                    out.flat_info.push(ObjectInfo { position: obj.position, action });
                    Some(Slot::Flat(out.flat_info.len() - 1))
                };
                if let (Some(slot), true) = (slot, acts) {
                    links.entry(pos).or_insert((fr.next_object_offset as i64, -1, Some(slot)));
                }
            }
            RDB_RESOURCE_LIGHT => {
                out.lights.push(Light::lantern(scaled, obj.resources.light_resource.radius as f64 * GLOBAL_SCALE * 3.0))
            }
            _ => {}
        }
    }
    for (next_key, prev_key, slot) in links.values() {
        let action = match slot {
            Some(Slot::Placement(i)) => out.placement_info[*i].action.as_mut(),
            Some(Slot::Door(i)) => out.door_info[*i].action.as_mut(),
            Some(Slot::Flat(i)) => out.flat_info[*i].action.as_mut(),
            Some(Slot::Marker) | None => None,
        };
        let Some(action) = action else { continue };
        if links.contains_key(next_key) {
            action.next_object = *next_key;
        }
        if links.contains_key(prev_key) {
            action.previous_object = *prev_key;
        }
    }
    // The first start marker's own record: sound index is the water's height, magnitude the castle flag.
    if let Some(fr) = start_position {
        if fr.sound_index != 0 {
            out.water_level = -8 * fr.sound_index as i32;
        }
        out.castle_block = fr.magnitude != 0;
    }
    out
}
