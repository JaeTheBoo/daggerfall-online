//! src/scenes/saddleHost.js createSaddleHost `read` and `motion` against the JS (conformance/dfo-rulesl/j_saddle.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesl::saddle_read::{saddle_read, RideIn, SaddleMotion};
use dfo_travel::survival::CarriedItem;
use dfo_travel::wagon::{active_wagon_item, wagon_word};

#[test]
fn j_saddle() {
    check("j_saddle.json", 120, |name, a| match name {
        "saddle" => {
            let (base, o) = (&a[0], &a[1]);
            let mut m = SaddleMotion::default();
            for s in a[2].as_array().unwrap() {
                m.motion(f(&s[0]), f(&s[1]), s[2].as_bool().unwrap(), s[3].as_bool().unwrap());
            }
            let b = |k: &str| o[k].as_bool().unwrap();
            let items: Vec<CarriedItem> = serde_json::from_value(o["items"].clone()).unwrap();
            let rt = b("rt");
            let allowed = b("cargoAllowed") && b("wagonAccess");
            let ride = RideIn {
                runtime: rt,
                horse_name: b("named").then(|| "Shadowmere".to_string()),
                wagon_word: active_wagon_item(&items).map(|i| wagon_word(&items[i]).to_string()),
                wagon_kg: f(&o["kg"]),
                wagon_limit: f(&o["limit"]),
                // the upkeep's reach: a stable horse (persistent) needs the wagon's access
                wagon_near: !rt || !b("persistent") || allowed,
                cargo_allowed: allowed,
                can_view: b("view"),
            };
            let supplies = [f(&base["oats"]), f(&base["apples"]), f(&base["kits"])];
            let mut out = serde_json::Map::new();
            for mode in ["Horse", "Cart", "Foot"] {
                let hw = |v: &Value| (!v.is_null()).then(|| v.clone());
                let r = saddle_read(mode, &m, &ride, hw(&base["horse"]), hw(&base["wagon"]), supplies);
                out.insert(
                    mode.into(),
                    r.map_or(Value::Null, |r| {
                        json!({
                            "mode": r.mode, "name": r.name, "wagonName": r.wagon_name, "speed": num(r.speed),
                            "galloping": r.galloping, "walks": r.walks, "horse": r.horse, "wagon": r.wagon,
                            "oats": r.oats, "apples": r.apples, "kits": r.kits,
                            "load": r.load.map(|(kg, limit)| json!({ "kg": kg, "limit": limit })),
                            "near": r.near, "wagonNear": r.wagon_near, "cargo": r.cargo, "view": r.view, "hcc": r.hcc,
                        })
                    }),
                );
            }
            Value::Object(out)
        }
        _ => panic!("{name}"),
    });
}
