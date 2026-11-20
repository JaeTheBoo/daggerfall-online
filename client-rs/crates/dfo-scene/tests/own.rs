//! The port's own blocks past the Bay (`dfo_scene::own`) against the JS: conformance/assets/placesown.mjs bakes them
//! (own.json + own.bin) and records, per block, layoutRmbBlock's digest; per model, its arrays' hashes.

use std::path::PathBuf;

use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::MapsFile;
use dfo_scene::build::{all_locations, read_arena2};
use dfo_scene::climate::{self, Season};
use dfo_scene::own::OwnBake;
use dfo_scene::places::{place_at, PlacesBake, Templates};
use dfo_scene::rmb::layout_rmb_block;
use serde_json::Value;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

/// ARENA2, the fixture and the bake, or None (the test skips, as every ARENA2 test here).
fn inputs() -> Option<(PathBuf, Value, OwnBake)> {
    let arena2 = dfo_assets::arena2_path()?;
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/placesown.json");
    let fx = serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON");
    let bake = OwnBake::load_default().ok()?;
    Some((arena2, fx, bake))
}

#[test]
fn own_blocks_and_models_match_the_js() {
    let Some((_, fx, bake)) = inputs() else {
        eprintln!("own: no ARENA2, fixture or bake, skipped");
        return;
    };
    let want = fx["blocks"].as_object().unwrap();
    assert!(want.len() > 100, "fixture covers {} own blocks", want.len());
    assert_eq!(bake.blocks.len(), want.len());
    let mut bad = Vec::new();
    for (name, w) in want {
        let rmb = &bake.blocks[name];
        let nature = climate::nature_archive(w["nature"].as_i64().unwrap() as i32, Season::Summer) as u16;
        let l = layout_rmb_block(rmb, nature);
        let models: Vec<String> =
            l.models.iter().map(|p| format!("{{\"id\":{},\"m\":\"{}\"}}", p.model_id, f32s(&p.matrix))).collect();
        let flats: Vec<String> = l
            .flats
            .iter()
            .map(|f| {
                let p = [f.pos[0] as f32, f.pos[1] as f32, f.pos[2] as f32];
                format!("{{\"key\":\"{}_{}\",\"p\":\"{}\"}}", f.archive, f.record, f32s(&p))
            })
            .collect();
        let tiles: Vec<String> = l
            .ground
            .iter()
            .flatten()
            .map(|t| format!("[{},{},{}]", t.record, u8::from(t.rotated), u8::from(t.flipped)))
            .collect();
        let s = format!("[[{}],[{}],[{}]]", models.join(","), flats.join(","), tiles.join(","));
        if l.models.len() as u64 != w["models"].as_u64().unwrap() || fnv(s.as_bytes()) != w["hash"].as_str().unwrap() {
            bad.push(name.clone());
        }
    }
    assert!(bad.is_empty(), "{} own blocks differ from the JS: {:?}", bad.len(), &bad[..bad.len().min(20)]);

    // Every model's arrays, read back from own.bin, are the JS's.
    let want = fx["models"].as_object().unwrap();
    assert_eq!(bake.models.len(), want.len());
    for (id, w) in want {
        let m = &bake.models[&id.parse::<u32>().unwrap()];
        assert_eq!(f32s(&m.positions), w["positions"].as_str().unwrap(), "model {id} positions");
        assert_eq!(f32s(&m.normals), w["normals"].as_str().unwrap(), "model {id} normals");
        assert_eq!(f32s(&m.uvs), w["uvs"].as_str().unwrap(), "model {id} uvs");
        let idx: Vec<u8> = m.indices.iter().flat_map(|x| x.to_le_bytes()).collect();
        assert_eq!(fnv(&idx), w["indices"].as_str().unwrap(), "model {id} indices");
        let draws: Vec<Value> = m
            .draws
            .iter()
            .map(|d| serde_json::json!([d.archive, d.record, d.start_index, d.index_count / 3]))
            .collect();
        assert_eq!(Value::Array(draws), w["subMeshes"], "model {id} draws");
        assert_eq!(bake.climate_free.contains(&id.parse().unwrap()), w["climateFree"].as_bool().unwrap());
    }
    // every picture a model wears is in ARENA2 or the bake (placesown.mjs bakes the painted ones)
    assert_eq!(bake.textures.len() as u64, fx["counts"]["textures"].as_u64().unwrap());
}

#[test]
fn the_rust_grid_names_the_js_blocks_and_lays_them() {
    let Some((arena2, fx, bake)) = inputs() else {
        eprintln!("own: no ARENA2, fixture or bake, skipped");
        return;
    };
    let Ok(places) = PlacesBake::load_default() else {
        eprintln!("own: no places bake, skipped");
        return;
    };
    let (maps_b, climate_b, politic_b) = (
        read_arena2(&arena2, "MAPS.BSA").unwrap(),
        read_arena2(&arena2, "CLIMATE.PAK").unwrap(),
        read_arena2(&arena2, "POLITIC.PAK").unwrap(),
    );
    let maps = MapsFile::new(&maps_b, &climate_b, &politic_b).unwrap();
    let blocks_b = read_arena2(&arena2, "BLOCKS.BSA").unwrap();
    let blocks = BlocksFile::new(&blocks_b).unwrap();
    let templates = Templates::new(&all_locations(&maps));
    let want = fx["places"].as_array().unwrap();
    assert_eq!(want.len(), bake.places.len());
    for (w, p) in want.iter().zip(&bake.places) {
        let (px, py) = (p.px, p.py);
        let names = serde_json::to_string(&p.block_names).unwrap();
        assert_eq!(fnv(names.as_bytes()), w["names"].as_str().unwrap(), "{px},{py}: the bake's names");
        let (_, grid) = place_at(&places, &templates, &blocks, px, py).expect("a place stands there");
        assert_eq!((grid.width, grid.height), (p.width, p.height), "{px},{py}");
        assert_eq!(grid.block_names, p.block_names, "{px},{py}: the Rust grid names the JS's blocks");
        // every own block the grid names is in the bake, so the place is laid whole
        for n in &grid.block_names {
            assert!(bake.blocks.contains_key(n) || !blocks.check_name(n).is_empty(), "{px},{py}: {n} lays nothing");
        }
        let built = dfo_scene::build::lay_grid_with(&arena2, &blocks, &grid, Some(&bake)).unwrap();
        assert!(!built.scene.meshes.is_empty(), "{px},{py}: nothing laid");
    }
}
