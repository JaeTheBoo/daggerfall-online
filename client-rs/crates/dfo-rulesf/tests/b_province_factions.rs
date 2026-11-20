//! src/systems/faction/provinceFactions.js against the JS: conformance/fixtures/rulesf/b_province_factions.json.

mod common;

use dfo_rulesf::systems::faction::province_factions as pf;
use std::collections::{BTreeMap, HashMap};

use serde_json::{json, Value};

#[test]
fn province_factions_match_js() {
    common::check("b_province_factions.json", 140, |name, a| {
        let f = || a.last().and_then(|v| v.as_f64()).unwrap();
        match name {
            "courts" => json!(pf::PROVINCE_COURTS
                .iter()
                .map(|p| json!({"region": p.region, "ruler": p.ruler, "power": p.power, "vam": p.vam, "race": p.race,
                    "rulerFlat": p.ruler_flat, "face": p.face, "crown": p.crown}))
                .collect::<Vec<_>>()),
            "records" => json!(pf::province_faction_records()),
            "ids" => json!(pf::province_faction_ids()),
            "id" => json!(pf::province_faction_id(a[0].as_str().unwrap(), f())),
            "court" => json!(pf::province_court_of(f()).map(|p| p.region)),
            "rulerName" => json!(pf::province_ruler_name(f())),
            "is" => json!(pf::is_province_faction_id(f())),
            "shown" => json!(pf::province_faction_shown_name(f())),
            "addFactions" => {
                let mut dict: HashMap<i64, Value> = HashMap::new();
                dict.insert(6062, json!({"id": 6062, "name": "kept"}));
                dict.insert(6370, json!({"id": 6370, "name": "x"}));
                let mut names: HashMap<String, i64> = HashMap::new();
                names.insert("People of Morrowind".into(), 1);
                let n = pf::add_province_factions(&mut dict, Some(&mut names));
                let mut keys: Vec<i64> = dict.keys().copied().collect();
                keys.sort_unstable();
                let names: BTreeMap<String, i64> = names.into_iter().collect();
                json!([n, keys, names])
            }
            "addFactionsNoNames" => json!([pf::add_province_factions(&mut HashMap::new(), None), 0]),
            _ => panic!("{name}"),
        }
    });
}
