//! The capitals' castles (`dfo_scene::castles`) against conformance/assets/castles.mjs: each capital's castle blocks,
//! the port copies, and each copy of a Bay palace block object by object. Skips without ARENA2 or the fixture.

mod sdcommon;

use dfo_assets::blocks::{BlocksFile, RdbObject};
use dfo_scene::build::read_arena2;
use dfo_scene::castles::*;
use sdcommon::{fixture, fnv, same};
use serde_json::{json, Value};

fn row(o: &RdbObject) -> Value {
    let f = &o.resources.flat_resource;
    // the readers give every object a flat resource; only a flat's is filled
    let flat = json!([
        f.texture_archive,
        f.texture_record,
        f.texture_bitfield,
        f.faction_or_mobile_id,
        f.magnitude,
        f.sound_index
    ]);
    json!([o.position, o.object_type, flat])
}

#[test]
fn castles_match_js() {
    let Some(want) = fixture("castles") else { return };
    let Some(arena2) = dfo_assets::arena2_path() else { return };
    same("npc", &json!(NPC_FLAT_ARCHIVES), &want["npc"]);
    same("nature", &json!([NATURE_ARCHIVE_MIN, NATURE_ARCHIVE_MAX]), &want["nature"]);
    let castles: Vec<Value> = (0..8)
        .map(|k| {
            capital_castle_blocks(k).map_or(Value::Null, |bs| {
                json!(bs.iter().map(|b| json!([b.block_name, b.x, b.z, b.is_starting_block])).collect::<Vec<_>>())
            })
        })
        .collect();
    same("castles", &json!(castles), &want["castles"]);
    let bytes = read_arena2(&arena2, "BLOCKS.BSA").unwrap();
    let blocks = BlocksFile::new(&bytes).unwrap();
    let copies: Vec<Value> = castle_blocks()
        .iter()
        .map(|c| {
            let copy = castle_block_of(&blocks.block_by_name(c.from).unwrap(), c).unwrap();
            let objs: Vec<Value> = copy
                .rdb_block
                .as_ref()
                .unwrap()
                .object_root_list
                .iter()
                .map(|g| g.rdb_objects.as_ref().map_or(Value::Null, |os| json!(os.iter().map(row).collect::<Vec<_>>())))
                .collect();
            let n: usize = objs.iter().filter_map(|g| g.as_array()).map(|a| a.len()).sum();
            json!([
                c.name,
                c.from,
                c.index,
                copy.name,
                copy.index,
                n,
                fnv(serde_json::to_string(&objs).unwrap().as_bytes())
            ])
        })
        .collect();
    same("copies", &json!(copies), &want["copies"]);
}

#[test]
fn every_open_side_is_closed_once() {
    let bs = capital_castle_blocks(1).unwrap();
    let mut seen = std::collections::HashSet::new();
    assert!(bs.iter().all(|b| seen.insert((b.x, b.z))));
    assert!(bs[0].is_starting_block && bs.iter().filter(|b| b.is_starting_block).count() == 1);
}
