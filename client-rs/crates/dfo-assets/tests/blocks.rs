//! Every block in BLOCKS.BSA decodes to the same DFBlock as src/formats/blocksFile.js (conformance/assets/blocks.mjs):
//! same subrecord counts, same canonical JSON, and a refused block is refused by both.
mod canon;
mod common;
use dfo_assets::blocks::{
    block_auto_map, BlocksFile, DfBlock, RDB_RESOURCE_FLAT, RDB_RESOURCE_LIGHT, RDB_RESOURCE_MODEL,
};
use serde_json::{json, Value};

fn counts(b: &DfBlock) -> Value {
    if let Some(rmb) = &b.rmb_block {
        let mut c = json!({
            "subRecords": rmb.sub_records.len(),
            "misc3d": rmb.misc3d_object_records.len(),
            "miscFlat": rmb.misc_flat_object_records.len(),
        });
        for (side, pick) in [("exterior", 0), ("interior", 1)] {
            let data =
                |s: &dfo_assets::blocks::RmbSubRecord| if pick == 0 { s.exterior.clone() } else { s.interior.clone() };
            let sum = |f: &dyn Fn(&dfo_assets::blocks::RmbBlockData) -> usize| {
                rmb.sub_records.iter().map(|s| f(&data(s))).sum::<usize>()
            };
            c[format!("{side}.block3dObjectRecords")] = sum(&|d| d.block3d_object_records.len()).into();
            c[format!("{side}.blockFlatObjectRecords")] = sum(&|d| d.block_flat_object_records.len()).into();
            c[format!("{side}.blockSection3Records")] = sum(&|d| d.block_section3_records.len()).into();
            c[format!("{side}.blockPeopleRecords")] = sum(&|d| d.block_people_records.len()).into();
            c[format!("{side}.blockDoorRecords")] = sum(&|d| d.block_door_records.len()).into();
        }
        return c;
    }
    if let Some(rdb) = &b.rdb_block {
        let objects: Vec<_> = rdb.object_root_list.iter().flat_map(|r| r.rdb_objects.iter().flatten()).collect();
        let of = |t: u8| objects.iter().filter(|o| o.object_type == t).count();
        return json!({
            "modelReferences": rdb.model_reference_list.iter().filter(|m| m.model_id_num != 0).count(),
            "unknownObjects": rdb.unknown_object_list.len(),
            "objectRoots": rdb.object_root_list.len(),
            "objects": objects.len(),
            "models": of(RDB_RESOURCE_MODEL),
            "lights": of(RDB_RESOURCE_LIGHT),
            "flats": of(RDB_RESOURCE_FLAT),
        });
    }
    json!({ "rdiBytes": b.rdi_block.as_ref().unwrap().data.len() })
}

#[test]
fn every_block_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("blocks") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let bytes = common::read_arena2(&arena2, "BLOCKS.BSA");
    let f = BlocksFile::new(&bytes).unwrap();
    let want = fx["blocks"].as_array().unwrap();
    assert_eq!(f.count(), want.len());
    let mut failures = Vec::new();
    for (i, w) in want.iter().enumerate() {
        let name = f.block_name(i).unwrap();
        assert_eq!(name, w["name"].as_str().unwrap());
        assert_eq!(f.block_type(i) as u64, w["type"].as_u64().unwrap(), "{name}");
        assert_eq!(BlocksFile::rdb_type(name) as u64, w["rdbType"].as_u64().unwrap(), "{name}");
        assert_eq!(f.block_index(name).map_or(-1, |x| x as i64), w["index"].as_i64().unwrap(), "{name}");
        match (f.block(i), w["ok"].as_bool().unwrap()) {
            (Ok(b), true) => {
                if counts(&b) != w["counts"] {
                    failures.push(format!("{name}: counts {} != {}", counts(&b), w["counts"]));
                } else if canon::canon_hash(&b) != w["hash"].as_str().unwrap() {
                    failures.push(format!("{name}: hash differs"));
                }
            }
            (Err(_), false) => {}
            (Ok(_), false) => failures.push(format!("{name}: JS refused, Rust decoded")),
            (Err(e), true) => failures.push(format!("{name}: Rust refused: {e}")),
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} blocks differ:\n{}",
        failures.len(),
        want.len(),
        failures[..failures.len().min(20)].join("\n")
    );
    for (name, alt) in fx["checkName"].as_object().unwrap() {
        assert_eq!(f.check_name(name), alt.as_str().unwrap(), "{name}");
    }
}

#[test]
fn automap_drops_ground_flats() {
    let Some((arena2, _)) = common::fixture("blocks") else { return };
    let bytes = common::read_arena2(&arena2, "BLOCKS.BSA");
    let f = BlocksFile::new(&bytes).unwrap();
    let b = (0..f.count())
        .filter_map(|i| f.block(i).ok())
        .find(|b| b.rmb_block.as_ref().is_some_and(|r| r.fld_header.auto_map_data.contains(&0xfb)))
        .unwrap();
    let raw = block_auto_map(&b, false).unwrap();
    let dropped = block_auto_map(&b, true).unwrap();
    assert_eq!(raw.len(), 64 * 64);
    assert!(!dropped.contains(&0xfb));
    assert!(raw.iter().zip(&dropped).all(|(r, d)| r == d || (*r == 0xfb && *d == 0)));
}
