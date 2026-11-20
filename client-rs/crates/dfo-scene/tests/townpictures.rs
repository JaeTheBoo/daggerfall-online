//! The town stand-ins' own pictures against the JS's (conformance/assets/townpictures.mjs): each record's name, size
//! and pixels, hash for hash. Skips without the fixture.

use dfo_scene::makers::town_pictures::{town_picture, TOWN_PICTURE_COUNT};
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
fn town_pictures_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/townpictures.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("townpictures: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let want = fx["pictures"].as_array().expect("pictures");
    assert_eq!(want.len(), TOWN_PICTURE_COUNT as usize);
    for (record, w) in want.iter().enumerate() {
        let (name, pic) = town_picture(record as u32).expect("a record");
        let got = json!({ "name": name, "width": pic.width, "height": pic.height, "data": fnv(&pic.rgba) });
        assert_eq!(&got, w, "record {record}");
    }
    assert!(town_picture(TOWN_PICTURE_COUNT).is_none());
}

#[test]
fn every_picture_is_opaque() {
    for record in 0..TOWN_PICTURE_COUNT {
        let (_, pic) = town_picture(record).unwrap();
        assert_eq!(pic.rgba.len(), (pic.width * pic.height * 4) as usize);
        assert!(pic.rgba.chunks_exact(4).all(|px| px[3] == 255), "record {record}");
    }
}
