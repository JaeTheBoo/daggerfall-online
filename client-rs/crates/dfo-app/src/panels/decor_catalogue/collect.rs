//! decorCatalogue.js collectDecor and addDecorNature: each piece Daggerfall places, by its catalogue key, with how
//! many times it is placed and the best place it was found.

use std::collections::BTreeMap;

use dfo_assets::blocks::{DfBlock, RDB_RESOURCE_FLAT, RDB_RESOURCE_MODEL};
use dfo_tail::decor::catalogue::{decor_from, is_dungeon_furnishing, is_street_piece, LADDER_MODEL_ID};
use dfo_tail::decor::doorways::{DOOR_MODEL_BASE_ID, DOOR_MODEL_COUNT};
use serde_json::json;

/// world/interior/interiorLayout.js PROP_MODEL_TYPE.
const PROP_MODEL_TYPE: u8 = 3;
/// world/rmbFlats.js EDITOR_FLATS_ARCHIVE.
const EDITOR_FLATS_ARCHIVE: u16 = 199;
/// formats/mapsFile.js CLIMATE_NATURE's archives, sorted (decorCatalogue.js DECOR_NATURE_BASES).
pub const DECOR_NATURE_BASES: [i64; 8] = [500, 501, 502, 503, 504, 506, 508, 510];
/// rdbLayout.js RED_BRICK_DOOR_MODEL_ID: a DOR tag that is no door.
const RED_BRICK_DOOR_MODEL_ID: u32 = 72100;
const DECOR_NATURE_RECORDS: i64 = 31;

/// One collected piece (`{ model, flat, count, person?, from, nature? }`).
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub model: Option<i64>,
    pub flat: Option<[i64; 2]>,
    pub count: u32,
    pub person: bool,
    pub from: &'static str,
    pub nature: Option<i64>,
}

/// collectDecor's Map, by catalogue key.
pub type Collected = BTreeMap<String, Piece>;

fn key_of(model: Option<i64>, flat: Option<[i64; 2]>) -> String {
    match (model, flat) {
        (Some(m), _) => format!("m{m}"),
        (None, Some([a, r])) => format!("f{a}.{r}"),
        _ => String::new(),
    }
}

fn add(out: &mut Collected, model: Option<i64>, flat: Option<[i64; 2]>, person: bool, from: &'static str) {
    let key = key_of(model, flat);
    let rank = |f: &str| decor_from(f).unwrap_or(0.0);
    match out.get_mut(&key) {
        None => {
            out.insert(key, Piece { model, flat, count: 1, person, from, nature: None });
        }
        // a piece is read as its best place found it, every placement counted
        Some(had) if rank(from) < rank(had.from) => {
            *had = Piece { model, flat, count: had.count + 1, person, from, nature: None };
        }
        Some(had) => had.count += 1,
    }
}

fn is_npc_flat(a: u16) -> bool {
    dfo_scene::castles::is_npc_flat(a)
}

/// `collectDecor(dfBlocks, into)`: every room's props, doors, flats and people, each town street's pieces, and each
/// dungeon's furnishings.
pub fn collect_decor(blocks: impl IntoIterator<Item = DfBlock>, mut out: Collected) -> Collected {
    let flat_ok = |a: u16| a != EDITOR_FLATS_ARCHIVE;
    for b in blocks {
        if let Some(rmb) = &b.rmb_block {
            for sub in &rmb.sub_records {
                let i = &sub.interior;
                for m in &i.block3d_object_records {
                    let id = i64::from(m.model_id_num);
                    if m.object_type != PROP_MODEL_TYPE || id <= 0 || id as f64 == LADDER_MODEL_ID {
                        continue;
                    }
                    add(&mut out, Some(id), None, false, "room");
                }
                for d in &i.block_door_records {
                    let id = DOOR_MODEL_BASE_ID as i64 + i64::from(d.door_model_index) % DOOR_MODEL_COUNT as i64;
                    add(&mut out, Some(id), None, false, "room");
                }
                for f in i.block_flat_object_records.iter().filter(|f| flat_ok(f.texture_archive)) {
                    let flat = [i64::from(f.texture_archive), i64::from(f.texture_record)];
                    add(&mut out, None, Some(flat), false, "room");
                }
                for f in i.block_people_records.iter().filter(|f| flat_ok(f.texture_archive)) {
                    let flat = [i64::from(f.texture_archive), i64::from(f.texture_record)];
                    add(&mut out, None, Some(flat), true, "room");
                }
            }
            for m in &rmb.misc3d_object_records {
                if is_street_piece(Some(&json!(m.model_id_num))) {
                    add(&mut out, Some(i64::from(m.model_id_num)), None, false, "street");
                }
            }
            let outside = rmb.sub_records.iter().flat_map(|s| s.exterior.block_flat_object_records.iter());
            for f in rmb.misc_flat_object_records.iter().chain(outside) {
                let a = f.texture_archive;
                if !flat_ok(a) || dfo_scene::castles::is_nature_archive(a) {
                    continue;
                }
                let flat = [i64::from(a), i64::from(f.texture_record)];
                add(&mut out, None, Some(flat), is_npc_flat(a), "street");
            }
        }
        if let Some(rdb) = &b.rdb_block {
            for obj in rdb.object_root_list.iter().filter_map(|g| g.rdb_objects.as_ref()).flatten() {
                if obj.object_type == RDB_RESOURCE_MODEL {
                    let mr = &obj.resources.model_resource;
                    let r = usize::from(mr.model_index);
                    let Some(rf) = rdb.model_reference_list.get(r) else { continue };
                    let id = i64::from(rf.model_id_num);
                    let acts = mr.action_resource.flags != 0;
                    // rdbLayout.js isActionDoor
                    let door = rf.model_id_num != RED_BRICK_DOOR_MODEL_ID
                        && matches!(rf.description.as_str(), "DOR" | "DDR" | "NEW" | "CAV");
                    if !is_dungeon_furnishing(Some(&json!(id))) || acts || door {
                        continue;
                    }
                    add(&mut out, Some(id), None, false, "dungeon");
                } else if obj.object_type == RDB_RESOURCE_FLAT {
                    let fr = &obj.resources.flat_resource;
                    let a = fr.texture_archive;
                    if !flat_ok(a) || fr.action > 0 || dfo_scene::castles::is_nature_archive(a) {
                        continue;
                    }
                    let flat = [i64::from(a), i64::from(fr.texture_record)];
                    add(&mut out, None, Some(flat), is_npc_flat(a), "dungeon");
                }
            }
        }
    }
    out
}

/// `addDecorNature(into)`: each climate's nature set, records 1 to 31; a key already held stays its holder's.
pub fn add_decor_nature(into: &mut Collected) {
    for base in DECOR_NATURE_BASES {
        for r in 1..=DECOR_NATURE_RECORDS {
            let flat = Some([base, r]);
            into.entry(key_of(None, flat)).or_insert(Piece {
                model: None,
                flat,
                count: 0,
                person: false,
                from: "nature",
                nature: Some(base),
            });
        }
    }
}
