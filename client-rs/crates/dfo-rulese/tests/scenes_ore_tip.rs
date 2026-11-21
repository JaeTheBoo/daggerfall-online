//! src/ui/oreMapTip.js (its facts here, its lines dfo-ui-marks') against the JS: conformance/fixtures/rulese/scenes_ore_tip.json.

mod common;

use std::collections::HashMap;

use dfo_rulese::scenes::ore_tip as o;
use dfo_ui_marks::map_marks::ore_map_tip;
use serde_json::{json, Value};

#[test]
fn ore_tips() {
    let all = common::cases("scenes_ore_tip.json");
    let words_v = all.iter().find(|c| c[0] == "oreWords").unwrap()[2].clone();
    let words: HashMap<String, String> = words_v
        .as_array()
        .unwrap()
        .iter()
        .map(|w| (w[0].as_str().unwrap().into(), w[1].as_str().unwrap().into()))
        .collect();
    let word = |k: &str| words.get(k).cloned().unwrap_or_else(|| panic!("no word for {k}"));
    common::check("scenes_ore_tip.json", 2000, |name, a| match name {
        "oreWords" => words_v.clone(),
        "veinTable" => json!(o::vein_table(common::f(&a[0]), Some(common::f(&a[1])), true)),
        "oreMapTip" => {
            let region = (!a[1].is_null()).then(|| common::f(&a[1]));
            match o::ore_facts(common::f(&a[0]), region, a[2].as_str(), a[3].as_bool().unwrap(), &word) {
                None => Value::Null,
                Some(f) => {
                    let t = ore_map_tip(&f);
                    json!({"title": t.title, "lines": t.lines})
                }
            }
        }
        _ => panic!("unknown case {name}"),
    });
}
