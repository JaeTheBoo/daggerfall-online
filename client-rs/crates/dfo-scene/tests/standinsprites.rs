//! The drawn stand-in sprites against the JS's painter (conformance/assets/standinsprites.mjs): each sprite's name,
//! size and pixel hash, in the table's order. Skips without the fixture.

use dfo_scene::townstand::sprites::{stand_in_sprite, STAND_IN_SPRITE_NAMES};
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
fn the_sprites_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/standinsprites.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("standinsprites: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let rows = fx["sprites"].as_array().unwrap();
    assert_eq!(rows.len(), STAND_IN_SPRITE_NAMES.len());
    for (row, name) in rows.iter().zip(STAND_IN_SPRITE_NAMES) {
        let pic = stand_in_sprite(name).expect(name);
        assert_eq!(json!([name, pic.width, pic.height, fnv(&pic.rgba)]), *row, "{name}");
    }
    assert!(stand_in_sprite("nothing").is_none());
}
