//! The title plates' sheets against the JS (`conformance/intro.fixture.mjs`, flame.json).
use dfo_ui_intro::title_flame::*;
use serde_json::Value;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    format!("{h:x}")
}

#[test]
fn sheets_match_the_js() {
    let p = format!("{}/../../conformance/fixtures/intro/flame.json", env!("CARGO_MANIFEST_DIR"));
    let f: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    let specs = title_flames();
    let mut bad = Vec::new();
    for j in f.as_array().unwrap() {
        let key = j["key"].as_str().unwrap();
        let s = specs.iter().find(|s| s.key == key).unwrap_or_else(|| panic!("{key}: no spec"));
        let js = &j["spec"];
        assert_eq!(s.style, js["style"].as_str().unwrap(), "{key}");
        assert_eq!(s.frames as u64, js["frames"].as_u64().unwrap(), "{key}");
        assert_eq!(s.seed as i64, js["seed"].as_i64().unwrap(), "{key}");
        assert_eq!(s.seconds, js["seconds"].as_f64().unwrap(), "{key}");
        let (w, h, rgba) = flame_sheet_pixels(s);
        assert_eq!((w as u64, h as u64), (j["width"].as_u64().unwrap(), j["height"].as_u64().unwrap()));
        if fnv(&rgba) != j["fnv"].as_str().unwrap() {
            if let Some(f0) = j.get("frame0").and_then(|v| v.as_array()) {
                let diff = f0.iter().zip(&rgba).enumerate().find(|(_, (a, b))| a.as_u64().unwrap() != **b as u64);
                bad.push(format!("{key}: first diff {diff:?}"));
            } else {
                bad.push(format!("{key}: digest differs"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
