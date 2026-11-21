//! The law at sea against the JS: conformance/fixtures/rulesc/b_naval_law.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::naval::naval_law as l;
use serde_json::{json, Value};

#[test]
fn naval_law() {
    common::check("b_naval_law.json", 220, |name, a| match name {
        "notorietyLevel" => num(l::notoriety_level(dfo_rulesc::js::to_number(Some(&a[0])))),
        "crownRegion" => json!(l::crown_region(a[0].as_str())),
        "lawOf" => {
            let law = l::law_of(
                a[0].as_str().unwrap(),
                a[1].as_str(),
                a[2].as_bool().unwrap(),
                a[3].as_str(),
                a[4].as_bool().unwrap(),
            );
            let crimes: Vec<Value> = law.crimes.iter().map(|c| json!({ "region": c.0, "crime": c.1 })).collect();
            let noto: Vec<Value> = law.notoriety.iter().map(|n| json!({ "crown": n.0, "add": num(n.1) })).collect();
            let rewards: Vec<Value> = law
                .rewards
                .iter()
                .map(|r| {
                    json!({ "legal": num(r.legal), "knightly": num(r.knightly), "temple": num(r.temple), "region": r.region })
                })
                .collect();
            json!({ "crimes": crimes, "notoriety": noto, "rewards": rewards })
        }
        "notoriety" => {
            let mut n = l::Notoriety::default();
            let out: Vec<Value> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|op| {
                    let crown = op[1].as_str().unwrap_or("");
                    let got = match op[0].as_str().unwrap() {
                        "add" => num(n.add(crown, f(&op[2]))),
                        "decay" => {
                            n.decay(f(&op[2]));
                            Value::Null
                        }
                        "restore" => {
                            n.restore(Some(&op[2]).filter(|v| !v.is_null()));
                            Value::Null
                        }
                        _ => num(n.get(crown)),
                    };
                    let snap: Vec<Value> = n.by.iter().map(|(k, v)| json!([k, num(*v)])).collect();
                    json!([got, num(n.highest()), snap])
                })
                .collect();
            Value::Array(out)
        }
        _ => panic!("unknown case {name}"),
    });
}
