//! provinceFactions.js against the JS: conformance/fixtures/rulesf/b_province_factions.json.

mod common;

use dfo_rulesf::systems::faction::province_factions as pf;
use serde_json::json;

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
            _ => panic!("{name}"),
        }
    });
}
