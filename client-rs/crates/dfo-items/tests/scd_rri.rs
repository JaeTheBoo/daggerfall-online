//! Roleplay & Realism: Items' sprite table against the JS's (conformance/assets/scd.mjs `rri`). Skips without the
//! fixture.

use dfo_items::rri_sprites::{rri_sprite, RRI_SPRITES};
use serde_json::Value;

#[test]
fn the_sprite_table_matches_the_js() {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/scd.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("scd: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let rows = fx["rri"].as_array().unwrap();
    assert_eq!(rows.len(), RRI_SPRITES.len());
    for row in rows {
        let name = row[0].as_str().unwrap();
        let s = rri_sprite(name).unwrap_or_else(|| panic!("{name}"));
        let mut v: Vec<i64> = s.size.iter().map(|&x| x as i64).collect();
        v.extend(s.rect.iter().flatten().map(|&x| x as i64));
        let want: Vec<i64> = row[1].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
        assert_eq!(v, want, "{name}");
    }
    assert!(rri_sprite("nope").is_none());
}
