//! The crew companions against the JS: conformance/fixtures/sysb/naval_companions.json.

mod common;

use common::{check, f, num};
use dfo_sysb::naval::crew_companions::*;
use serde_json::{json, Value};

fn comp_json(c: &Companion) -> Value {
    json!({ "boat": c.boat, "name": c.name, "role": c.role, "mobile": c.mobile, "gender": if c.female { "female" } else { "male" },
        "health": c.health, "maxHealth": c.max_health, "items": c.items })
}
fn rest_json(r: &Resting) -> Value {
    json!({ "boat": r.boat, "name": r.name, "until": r.until })
}

#[test]
fn naval_companions_match_js() {
    check("naval_companions.json", 20, |name, a| match name {
        "restore" => Companions::restore(&a[0]).snapshot(),
        "companionSlot" => {
            let s = companion_slot(f(&a[0]), f(&a[1]), f(&a[2]));
            json!([num(s[0]), num(s[1])])
        }
        "packCapacityKg" => {
            let s = f(&a[0]);
            num(pack_capacity_kg(s, (s * 1.5).floor()))
        }
        "script" => {
            let mut c = Companions::default();
            let hands: Vec<(String, String)> =
                [("Ada", "Gunner"), ("Bo", "Deckhand"), ("Cy", "Cook"), ("Ed", "Deckhand"), ("Fa", "Bard")]
                    .iter()
                    .map(|(n, r)| (n.to_string(), r.to_string()))
                    .collect();
            let mut out = Vec::new();
            for s in a[0].as_array().unwrap() {
                let op = s[0].as_str().unwrap();
                let boat = f(&s[1]);
                let nm = || s[2].as_str().unwrap_or("").to_string();
                let v = match op {
                    "take" => {
                        let h = HandIn { name: nm(), role: "Deckhand".into(), mobile: 2.0, female: false };
                        c.take(boat, &h, f(&s[3]), f(&s[4])).map_or(Value::Null, comp_json)
                    }
                    "why" => json!(c.why(boat, &nm(), f(&s[3]), s[4].as_bool().unwrap(), f(&s[5]))),
                    "hurt" => {
                        c.hurt(boat, &nm(), f(&s[3]), f(&s[4]));
                        c.of(boat, &nm()).map_or(Value::Null, comp_json)
                    }
                    "knock" => json!(c.knock(boat, &nm(), f(&s[3]))),
                    "sendBack" => json!(c.send_back(boat, &nm())),
                    "wake" => Value::Array(c.wake(f(&s[1])).iter().map(rest_json).collect()),
                    "away" => json!(c.away_of(boat)),
                    "prune" => {
                        let skip = s[1].as_str().unwrap().to_string();
                        Value::Array(c.prune(&|_, n| n != skip).iter().map(comp_json).collect())
                    }
                    _ => {
                        let rows = companion_rows(boat, s[2].as_bool().unwrap(), &hands, f(&s[3]), &c, 0.0);
                        Value::Array(
                            rows.iter()
                                .map(|r| {
                                    let mut m = serde_json::Map::new();
                                    m.insert("id".into(), json!(r.id));
                                    m.insert("label".into(), json!(r.label));
                                    if r.back {
                                        m.insert("back".into(), json!(true));
                                    }
                                    if r.disabled {
                                        m.insert("disabled".into(), json!(true));
                                        m.insert("why".into(), json!(r.why));
                                    }
                                    Value::Object(m)
                                })
                                .collect(),
                        )
                    }
                };
                out.push(v);
                out.push(c.snapshot());
            }
            Value::Array(out)
        }
        _ => panic!("unknown case {name}"),
    });
}
