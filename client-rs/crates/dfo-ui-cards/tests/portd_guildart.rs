//! dfo_ui_cards::guild_art against src/world/guildFurnitureArt.js (conformance/portd-world/guildart.mjs): the
//! materials' sizes and pixel hashes, texel for texel.

use dfo_ui_cards::guild_art::{guild_material_art, GUILD_ART_ARCHIVE, GUILD_ART_SIZE, GUILD_BANNER_W, GUILD_SHIELD_PX};
use serde_json::Value;

fn fnv(b: &[u8]) -> String {
    let h = b.iter().fold(0x811c9dc5u32, |h, &x| (h ^ x as u32).wrapping_mul(0x01000193));
    format!("{h:08x}")
}

#[test]
fn materials_match_js() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/portd-world/guildart.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        panic!("{path} missing: run node conformance/run-all.mjs portd-world");
    };
    let js: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(js["archive"], GUILD_ART_ARCHIVE);
    assert_eq!(js["sizes"], serde_json::json!([GUILD_ART_SIZE, GUILD_BANNER_W, GUILD_SHIELD_PX]));
    let ours: Vec<Value> = guild_material_art()
        .into_iter()
        .map(|(r, p)| serde_json::json!([r, p.width, p.height, fnv(&p.rgba)]))
        .collect();
    assert_eq!(Value::Array(ours), js["materials"]);
}
