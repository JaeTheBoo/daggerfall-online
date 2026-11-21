//! The crime response, against the JS (conformance/dfo-rulesaa/b_spawn.mjs): the same dice, asks and stands in the
//! same order, ending on the same roster.
mod common;

use common::replay::{ee, pool, roster, shown, v3, Replay};
use common::{check, f};
use dfo_actors::player::doors::Door;
use dfo_rulesaa::spawn::{make_npc_guards_into_enemies, spawn_city_guards, Interior};
use serde_json::{json, Value};

fn interior(v: &Value) -> Option<Interior> {
    v.as_object().map(|o| Interior {
        doors: o["doors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| {
                let m: Vec<f64> = d["matrix"].as_array().unwrap().iter().map(f).collect();
                Door {
                    matrix: m.try_into().unwrap(),
                    centre: v3(&d["centre"]),
                    normal: v3(&d["normal"]),
                    size: v3(&d["size"]),
                }
            })
            .collect(),
        origin: v3(&o["origin"]),
        eligible: o["eligible"] == true,
    })
}

#[test]
fn spawn_law_matches_js() {
    check("b_spawn.json", 300, |name, a| {
        let (args, ev) = (&a[0], a[1].as_array().unwrap());
        let mut host = Replay { ev, at: 0, fov: f(&args["fov"]) };
        let mut watch = roster(&args["before"]);
        let (feet, fwd, people) = (v3(&args["feet"]), v3(&args["fwd"]), pool(&args["pool"]));
        let answer = if name == "make" {
            json!(make_npc_guards_into_enemies(&mut watch, &mut host, &people, Some(feet)))
        } else {
            let inside = interior(&args["interior"]);
            let immediate = args["immediate"] == true;
            spawn_city_guards(&mut watch, &mut host, immediate, feet, fwd, &people, inside.as_ref(), ee(&args["ee"]));
            Value::Null
        };
        host.done();
        json!({ "answer": answer, "after": shown(&watch) })
    });
}
