//! The Aurum coffer's pictures against the JS's (conformance/assets/cofferart.mjs), texel for texel. Skips without the
//! fixture.

use dfo_scene::makers::coffer_art::{coffer_art, AURUM_COFFER_ARCHIVE};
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
fn coffer_pictures_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/cofferart.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("cofferart: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    assert_eq!(fx["archive"], json!(AURUM_COFFER_ARCHIVE));
    let want = fx["pictures"].as_object().unwrap();
    assert_eq!(want.len(), 2);
    for (record, w) in want {
        let pic = coffer_art(record.parse().unwrap()).expect("a record");
        assert_eq!(json!({ "width": pic.width, "height": pic.height, "data": fnv(&pic.rgba) }), *w, "{record}");
    }
    assert!(coffer_art(2).is_none());
}
