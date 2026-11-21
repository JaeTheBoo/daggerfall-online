//! The kit against the JS (conformance/assets/enh.mjs): tones, Plus themes, the frame picture pixel for pixel, the
//! skin tokens. Skips without the fixture (`node conformance/run-all.mjs` writes it when ARENA2 is present).
use dfo_ui_enhanced::kit::{frame_pixels, BAND, EDGE, OUTSET};
use dfo_ui_enhanced::skin::{resolve_skin, Skin, DEFAULT_PLUS_THEME, DEFAULT_SKIN, PLUS_THEMES};
use dfo_ui_enhanced::tones::frame;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/enh.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("no {}, skipped", p.display());
        return None;
    };
    Some(serde_json::from_str(&text).unwrap())
}

#[test]
fn tones_and_geometry_match() {
    let Some(f) = fixture() else { return };
    for (key, value) in frame::ALL {
        assert_eq!(f["tones"][key], value, "{key}");
    }
    assert_eq!(f["tones"].as_object().unwrap().len(), frame::ALL.len());
    assert_eq!(f["band"], BAND);
    assert_eq!(f["edge"], EDGE);
    assert_eq!(f["outset"].as_f64().unwrap(), OUTSET);
}

#[test]
fn frame_picture_matches_pixel_for_pixel() {
    let Some(f) = fixture() else { return };
    let js: Vec<Option<String>> = f["frame"].as_array().unwrap().iter().map(|v| v.as_str().map(String::from)).collect();
    let rs: Vec<Option<String>> = frame_pixels().into_iter().map(|p| p.map(String::from)).collect();
    assert_eq!(js, rs);
}

#[test]
fn themes_match() {
    let Some(f) = fixture() else { return };
    let js = f["themes"].as_array().unwrap();
    assert_eq!(js.len(), PLUS_THEMES.len());
    assert_eq!(f["defaultTheme"], DEFAULT_PLUS_THEME);
    for (t, j) in PLUS_THEMES.iter().zip(js) {
        assert_eq!(j["id"], t.id);
        assert_eq!(j["name"], t.name);
        assert_eq!(j["swatch"], t.swatch);
        let pairs = [
            ("ink", t.ink),
            ("slate", t.slate),
            ("iron", t.iron),
            ("ground", t.ground),
            ("panel", t.panel),
            ("button", t.button),
            ("buttonHi", t.button_hi),
            ("chip", t.chip),
            ("input", t.input),
        ];
        for (k, v) in pairs {
            assert_eq!(j[k].as_str(), v, "{} {k}", t.id);
        }
        assert_eq!(j["marble"], t.textured, "{}", t.id);
    }
}

#[test]
fn skin_answers_match() {
    let Some(f) = fixture() else { return };
    // the JS's two tokens keep their meaning: 'enhanced' wears Plus, 'classic' is classic
    let skins: Vec<&str> = f["skins"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(skins, ["enhanced", "classic"]);
    assert_eq!(Skin::parse("enhanced"), Some(Skin::EnhancedPlus));
    assert_eq!(f["skinNames"]["enhanced"], Skin::EnhancedPlus.name());
    assert_eq!(f["skinNames"]["classic"], Skin::Classic.name());
    assert_eq!(Skin::parse(f["defaultSkin"].as_str().unwrap()), Some(DEFAULT_SKIN));
    for case in f["overrides"].as_array().unwrap() {
        let query = case[0].as_str().unwrap();
        let token = query.strip_prefix("?skin=");
        let want = case[1].as_str().map(|t| Skin::parse(t).unwrap());
        assert_eq!(token.and_then(Skin::parse), want, "{query}");
        assert_eq!(resolve_skin(token, Some("classic")), want.unwrap_or(Skin::Classic));
    }
}
