//! The POI history's words match the JS (conformance/assets/worldui_places.mjs, src/ui/poi/poiReviewPanel.js revStateText).
use dfo_ui_world::poi::review::rev_state_text;

#[test]
fn rev_states_match_the_js() {
    let p =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/worldui_places.json");
    let Ok(text) = std::fs::read_to_string(p) else { return };
    let fx: serde_json::Value = serde_json::from_str(&text).unwrap();
    for s in fx["states"].as_array().unwrap() {
        assert_eq!(rev_state_text(s[0].as_str().unwrap()), s[1].as_str().unwrap());
    }
}
