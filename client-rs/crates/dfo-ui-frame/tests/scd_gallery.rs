//! The screenshot gallery's rules against the JS (conformance/assets/scd.mjs `gallery`). Skips without the fixture.

use dfo_ui_frame::gallery::{fit_within, pick_loading_shot, sort_shots, ShotRecord};
use serde_json::Value;

fn fixture(section: &str) -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/scd.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("scd: no fixture, skipped");
        return None;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    Some(fx[section].clone())
}

#[test]
fn the_gallery_matches_the_js() {
    let Some(g) = fixture("gallery") else { return };
    for row in g["fit"].as_array().unwrap() {
        let w: f64 = row[0].as_str().unwrap().parse().unwrap();
        let (h, e) = (row[1].as_f64().unwrap(), row[2].as_f64().unwrap());
        assert_eq!(fit_within(w, h, e), (row[3].as_f64().unwrap(), row[4].as_f64().unwrap()), "{row}");
    }
    let mut shots: Vec<ShotRecord> = g["shots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| ShotRecord {
            id: s["id"].as_u64().unwrap(),
            at: s["at"].as_f64().unwrap(),
            loading: s["loading"].as_bool().unwrap(),
            ..ShotRecord::default()
        })
        .collect();
    sort_shots(&mut shots);
    let ids: Vec<u64> = shots.iter().map(|s| s.id).collect();
    assert_eq!(serde_json::json!(ids), g["sorted"]);
    for p in g["picks"].as_array().unwrap() {
        let got = pick_loading_shot(&shots, p[0].as_f64().unwrap()).map(|s| s.id);
        assert_eq!(got, p[1].as_u64(), "{p}");
    }
}
