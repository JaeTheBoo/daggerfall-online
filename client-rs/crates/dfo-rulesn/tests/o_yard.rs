//! The shipmaster's window's pages, against the JS (conformance/dfo-rulesn/o_yard.mjs).
mod common;

use common::{check, f};
use dfo_rulesn::yard_pages::{yard_page, YardShip, YardWorld};
use dfo_tail::yards::shipyard::Skills;
use serde_json::Value;

fn opt(v: &Value) -> Option<Value> {
    (!v.is_null()).then(|| v.clone())
}

#[test]
fn yard_pages_match_js() {
    check("o_yard.json", 100, |_, a| {
        let view = &a[0];
        let ships: Vec<YardShip> = a[2]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| YardShip {
                row: s["row"].clone(),
                rec: opt(&s["rec"]),
                at: s["where"].as_str().unwrap().into(),
                boat: s["boat"] == true,
                hold: f(&s["hold"]),
                ashore: f(&s["ashore"]),
                aboard: f(&s["aboard"]),
                cabin: f(&s["cabin"]),
                crossed: s["crossed"] == true,
                hands: s["hands"].as_array().unwrap().clone(),
                away: s["away"].as_array().unwrap().iter().map(f).collect(),
                yard: opt(&s["yard"]),
                refit: opt(&s["refit"]),
            })
            .collect();
        let w = &a[3];
        let world = YardWorld {
            gold: w["gold"].clone(),
            skills: Skills { mercantile: f(&w["skills"]["mercantile"]), personality: f(&w["skills"]["personality"]) },
            law: Default::default(),
            sailing: w["sailing"] == true,
            sea: w["sea"] == true,
            recruits: w["recruits"].as_array().unwrap().clone(),
            slots: w["slots"].as_array().unwrap().iter().map(f).collect(),
            wait: w["wait"].clone(),
        };
        yard_page(&a[1], &view["page"], view.get("uid"), &ships, &world).unwrap_or(Value::Null)
    });
}
