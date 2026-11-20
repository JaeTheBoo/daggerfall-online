//! What a taken ship gives, and a sea place's spoils, against the JS: conformance/fixtures/rulesc/b_naval_plunder.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::naval::plunder as p;
use dfo_rulesc::systems::sea::spoils;
use serde_json::{json, Value};

fn mine(v: &Value) -> p::Mine {
    let g = |k: &str| f(&v[k]);
    p::Mine {
        hull: g("hull"),
        max_hull: g("maxHull"),
        sail: g("sail"),
        max_sail: g("maxSail"),
        crew: g("crew"),
        max_crew: g("maxCrew"),
    }
}

fn guns(v: &Value) -> p::Guns {
    let d = p::Guns::default();
    p::Guns {
        barrel_stock: v.get("barrelStock").map_or(d.barrel_stock, f),
        barrels: v.get("barrels").map_or(d.barrels, f),
        barrel_guns: v.get("barrelGuns").and_then(Value::as_bool).unwrap_or(d.barrel_guns),
        loaded: v.get("loaded").and_then(Value::as_bool).unwrap_or(d.loaded),
        guns: v.get("guns").and_then(Value::as_bool).unwrap_or(d.guns),
    }
}

#[test]
fn naval_plunder() {
    common::check("b_naval_plunder.json", 1300, |name, a| match name {
        "LOT_KEYS" => json!(p::LOT_KEYS),
        "strongboxesOf" => json!(p::strongboxes_of(&a[0])),
        "holdTier" => num(p::hold_tier(&a[0], a[1].as_bool().unwrap())),
        "salvageOf" => {
            let (s, b) = p::salvage_of(Some(&a[0]));
            json!({ "stores": num(s), "barrels": num(b) })
        }
        "holdKeys" => json!(p::hold_keys(&a[0], f(&a[1]))),
        "flotsamKeys" => json!(p::flotsam_keys(&a[0], f(&a[1]))),
        "drawHold" => {
            let mut gen = |k: &str, t: f64| -> Vec<String> {
                if k == "Q" {
                    vec![]
                } else {
                    vec![format!("{k}{}", dfo_rulesc::js::number_to_string(t)), k.to_string()]
                }
            };
            json!(p::draw_hold(&a[0], f(&a[1]), &mut gen))
        }
        "prizeDeedValue" => p::prize_deed_value(a[0].as_u64().unwrap() as usize).map_or(Value::Null, num),
        "choiceEffect" => p::choice_effect(a[0].as_str().unwrap(), &mine(&a[1]), f(&a[2]), f(&a[3])),
        "choiceOffer" => {
            let o = p::choice_offer(
                a[0].as_str().unwrap(),
                &mine(&a[1]),
                &guns(&a[2]),
                f(&a[3]),
                a[4].as_bool().unwrap(),
                a[5].as_str().unwrap(),
            );
            json!({ "id": o.id, "title": o.title, "useful": o.useful, "detail": o.detail })
        }
        "seaPlace" => {
            let loc = Some(&a[0]).filter(|v| !v.is_null());
            json!([spoils::sea_place_band(loc), spoils::sea_pile_source(loc)])
        }
        "elthericChance" => num(spoils::eltheric_chance(a[0].as_str().unwrap(), a[1].as_str().unwrap())),
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn sea_pile_more_rolls_only_with_a_chance() {
    // 6600 is past 140 leagues: the Abyss, where a vault rolls at a half.
    let deep = json!({ "ether": true, "wildRing": 1, "mapTableData": { "longitude": 7000.0 * 128.0 - 128.0 * 400.0, "latitude": (499.0 + 5185.0) * 128.0 } });
    let mut items = vec![1];
    spoils::sea_pile_more(&mut items, Some(&deep), |c| Some((c * 100.0) as i32));
    assert_eq!(items, vec![1, 50]);
    spoils::sea_pile_more(&mut items, None, |_| Some(9));
    assert_eq!(items, vec![1, 50]);
}
