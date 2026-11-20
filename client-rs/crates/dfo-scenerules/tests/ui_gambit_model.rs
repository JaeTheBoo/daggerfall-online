//! The King's Gambit panel's model and words against the JS: conformance/fixtures/scenerules/ui_gambit_model.json.

mod common;

use common::{check, f};
use dfo_scenerules::ui::top::gambit_hud_model::gambit_hud_model;
use dfo_scenerules::ui::top::gambit_table_words as w;
use serde_json::{json, Value};

#[test]
fn gambit_model_matches_js() {
    check("ui_gambit_model.json", 140, |name, a| match name {
        "model" => {
            let names = |id: i64| a[1][id.to_string()].as_str().unwrap_or("?").to_string();
            gambit_hud_model(&a[0], &names)
        }
        "logLine" => {
            let pn = |v: &Value| if v == &json!(3) { "King Gothryd".to_string() } else { format!("piece {v}") };
            json!(w::log_line(&a[0], "Ulric", &pn))
        }
        "onlineRefusal" => json!(w::online_refusal(a[0].as_str().unwrap())),
        "stakeRefusal" => json!(w::stake_refusal(Some(&a[0]).filter(|v| !v.is_null()))),
        "barkEnd" => json!(w::bark_end(a[0] == json!(true), f(&a[1]))),
        "dealLine" => json!(w::deal_line(a[0].as_str().unwrap(), f(&a[1]))),
        "seasonCounted" => json!(w::season_counted(f(&a[0]), f(&a[1]))),
        "seasonKept" => json!(w::season_kept(a[0].as_str())),
        other => panic!("unknown case {other}"),
    });
}
