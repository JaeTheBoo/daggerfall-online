//! The land layer (`dfo_terrain::land`) against conformance/portb-terrain/land.mjs over a made document: each row's
//! problems, the drops, the stamp and the edits a pixel reads.

use dfo_terrain::land::*;
use serde_json::{json, Value};
use std::path::PathBuf;

#[test]
fn the_layer_is_the_js_layer() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/portb-terrain/land.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("skip: {} missing (node conformance/portb-terrain.fixture.mjs)", p.display());
        return;
    };
    let want: Value = serde_json::from_str(&text).unwrap();
    let edits = want["edits"].as_array().unwrap();
    let problems: Vec<Vec<&str>> = edits.iter().map(land_row_problems).collect();
    assert_eq!(json!(problems), want["problems"]);
    let l = land_layer_of(&json!({ "version": 1, "edits": edits }));
    assert_eq!(json!(l.dropped), want["dropped"]);
    assert_eq!(json!(l.size()), want["size"]);
    assert_eq!(json!(l.stamp), want["stamp"]);
    let at: Vec<Value> = [(10, 10), (11, 10), (12, 10), (2000, -38), (-3000, 2500)]
        .iter()
        .map(|&(x, y)| json!([l.height_at(x, y), l.climate_at(x, y)]))
        .collect();
    assert_eq!(json!(at), want["at"]);
    let bay: Vec<[i32; 2]> = l.bay_pixels().iter().map(|&(x, y, _)| [x, y]).collect();
    assert_eq!(json!(bay), want["bay"]);
}
