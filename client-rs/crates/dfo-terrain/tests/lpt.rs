//! The low-poly trees' crowns and trunks (`dfo_terrain::lpt`) against conformance/assets/lptcrowns.mjs: every key in
//! the JS's order and every value, hash for hash. Skips without the fixture.

use dfo_terrain::lpt::{lpt_crown, lpt_trunk, LPT_CROWNS, LPT_TRUNKS};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn table(t: &[(&str, f64)]) -> Value {
    let keys: Vec<&str> = t.iter().map(|r| r.0).collect();
    let values: Vec<u8> = t.iter().flat_map(|r| r.1.to_le_bytes()).collect();
    json!({ "keys": fnv(keys.join(",").as_bytes()), "values": fnv(&values), "n": t.len() })
}

#[test]
fn the_crowns_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/lptcrowns.json");
    let Ok(text) = std::fs::read_to_string(p) else { return };
    let want: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(table(LPT_CROWNS), want["crowns"]);
    assert_eq!(table(LPT_TRUNKS), want["trunks"]);
}

#[test]
fn lookups_find_a_tree_and_miss_a_flat() {
    assert_eq!(lpt_crown("500_3"), Some(4.46));
    assert_eq!(lpt_trunk("510_28"), Some(0.0));
    assert_eq!(lpt_crown("302_1"), None);
}
