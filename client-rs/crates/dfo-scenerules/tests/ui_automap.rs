//! The automaps' button tips against the JS: conformance/fixtures/scenerules/ui_automap.json.

mod common;

use common::check;
use dfo_scenerules::ui::automap::automap_text::*;
use dfo_sysa::dialog_shortcuts::sequence_string;
use serde_json::json;

#[test]
fn ui_automap_matches_js() {
    check("ui_automap.json", 100, |name, a| {
        let s = |i: usize| a[i].as_str().unwrap_or("");
        let b = a.get(1).and_then(|v| v.as_str());
        match name {
            "tip" => json!(automap_tooltip_for(s(0), b)),
            "extTip" => json!(exterior_automap_tooltip_for(s(0), b)),
            "fallback" => json!(sequence_string(&shortcut_or_fallback(s(0), b))),
            "text" => {
                let buttons: Vec<&str> = a[1].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
                json!(automap_text(s(0), &buttons, None))
            }
            _ => panic!("unknown case {name}"),
        }
    });
}
