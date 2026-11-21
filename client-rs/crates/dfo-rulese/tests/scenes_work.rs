//! src/ui/workTab.js commissionPieceText against the JS: conformance/fixtures/rulese/scenes_work.json.

mod common;

use std::collections::HashMap;

use dfo_rulese::scenes::work::commission_piece_text;
use serde_json::json;

#[test]
fn commission_piece() {
    let all = common::cases("scenes_work.json");
    // RECIPES.find: the first recipe of an id
    let mut names: HashMap<String, String> = HashMap::new();
    for r in all.iter().find(|c| c[0] == "recipes").unwrap()[2].as_array().unwrap() {
        names.entry(r[0].as_str().unwrap().to_string()).or_insert_with(|| r[1].as_str().unwrap().to_string());
    }
    let name_of = |id: &str| names.get(id).cloned();
    common::check("scenes_work.json", 1300, |name, a| match name {
        "recipes" => all.iter().find(|c| c[0] == "recipes").unwrap()[2].clone(),
        "commissionPieceText" => {
            let q = (!a[1].is_null()).then(|| common::f(&a[1]));
            json!(commission_piece_text(a[0].as_str().unwrap(), q, &name_of))
        }
        _ => panic!("unknown case {name}"),
    });
}
