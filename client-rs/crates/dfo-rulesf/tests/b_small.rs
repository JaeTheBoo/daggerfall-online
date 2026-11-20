//! The small leftovers against the JS: conformance/fixtures/rulesf/b_small.json.

mod common;

use dfo_realm::online::checkpoint::Said;
use dfo_rulesf::systems::online::realm_unsaved_notice as ru;
use dfo_rulesf::systems::survival::difficulty as df;
use serde_json::json;

#[test]
fn small_leftovers_match_js() {
    common::check("b_small.json", 35, |name, a| {
        let m = || a[0].as_i64().unwrap();
        match name {
            "unsaved" => json!(ru::said_text(Said::Unsaved(m()))),
            "notSent" => json!(ru::said_text(Said::NotSent(m()))),
            "savedAgain" => json!(ru::said_text(Said::SavedAgain)),
            "tierIds" => json!(df::SURVIVAL_TIER_IDS),
            "stored" => json!(df::survival_stored(a[0].as_str().unwrap())),
            "isStored" => json!(df::is_stored_tier(&a[0])),
            _ => panic!("{name}"),
        }
    });
}
