//! specialAdvantages.js parseCareerData and ChargenFlow.customImport against conformance/fixtures/dfo-ruless/d_career.json.

mod common;

use dfo_ruless::career_data::parse_career_data;
use dfo_ruless::flow::{ChargenFlow, Hit};
use dfo_ruless::headless::STAT_KEYS;
use serde_json::{json, Value};

struct NoPage;

impl dfo_ruless::flow::FlowHost for NoPage {
    fn seed_random(&mut self) -> f64 {
        0.0
    }
    fn random_name(&mut self, _: &str, _: bool) -> String {
        String::new()
    }
    fn now(&mut self) -> f64 {
        0.0
    }
}

#[test]
fn career_data() {
    let mut flow = ChargenFlow::new(vec![], || 0.5, false);
    common::check("d_career.json", 190, |name, a| match name {
        "parseCareerData" => {
            let mut career = a[0].clone();
            let list: Vec<(String, String)> = a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| (p["primary"].as_str().unwrap().into(), p["secondary"].as_str().unwrap().into()))
                .collect();
            parse_career_data(&mut career, &list);
            career
        }
        "customImport" if a[0].is_null() => match flow.custom_import(&json!({})) {
            Err(e) => json!({"ok": false, "error": e}),
            Ok(_) => json!("opened"),
        },
        "customImport" => {
            // the builder opened afresh, as the fixture's `_enterCustomClass`
            flow.class_list_index = 0;
            flow.state = dfo_ruless::flow::State::Class;
            flow.use_class(&mut NoPage);
            flow.apply(&Hit::CustomBox, &mut NoPage);
            let res = match flow.custom_import(&a[0]) {
                Ok(skipped) => json!({"ok": true, "skipped": skipped}),
                Err(e) => json!({"ok": false, "error": e}),
            };
            let c = flow.custom.as_ref().unwrap();
            let picks: Vec<Value> = c
                .advantages
                .iter()
                .map(|p| json!({"primary": p.primary, "secondary": p.secondary, "difficulty": p.difficulty}))
                .collect();
            json!([res, {
                "className": c.class_name, "hp": c.hp, "skills": c.skills,
                "stats": Value::Object(STAT_KEYS.iter().zip(c.stats).map(|(k, v)| ((*k).into(), json!(v))).collect()),
                "statPool": c.stat_pool,
                "reps": {"merchants": c.reps[0], "peasants": c.reps[1], "scholars": c.reps[2], "nobility": c.reps[3], "underworld": c.reps[4]},
                "repPoints": c.rep_points, "advantages": picks, "advantageAdjust": c.advantage_adjust,
                "disadvantageAdjust": c.disadvantage_adjust,
            }])
        }
        _ => Value::String(format!("unported {name}")),
    });
}
