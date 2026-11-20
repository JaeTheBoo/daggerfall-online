//! The rooms behind the glass against the JS's (conformance/assets/windowrooms.mjs): the colour table, the patterns,
//! the thresholds and every law over a sweep of window seeds. Skips without the fixture.

use dfo_scene::makers::window_rooms::*;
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
fn window_rooms_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/windowrooms.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("windowrooms: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let table: Vec<u8> = room_color_table().into_iter().flatten().collect();
    assert_eq!(json!(fnv(&table)), fx["colors"]);
    let patterns: Vec<Value> = ROOM_STYLES.iter().map(|s| json!([s.name, s.pattern])).collect();
    assert_eq!(json!(patterns), fx["patterns"]);
    assert_eq!(json!(ROOM_LIT_K), fx["litK"]);
    assert_eq!(json!(ROOM_CURTAIN_K), fx["curtainK"]);
    for w in fx["seeds"].as_array().unwrap() {
        let a: Vec<i32> = (0..6).map(|i| w[i].as_i64().unwrap() as i32).collect();
        let h = room_seed_bits(a[0], a[1], a[2], a[3], a[4], a[5]);
        let c = curtain_bits_of(h);
        let got = json!([
            a[0],
            a[1],
            a[2],
            a[3],
            a[4],
            a[5],
            h,
            room_lit_at(h),
            c,
            room_curtained(c),
            curtain_edges(c).map(|e| e.to_string()),
            room_rug_at(h)
        ]);
        assert_eq!(&got, w);
    }
    for w in fx["picks"].as_array().unwrap() {
        let s = w[0].as_f64().unwrap();
        assert_eq!(json!([w[0], room_style_of(s), room_piece_of(s), room_fabric_of(s)]), *w);
    }
}
