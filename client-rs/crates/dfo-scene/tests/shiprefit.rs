//! The ship refit (`dfo_scene::ship_refit`) against conformance/assets/shiprefit.mjs: every storey's and open deck's
//! records, field for field; and the refit laid on a ship's own block from BLOCKS.BSA.

mod sdcommon;

use dfo_assets::blocks::{BlocksFile, RmbBlock3dObjectRecord, RmbBlockFlatObjectRecord};
use dfo_scene::build::read_arena2;
use dfo_scene::ship_refit::{refit_deck_records, refit_records, refit_ship_block, ships};
use sdcommon::{fixture, same};
use serde_json::{json, Value};

fn m3(r: &RmbBlock3dObjectRecord) -> Value {
    json!([
        r.model_id_num,
        r.model_id,
        r.object_type,
        r.x_pos,
        r.y_pos,
        r.z_pos,
        r.x_rotation,
        r.y_rotation,
        r.z_rotation
    ])
}

fn fl(r: &RmbBlockFlatObjectRecord) -> Value {
    json!([r.texture_archive, r.texture_record, r.x_pos, r.y_pos, r.z_pos, r.faction_id, r.flags])
}

#[test]
fn refit_matches_js() {
    let Some(want) = fixture("shiprefit") else { return };
    let got: Vec<Value> = ships()
        .iter()
        .map(|ship| {
            let storeys: Vec<Value> = ship
                .storeys
                .iter()
                .map(|s| {
                    let (models, flats) = refit_records(s).unwrap();
                    json!([s.name, models.iter().map(m3).collect::<Vec<_>>(), flats.iter().map(fl).collect::<Vec<_>>()])
                })
                .collect();
            json!({
                "key": ship.key, "block": ship.block, "index": ship.index, "record": ship.record, "start": ship.deck.start,
                "storeys": storeys,
                "deck": refit_deck_records(&ship.deck).unwrap().iter().map(m3).collect::<Vec<_>>(),
            })
        })
        .collect();
    same("refit", &json!(got), &want);
}

#[test]
fn refit_lays_on_the_ships_own_blocks() {
    let Some(arena2) = dfo_assets::arena2_path() else { return };
    let Ok(bytes) = read_arena2(&arena2, "BLOCKS.BSA") else { return };
    let blocks = BlocksFile::new(&bytes).unwrap();
    for ship in ships() {
        assert_eq!(blocks.block_name(ship.index), Some(ship.block));
        let block = blocks.block(ship.index).unwrap();
        let rmb = block.rmb_block.as_ref().unwrap();
        let out = refit_ship_block(ship.block, rmb, ship).unwrap();
        let (a, b) = (&rmb.sub_records[ship.record], &out.sub_records[ship.record]);
        let added: usize = ship.storeys.iter().map(|s| s.models.len()).sum();
        assert_eq!(b.interior.block3d_object_records.len(), a.interior.block3d_object_records.len() + added);
        assert_eq!(
            b.exterior.block3d_object_records.len(),
            a.exterior.block3d_object_records.len() + ship.deck.models.len()
        );
        assert!(refit_ship_block("SHIPAA99.RMB", rmb, ship).is_none());
    }
}
