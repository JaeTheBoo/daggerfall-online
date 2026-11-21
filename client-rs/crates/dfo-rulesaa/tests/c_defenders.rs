//! The town's defenders and the villain hunt, against the JS (conformance/dfo-rulesaa/c_defenders.mjs).
mod common;

use common::replay::{ee, pool, roster, shown, v3, Replay};
use common::{check, f};
use dfo_rulesaa::spawn::{hunt_guard, spawn_city_guards, stand_defender, summon_defenders, RaidStand};
use serde_json::{json, Value};

#[test]
fn defenders_match_js() {
    check("c_defenders.json", 280, |name, a| {
        let (args, ev) = (&a[0], a[1].as_array().unwrap());
        let mut host = Replay { ev, at: 0, fov: f(&args["fov"]) };
        let mut w = roster(&args["before"]);
        let (feet, fwd, people) = (v3(&args["feet"]), v3(&args["fwd"]), pool(&args["pool"]));
        let threats: Vec<[f64; 3]> = args["threats"].as_array().unwrap().iter().map(v3).collect();
        let flags = ee(&args["ee"]);
        let answer = match name {
            "summon" => json!(summon_defenders(&mut w, &mut host, Some(feet), fwd, &people, &threats, flags).came),
            "stand" => {
                let band = (f(&args["band"][0]), f(&args["band"][1]));
                match stand_defender(&mut w, &mut host, Some(feet), fwd, &threats, band, flags) {
                    RaidStand::Recalled(..) => json!("back"),
                    RaidStand::Minted(true) => json!(true),
                    RaidStand::Minted(false) | RaidStand::None => Value::Null,
                }
            }
            "hunt" => json!(hunt_guard(&mut w, &mut host, feet, fwd, f(&args["level"])) == Some(true)),
            "dismiss" => json!(w.dismiss_defenders()),
            "frighten" => json!(w.frighten().len()),
            "crimeSpawn" => {
                spawn_city_guards(&mut w, &mut host, true, feet, fwd, &people, None, flags);
                Value::Null
            }
            _ => unreachable!(),
        };
        host.done();
        json!({ "answer": answer, "after": shown(&w), "defenders": w.defender_count(), "standing": w.any_watch_standing(),
            "active": w.active_count() })
    });
}
