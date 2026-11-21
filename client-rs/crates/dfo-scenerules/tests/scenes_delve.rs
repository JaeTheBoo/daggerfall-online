//! The delves' scene rules against the JS: conformance/fixtures/scenerules/scenes_delve.json.

mod common;

use common::{check, f, num};
use dfo_events::delve::law::DelveSite;
use dfo_scenerules::scenes::delve::*;
use serde_json::{json, Value};

fn site(v: &Value) -> DelveSite {
    DelveSite {
        i: f(&v["i"]),
        kind: v["kind"].as_str().unwrap().into(),
        x: f(&v["x"]),
        y: f(&v["y"]),
        z: f(&v["z"]),
        r: f(&v["r"]),
        tier: v["tier"].as_str().unwrap().into(),
        vault: v["vault"].as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])]),
    }
}

#[test]
fn delve_matches_js() {
    check("scenes_delve.json", 380, |name, a| match name {
        "delveCrystalOf" => {
            delve_crystal_of(f(&a[0])).map_or(Value::Null, |(i, j)| json!({ "i": num(i), "j": num(j) }))
        }
        "delveCrystalC" => num(delve_crystal_c(f(&a[0]), f(&a[1]))),
        "holdStandPlaces" => {
            json!(hold_stand_places(&site(&a[0]), f(&a[1]) as usize)
                .iter()
                .map(|p| p.map(num).to_vec())
                .collect::<Vec<_>>())
        }
        "chestYaw" => num(chest_yaw(&site(&a[0]))),
        "delvePlanWire" => {
            let sites: Vec<DelveSite> = a[0].as_array().unwrap().iter().map(site).collect();
            delve_plan_wire(&sites, &a[1], a[2].as_str().unwrap())
        }
        "phaseMs" => num(phase_ms(a[0].as_str().unwrap(), f(&a[1]), f(&a[2]))),
        "delveView" => {
            let prev = Some(&a[2]).filter(|p| !p.is_null());
            let prev_in_at = prev.and_then(|p| p.get("inAt")).filter(|v| !v.is_null()).map(f);
            match delve_view(&site(&a[0]), &a[1], prev, prev_in_at) {
                Some((mut v, in_at)) => {
                    v["inAt"] = num(in_at);
                    v
                }
                None => Value::Null,
            }
        }
        _ => panic!("unknown case {name}"),
    });
}
