//! The status tiles' hover cards against the JS: conformance/fixtures/scenerules/ui_hud_tips.json.

mod common;

use common::{check, f};
use dfo_scenerules::ui::hud::status_tips::*;
use serde_json::{json, Value};

#[test]
fn ui_hud_tips_match_js() {
    let mut entity = Value::Null;
    let set_line = |tile: &Value| (tile["key"] == "set:x").then(|| "Your swing cleaves.".to_string());
    check("ui_hud_tips.json", 170, |name, a| match name {
        "entity" => {
            entity = a[0].clone();
            Value::Null
        }
        "kindSaid" => json!(kind_said(Some(&a[0]))),
        "diseaseLines" => json!(disease_lines(f(&a[0]))),
        "statusTip" => {
            let env = TipEnv {
                regen_held: a[2].as_bool().unwrap(),
                zone_safe: a[3].as_bool().unwrap(),
                zone_chip_tip: a[4].as_str().unwrap_or("").into(),
                set_line: Some(&set_line),
                end_hint: Some("Right-click to end it.".into()),
            };
            let mentor = json!({ "mentor": { "level": 5 } });
            let e = if a[1] == 1 { &mentor } else { &entity };
            json!(status_tip(&a[0], e, &env)
                .map(|t| json!({ "title": t.title, "meta": t.meta, "lines": t.lines, "foot": t.foot })))
        }
        "spellTipLines" => json!(spell_tip_lines(&entity, Some(&a[0]), a[1].as_bool().unwrap())),
        "needCostLine" => {
            let other = json!({ "activeEffects": [{ "kind": "survival", "statMods": { "luck": 0 } }] });
            json!(need_cost_line(if a[0] == 0 { &entity } else { &other }))
        }
        "madeRulesLines" => json!(made_rules_lines(a[0].as_str())),
        "madeRulesTile" => json!(made_rules_tile(a[0].as_str(), f(&a[1]))
            .map(|(level, name, foot)| json!({ "level": level, "name": name, "foot": foot }))),
        _ => panic!("unknown case {name}"),
    });
}
