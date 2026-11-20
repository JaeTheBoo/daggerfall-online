//! src/systems/naval/shotKinds.js: the fire chance, the rig's fire and the next load, against the JS.

mod common;
mod netkit;

use dfo_rulesd::systems::naval::shot_kinds::{next_shot, shot_code, shot_fire_chance, shot_rig_fire};
use netkit::f;
use serde_json::json;

#[test]
fn naval_shots() {
    common::check("sys_naval_shots.json", 150, |name, args| {
        let s = args[0].as_str();
        match name {
            "code" => json!(s.and_then(shot_code)),
            "rigFire" => json!(shot_rig_fire(s)),
            "next" => json!(next_shot(s.unwrap_or(""), f(args, 1))),
            "fire" => common::num(shot_fire_chance(s, f(args, 1), f(args, 2))),
            _ => panic!("unknown case {name}"),
        }
    });
}
