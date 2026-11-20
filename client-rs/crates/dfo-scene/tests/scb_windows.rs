//! The POI editor's box edges against the JS (conformance/assets/scb_windows.mjs: src/scenes/poiEditorHost.js boxLines). Skips
//! when the fixture is missing.

use dfo_scene::poi::editor_eye::{box_lines, BOX_POI};
use serde_json::Value;

#[test]
fn box_lines_match_the_js() {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/scb_windows.json");
    let Ok(s) = std::fs::read_to_string(p) else {
        eprintln!("skip: no {p} (node conformance/run-part.mjs scb_windows)");
        return;
    };
    let fx: Value = serde_json::from_str(&s).unwrap();
    let want = fx["boxLines"].as_array().unwrap();
    let got = box_lines([-1.0, 0.5, 2.0, 3.0, 4.25, 9.0], BOX_POI);
    assert_eq!(got.len(), want.len());
    let v3 = |v: &Value| [0, 1, 2].map(|i| v[i].as_f64().unwrap());
    for (g, w) in got.iter().zip(want) {
        assert_eq!(g.a, v3(&w["a"]));
        assert_eq!(g.b, v3(&w["b"]));
        let c: Vec<f32> = w["color"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect();
        assert_eq!(g.color.to_vec(), c);
    }
}
