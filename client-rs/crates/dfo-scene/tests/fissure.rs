//! A brass fissure's pictures (dfo_scene::fissure) against src/world/fissureArt.js (conformance/assets/fissure.mjs), texel for
//! texel. Skips without the fixture.

mod sdcommon;

use dfo_scene::fissure::{fissure_art, FISSURE_ARCHIVE};
use dfo_scene::makers::paint::Picture;
use sdcommon::{fixture, picture, same};
use serde_json::json;

fn pic(p: &Picture) -> serde_json::Value {
    picture(p.width as usize, p.height as usize, &p.rgba)
}

#[test]
fn fissure_art_matches_the_js() {
    let Some(fx) = fixture("fissure") else { return };
    let art: Vec<_> = fissure_art().iter().map(|(rec, a)| json!([rec, pic(&a.albedo), pic(&a.emission)])).collect();
    same("fissure", &json!({ "archive": FISSURE_ARCHIVE, "art": art }), &fx);
}
