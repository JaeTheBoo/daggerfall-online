//! onlineHomes.js holdRealmDeeds, realmHoldHost.js stowedKeysOf and realmSaves.js realmRefusalText against the JS
//! (conformance/dfo-rulesk/b_realm.mjs). No layout mod is loaded on either side: every deed stands, every layout is
//! Daggerfall's own.
mod common;

use std::collections::HashSet;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesk::realm_deeds::{claim_layout_of_stamp, hold_realm_deeds, home_claim_layout, realm_deeds_of};
use dfo_rulesk::realm_refusal::realm_refusal_text;
use dfo_rulesk::stowed::stowed_keys_of;
use dfo_sysa::layout_pins::{LayoutPins, LayoutWorld};

struct NoMods;
impl LayoutWorld for NoMods {}

const STANDS: &dyn Fn(&Value) -> bool = &|_| true;

#[test]
fn b_realm() {
    let pins = LayoutPins::default();
    check("b_realm.json", 50, |name, args| match name {
        "realmDeedsOf" => Value::Array(realm_deeds_of(&args[0], STANDS)),
        "holdRealmDeeds" => {
            // the fixture's service: `bad` for an odd key over 4, `repeat` for a building held already
            let mut held = HashSet::new();
            let mut asked = Vec::new();
            let out = hold_realm_deeds(&args[0], STANDS, &|m| home_claim_layout(&pins, &NoMods, m), |d| {
                asked.push(d.clone());
                let k = f(&d["buildingKey"]);
                if k % 2.0 == 1.0 && k > 4.0 {
                    return json!({ "ok": false, "error": "bad" });
                }
                if !held.insert(format!("{}:{}", d["mapId"], d["buildingKey"])) {
                    return json!({ "ok": true, "repeat": true });
                }
                json!({ "ok": true })
            });
            json!({ "out": out, "asked": asked })
        }
        "homeClaimLayout" => home_claim_layout(&pins, &NoMods, f(&args[0])).map_or(Value::Null, Value::from),
        "stowedKeysOf" => json!(stowed_keys_of(&args[0])),
        "realmRefusalText" => Value::from(realm_refusal_text(args[0].as_str().unwrap())),
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn a_mod_layout_is_claimed() {
    assert_eq!(claim_layout_of_stamp("classic"), None);
    assert_eq!(claim_layout_of_stamp(""), None);
    assert_eq!(claim_layout_of_stamp("bcg@1.2"), Some("bcg@1.2".into()));
}

#[test]
fn a_fallen_deed_is_not_held() {
    let houses = json!([null, { "mapId": 77, "buildingKey": 5 }, { "mapId": 78, "buildingKey": 6 }]);
    let only78 = |d: &Value| d["mapId"] == 78;
    assert_eq!(realm_deeds_of(&houses, &only78), vec![json!({ "region": 2, "mapId": 78.0, "buildingKey": 6 })]);
}
