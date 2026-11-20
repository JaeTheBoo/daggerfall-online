//! src/ui/passText.js against the JS: conformance/fixtures/rulese/scenes_pass_text.json.

mod common;

use dfo_rulese::scenes::pass_text as p;
use serde_json::json;

#[test]
fn pass_words() {
    common::check("scenes_pass_text.json", 60, |name, a| {
        let s = |i: usize| a[i].as_str().unwrap_or("").to_string();
        match name {
            "season" => json!([p::pass_season_text(&s(0)), p::pass_season_look(&s(0))]),
            "passFolioName" => json!(p::pass_folio_name(&s(0), &s(1))),
            "stage" => json!(p::pass_stage_text(&s(0))),
            "passChallengeText" => json!(p::pass_challenge_text(&s(0))),
            "challenge" => json!(p::pass_event_challenge(&s(0), common::f(&a[1]))),
            "full" => json!(p::PASS_EVENT_FULL),
            "grant" => {
                let named = a[1].as_str().map(String::from);
                json!([p::pass_grant_kind(&s(0)), p::pass_grant_name(&s(0), &|_, _| named.clone())])
            }
            "passPanelNumeral" => json!(p::pass_panel_numeral(common::f(&a[0]), a[1].as_bool().unwrap())),
            _ => panic!("unknown case {name}"),
        }
    });
}
