//! The LeFay monument's pictures against the JS's painter (conformance/assets/lefay.mjs): each monument's records,
//! sizes and pixel hashes, its plaque's words read back from the fixture. Skips without the fixture.

use dfo_scene::lefay::{lefay_art, lefay_plaque_art};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

#[test]
fn the_monument_pictures_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/lefay.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("lefay: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    for m in fx["monuments"].as_array().unwrap() {
        let lines: Vec<&str> = m["lines"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
        let art = lefay_art(m["plaque"].as_u64().unwrap() as u32, &lines);
        let got: Vec<Value> = art.iter().map(|(r, i)| json!([r, i.width, i.height, fnv(&i.rgba)])).collect();
        assert_eq!(Value::from(got), m["art"], "{lines:?}");
    }
    let odd = ["x-Ray 1950", "TWO  LINES", "A", "B", "LONGER LINE THAN THE PLAQUE CAN HOLD"];
    assert_eq!(Value::from(fnv(&lefay_plaque_art(&odd, 7).rgba)), fx["odd"]);
}
