//! The fauna past the Bay against the JS: conformance/fixtures/rulesc/b_tamriel_fauna.json.

mod common;

use dfo_rulesc::systems::tamriel_fauna as t;
use serde_json::{json, Value};

fn entries(v: &Value) -> Vec<t::Entry> {
    t::read_entries(v).iter().map(|e| (e.id, e.rarity)).collect()
}

fn pairs(e: &[t::Entry]) -> Value {
    Value::Array(e.iter().map(|(id, r)| json!([id, r.to_string()])).collect())
}

#[test]
fn tamriel_fauna() {
    common::check("b_tamriel_fauna.json", 700, |name, a| {
        let i = |k: usize| a[k].as_i64().unwrap();
        let b = |k: usize| a[k].as_bool().unwrap();
        match name {
            "faunaLevelIn" => json!(t::fauna_level_in(i(0), b(1), b(2))),
            "isAquatic" => json!(t::is_aquatic(i(0))),
            "isDexId" => json!(t::is_dex_id(i(0))),
            "faunaRoster" => pairs(&t::fauna_roster(&t::read_entries(&a[0]), b(1))),
            "faunaRosterOf" => {
                pairs(&t::fauna_roster(&t::roster(a[0].as_str().unwrap(), a[1] == "night"), b(2)))
            }
            "faunaTable" => {
                let (dex, ws, wm) = (i(2) == 1, i(3) as usize, i(4) as usize);
                let lv = move |id| t::fauna_level_in(id, dex, dex);
                json!(t::fauna_table(&entries(&a[0]), a[1].as_str().unwrap(), &lv, ws, wm))
            }
            "biomeTable" => json!(t::biome_table(i(0), b(1), b(2))),
            "biomeBand" => json!(t::biome_band(a[0].as_str().unwrap())),
            _ => panic!("unknown case {name}"),
        }
    });
}
