//! craftDoor.js, questBridge.js gameStartQuests and wagonWardenHost.js keptWord against the JS
//! (conformance/dfo-rulesp/a_small.mjs).
mod common;

use std::cell::RefCell;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesp::craft_door::{craft_door_presses, craft_door_served, CraftDoor};
use dfo_rulesp::kept_word::{kept_word, KeptWordHost};
use dfo_rulesp::start_quests::game_start_quests;

struct Door(bool);
impl CraftDoor<Value> for Door {
    fn served(&self) -> bool {
        self.0
    }
    fn presses(&self, deps: Value) -> Value {
        json!({ "asked": deps })
    }
}

struct Host<'a> {
    h: &'a Value,
    asked: RefCell<Vec<Value>>,
}

fn pt(v: &Value) -> Option<[f64; 3]> {
    let a = v.as_array()?;
    Some([f(&a[0]), f(&a[1]), f(&a[2])])
}

impl KeptWordHost for Host<'_> {
    fn kept(&self) -> Vec<(Value, Value)> {
        self.h["kept"].as_array().unwrap().iter().map(|x| (x["k"].clone(), x["y"].clone())).collect()
    }
    fn playing(&self, key: &str) -> bool {
        self.h["playing"].as_str() == Some(key)
    }
    fn street(&self) -> bool {
        self.h["street"] == json!(true)
    }
    fn kept_owner(&self, _k: &str) -> Value {
        self.h["owner"].clone()
    }
    fn team_snapshot(&self, owner: &Value, horse: bool) -> Option<[f64; 3]> {
        self.asked.borrow_mut().push(json!([owner, horse]));
        owner.as_str().and_then(|id| self.h["snaps"].get(id)).and_then(|s| pt(&s["at"]))
    }
    fn eye(&self) -> Option<[f64; 3]> {
        pt(&self.h["eye"])
    }
    fn to_wire(&self, s: [f64; 3]) -> [f64; 3] {
        [s[0] * 10.0 + 3.0, s[1], s[2] * 10.0 - 7.0]
    }
}

#[test]
fn a_small() {
    check("a_small.json", 420, |name, a| match name {
        "craftDoor" => {
            let door = match a[0].as_str().unwrap() {
                "none" => None,
                s => Some(Door(s == "served")),
            };
            let d = door.as_ref().map(|d| d as &dyn CraftDoor<Value>);
            json!([craft_door_served(d), craft_door_presses(d, a[1].clone())])
        }
        "gameStartQuests" => {
            let s = a[0].as_str().unwrap();
            json!(game_start_quests((s != "#undefined").then_some(s)))
        }
        "keptWord" => {
            let host = Host { h: &a[0], asked: RefCell::new(vec![]) };
            let out = kept_word(&host, &a[1]);
            let started = out.as_ref().map_or(Value::Null, |s| {
                json!({ "key": s.key, "owners": s.owners, "snap": s.snap_owner, "origin": s.origin, "landing": s.landing })
            });
            json!([out.is_some(), host.asked.into_inner(), started])
        }
        _ => panic!("{name}"),
    });
}
