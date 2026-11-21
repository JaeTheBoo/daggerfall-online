//! The UI pack's index matches the JS (conformance/assets/drawsys.mjs `pack`): the GrimoireUI listing indexed by IMG,
//! CIF/RCI record, colour texture and font. Skips when the fixture is missing.
use dfo_ui::ui_pack::{self, pack_index};
use serde_json::Value;
use std::collections::HashMap;

fn map(v: &Value) -> HashMap<String, String> {
    v.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect()
}

#[test]
fn pack_index_matches_js() {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/drawsys.json");
    let Ok(text) = std::fs::read_to_string(p) else { return };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let pack = &fx["pack"];
    let files: Vec<&str> = pack["files"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    let ix = pack_index(&files);
    assert_eq!(ix.img, map(&pack["img"]));
    assert_eq!(ix.cif_rci, map(&pack["cifRci"]));
    assert_eq!(ix.colours, map(&pack["colours"]));
    assert_eq!(ix.fonts, map(&pack["fonts"]));
    let (k, v) = ix.fonts.iter().next().unwrap();
    assert_eq!(ix.font_path(k.trim_end_matches(".FNT")), Some(v.as_str()));
    let (k, v) = ix.img.iter().next().unwrap();
    assert_eq!(ix.img_path(&k.to_lowercase()), Some(v.as_str()));
}

#[test]
fn the_pack_is_worn_only_over_classic() {
    assert_eq!(ui_pack::active_ui_pack("classic", None, false, Some("grimoire")), Some("grimoire"));
    assert_eq!(ui_pack::active_ui_pack("enhanced", None, false, Some("grimoire")), None);
    assert_eq!(ui_pack::active_ui_pack("classic", None, true, Some("grimoire")), None);
    assert_eq!(ui_pack::active_ui_pack("classic", Some("grimoire"), true, None), Some("grimoire"));
    assert_eq!(ui_pack::active_ui_pack("classic", Some("typo"), false, Some("grimoire")), Some("grimoire"));
    assert!(!ui_pack::ui_pack_choice_ok("typo"));
}
