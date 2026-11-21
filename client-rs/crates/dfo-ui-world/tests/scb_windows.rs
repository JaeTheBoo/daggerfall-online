//! A caravan leader's lines against the JS (conformance/assets/scb_windows.mjs: src/scenes/caravanHost.js CARAVAN_LINES). Skips
//! when the fixture is missing.

use dfo_ui_world::caravan::*;
use serde_json::Value;

#[test]
fn caravan_lines_match_the_js() {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/scb_windows.json");
    let Ok(s) = std::fs::read_to_string(p) else {
        eprintln!("skip: no {p} (node conformance/run-part.mjs scb_windows)");
        return;
    };
    let fx: Value = serde_json::from_str(&s).unwrap();
    let c = &fx["caravan"];
    let w = |k: &str| c[k].as_str().unwrap().to_string();
    assert_eq!(ask_line("Ilse"), w("ask"));
    assert_eq!(hired_line("Ilse", 120), w("hired"));
    assert_eq!(no_coin_line("Ilse"), w("noCoin"));
    assert_eq!(band_took_line("Ilse"), w("bandTook"));
    assert_eq!(yield_line("Ilse"), w("yield"));
    assert_eq!(paid_line("Ilse", 80, false), w("paid"));
    assert_eq!(paid_line("Ilse", 80, true), w("paidRobbed"));
    for k in ["broken", "turned", "fell", "betrayed"] {
        assert_eq!(unpaid_line(k, "Ilse"), Some(w(k)), "{k}");
    }
}
