//! The guild's hall pieces (`dfo_scene::guild_furniture`) against src/world/guildFurniture.js
//! (conformance/portb-scene/guild.mjs): every piece's arrays by hash, and the brazier's light. Skips without the fixture.

mod sdcommon;

use dfo_scene::guild_furniture::{GUILD_BRAZIER_LIGHT, GUILD_FURNITURE_BUILDS};
use sdcommon::{eq, first_diff, model};
use serde_json::{json, Value};
use std::path::PathBuf;

#[test]
fn the_pieces_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/portb-scene/guild.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("no fixture portb-scene/guild.json: run `node conformance/portb-scene.fixture.mjs`; skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let got: Vec<Value> = GUILD_FURNITURE_BUILDS.iter().map(|(k, b)| json!([k, model(&b().mesh)])).collect();
    let got = json!(got);
    assert!(eq(&got, &fx["builds"]), "{}", first_diff(String::new(), &got, &fx["builds"]).unwrap_or_default());
    let l = GUILD_BRAZIER_LIGHT;
    let light = json!({"color": l.color, "range": l.range, "intensity": l.intensity});
    assert!(eq(&light, &fx["light"]));
}
