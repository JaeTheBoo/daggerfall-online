//! What the player has found against the JS: conformance/fixtures/rulesc/b_discovery.json. Each script's operations
//! are replayed here, each answer compared with the snapshot after it.

mod common;

use std::cell::RefCell;

use common::{f, num};
use dfo_rulesc::systems::discovery::{self as d, Discovery, Layouts, QuestNames};
use serde_json::{json, Value};

struct Pins {
    on: RefCell<bool>,
    stamp_on: String,
    stamp_off: String,
}

fn vendors(s: Option<&str>) -> Vec<String> {
    let Some(s) = s.filter(|s| !s.is_empty() && *s != "classic") else { return vec![] };
    let mut v: Vec<String> = s
        .split('+')
        .map(|p| p.split('@').next().unwrap_or("").to_string())
        .filter(|p| p == "beautiful-villages" || p == "beautiful-cities")
        .collect();
    v.sort();
    v.dedup();
    v
}

impl Layouts for Pins {
    fn stamp_of_town(&self, id: &str) -> Option<String> {
        let (r, n) = id.split_once(':')?;
        if r.is_empty() || !r.bytes().all(|b| b.is_ascii_digit()) || n.is_empty() || n.starts_with("Out") {
            return None;
        }
        Some(if *self.on.borrow() { self.stamp_on.clone() } else { self.stamp_off.clone() })
    }
    fn matches(&self, kept: Option<&str>, now: &str) -> bool {
        vendors(kept) == vendors(Some(now))
    }
}

struct Quests(Value);

impl QuestNames for Quests {
    fn quest_name(&self, key: &Value) -> Option<String> {
        let k = dfo_rulesc::js::value_to_string(key);
        let n = self.0["names"].get(&k)?;
        n.as_str().map(str::to_string)
    }
    fn owns_house(&self, key: &Value) -> bool {
        self.0["owned"].as_array().unwrap().iter().any(|o| o.as_f64() == key.as_f64())
    }
}

fn pick(on: bool, q: &Quests) -> Option<&dyn QuestNames> {
    if on {
        Some(q)
    } else {
        None
    }
}

fn roller(v: &[f64]) -> impl FnMut() -> f64 + '_ {
    let mut i = 0;
    move || {
        i += 1;
        v[i - 1]
    }
}

fn run(stamp_on: &str, stamp_off: &str, ops: &[Value], want: &[Value]) -> Value {
    let pins = Pins { on: RefCell::new(false), stamp_on: stamp_on.into(), stamp_off: stamp_off.into() };
    let mut quests = Quests(json!({ "names": {}, "owned": [] }));
    let mut dv = Discovery::default();
    let mut out = Vec::new();
    for (i, o) in ops.iter().enumerate() {
        let a = o.as_array().unwrap();
        let s = |k: usize| a[k].as_str().unwrap_or("");
        let r = match s(0) {
            "vendor" => {
                *pins.on.borrow_mut() = a[1].as_bool().unwrap();
                Value::Null
            }
            "quests" => {
                quests = Quests(a[1].clone());
                Value::Null
            }
            "discoverBuilding" => {
                json!(dv.discover_building(
                    s(1),
                    Some(&a[2]),
                    a[3].as_str(),
                    pick(a[4].as_bool().unwrap(), &quests),
                    &pins
                ))
            }
            "restamp" => json!(dv.restamp_quest_names(s(1), pick(a[2].as_bool().unwrap(), &quests))),
            "custom" => json!(dv.set_custom_name(s(1), &a[2], Some(&a[3]))),
            "lockGet" => dv.last_lockpick_attempt(s(1), &a[2]),
            "lockSet" => {
                dv.set_last_lockpick_attempt(s(1), &a[2], a[3].clone());
                Value::Null
            }
            "has" => json!(dv.has_building(s(1), &a[2])),
            "get" => dv.get(s(1), &a[2]).map_or(Value::Null, |r| Value::Object(r.clone())),
            "undiscover" => {
                dv.undiscover_building(s(1), &a[2], a[3].as_bool().unwrap(), a[4].as_str());
                Value::Null
            }
            "list" => json!(dv.buildings_of(s(1))),
            "loc" => json!(dv.discover_location(f(&a[1]), a[2].get("regionName"), a[2].get("locationName"))),
            "hasLoc" => json!(dv.has_location(f(&a[1]))),
            "made" => json!(dv.found_made_places()),
            "random" => {
                // The rolls the JS drew are in its answer.
                let rolls: Vec<f64> = want[i][0][1].as_array().unwrap().iter().map(f).collect();
                let list = a[1].as_array().unwrap().clone();
                let pick = dv.discover_random_location(&list, &mut roller(&rolls));
                json!([pick, rolls.iter().map(|x| num(*x)).collect::<Vec<_>>()])
            }
            "restore" => {
                let houses = a[2].as_array().cloned();
                dv.restore(Some(&a[1]), houses.as_deref());
                Value::Null
            }
            "prune" => json!(dv.prune_layouts(&pins)),
            other => panic!("op {other}"),
        };
        out.push(json!([r, dv.snapshot()]));
    }
    Value::Array(out)
}

#[test]
fn discovery() {
    let all = common::cases("b_discovery.json");
    common::check("b_discovery.json", 20, |name, a| match name {
        "script" => {
            let want = all.iter().find(|c| c[0] == "script" && c[1][0] == a[0]).unwrap()[2].as_array().unwrap().clone();
            run(a[1].as_str().unwrap(), a[2].as_str().unwrap(), a[3].as_array().unwrap(), &want)
        }
        "townBookOf" => json!(d::town_book_of(Some(&a[0]))),
        "discoveryKeyOf" => num(d::discovery_key_of(f(&a[0]))),
        "shownBuildingName" => json!(d::shown_building_name(Some(&a[0]), a[1].as_str())),
        "bakedKnownTypes" => json!(d::BAKED_KNOWN_TYPES),
        _ => panic!("unknown case {name}"),
    });
}
