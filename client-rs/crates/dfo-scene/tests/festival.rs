//! The Witches' Festival's pictures (`dfo_scene::festival`) against conformance/assets/festival.mjs: every painted
//! picture, size and texel hash.

mod sdcommon;

use dfo_scene::festival::{festival_painters, FESTIVAL_ARCHIVE};
use sdcommon::{fixture, picture, same};
use serde_json::{json, Value};

#[test]
fn festival_art_matches_js() {
    let Some(want) = fixture("festival") else { return };
    let art: Vec<Value> = festival_painters()
        .iter()
        .map(|(rec, paint)| {
            let img = paint();
            json!([rec, picture(img.width, img.height, &img.colors)])
        })
        .collect();
    same("festival", &json!({ "archive": FESTIVAL_ARCHIVE, "art": art }), &want);
}

#[test]
fn pictures_are_outlined_and_clear_outside() {
    let img = festival_painters()[0].1();
    // the soul cake's corner is clear, its centre opaque
    assert_eq!(&img.colors[0..4], &[0, 0, 0, 0]);
    let mid = (9 * img.width + 12) * 4;
    assert_eq!(img.colors[mid + 3], 255);
}
