//! Holds `dfo_ui_frame::blood_art` to the JS sheet: builds the sheets `conformance/blood_atlas.fixture.mjs` recorded
//! and compares each cell's UV rect and the hash of its texels, and the cells a seeded pick lands on.

use dfo_ui_frame::blood_art::{build_blood_atlas, mulberry32, pick_cell, ATLAS_CELLS, ATLAS_SEED, ATLAS_SIZE};
use serde_json::Value;

fn fnv(bytes: impl Iterator<Item = u8>) -> u32 {
    bytes.fold(0x811c_9dc5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}

fn check(f: &Value, size: usize, cells: usize) {
    let a = build_blood_atlas(size, cells, ATLAS_SEED);
    assert_eq!((a.width as u64, a.height as u64), (f["width"].as_u64().unwrap(), f["height"].as_u64().unwrap()));
    let cell = size / cells;
    let mut wrong = Vec::new();
    for (i, c) in a.cells.iter().enumerate() {
        let js = &f["cells"][i];
        assert_eq!(c.kind, js["kind"].as_str().unwrap());
        let uv: Vec<f64> = ["u0", "v0", "u1", "v1"].iter().map(|k| js[k].as_f64().unwrap()).collect();
        assert_eq!(c.uv.to_vec(), uv, "cell {i}'s rect");
        let (row, col) = (i / cells, i % cells);
        let rows = (0..cell).flat_map(|py| {
            let o = ((row * cell + py) * a.width + col * cell) * 4;
            a.colors[o..o + cell * 4].iter().copied()
        });
        if u64::from(fnv(rows)) != f["hashes"][i].as_u64().unwrap() {
            wrong.push(i);
        }
    }
    assert!(wrong.is_empty(), "{size}px sheet: cells {wrong:?} differ from the JS");
    let mut rng = mulberry32(7);
    for (i, p) in f["picks"].as_array().unwrap().iter().enumerate() {
        let uv: Vec<f64> = ["u0", "v0", "u1", "v1"].iter().map(|k| p[k].as_f64().unwrap()).collect();
        assert_eq!(pick_cell(&a, "spatter", &mut rng).unwrap().to_vec(), uv, "pick {i}");
    }
}

#[test]
fn the_sheets_are_the_js_sheets() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/blood/atlas.json");
    let text = std::fs::read_to_string(path).expect("run `node conformance/blood_atlas.fixture.mjs` first");
    let f: Value = serde_json::from_str(&text).unwrap();
    check(&f["small"], 128, 4);
    check(&f["full"], ATLAS_SIZE, ATLAS_CELLS);
}
