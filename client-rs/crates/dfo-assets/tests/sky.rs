//! Every SKY##.DAT reads the same palettes, pixels and RGBA as src/formats/skyFile.js (conformance/assets/sky.mjs).
mod common;
use dfo_assets::sky::SkyFile;

#[test]
fn every_sky_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("sky") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let files = fx["files"].as_object().unwrap();
    assert_eq!(files.len(), 32);
    for (name, want) in files {
        let bytes = common::read_arena2(&arena2, name);
        let f = SkyFile::load(&bytes, name).unwrap();
        assert_eq!(f.record_count() as u64, want["recordCount"].as_u64().unwrap());
        assert_eq!(f.frame_count(1) as i64, want["frameCount"].as_i64().unwrap());
        for (i, h) in want["palettes"].as_array().unwrap().iter().enumerate() {
            assert_eq!(common::fnv(f.palette(i as i32).unwrap().buffer()), h.as_str().unwrap(), "{name} palette {i}");
        }
        for (i, h) in want["bitmaps"].as_array().unwrap().iter().enumerate() {
            assert_eq!(common::fnv(f.bitmap(i as i32 / 32, i as i32 % 32)), h.as_str().unwrap(), "{name} bitmap {i}");
        }
        for ((r, i), h) in [(0, 0), (1, 0), (0, 17), (1, 31)].into_iter().zip(want["colors"].as_array().unwrap()) {
            assert_eq!(common::fnv(&f.color32(r, i).unwrap()), h.as_str().unwrap(), "{name} color32 {r}/{i}");
        }
    }
    for (name, want) in fx["gate"].as_object().unwrap() {
        assert_eq!(SkyFile::load(&[], name).is_some(), want.as_bool().unwrap(), "gate {name}");
    }
    let names: Vec<String> = [0, 7, 31].into_iter().map(SkyFile::index_to_file_name).collect();
    assert_eq!(serde_json::to_value(names).unwrap(), fx["indexToFileName"]);
}
