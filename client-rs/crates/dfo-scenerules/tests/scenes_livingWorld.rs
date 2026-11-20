//! The living world's scene rules against the JS: conformance/fixtures/scenerules/scenes_livingWorld.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::scenes::living_world::*;
use serde_json::{json, Value};

#[test]
fn living_world_matches_js() {
    check("scenes_livingWorld.json", 60, |name, a| match name {
        "passingPairs" => {
            let ws: Vec<Walker> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|w| Walker {
                    id: w[0].as_str().unwrap().into(),
                    x: f(&w[1]),
                    z: f(&w[2]),
                    warned_at: w[3].as_f64(),
                })
                .collect();
            Value::Array(
                passing_pairs(&ws, f(&a[1]))
                    .into_iter()
                    .map(|p| json!({ "a": p.a, "b": p.b, "warnedPool": p.warned_pool, "script": p.script, "warned": p.warned }))
                    .collect(),
            )
        }
        "fightPlaces" => {
            let armed: Vec<bool> = a[2].as_array().unwrap().iter().map(|b| b.as_bool().unwrap()).collect();
            let at = [f(&a[1][0]), f(&a[1][1])];
            Value::Array(
                fight_places(a[0].as_str().unwrap(), at, &armed)
                    .into_iter()
                    .map(|p| json!([num(p.x), num(p.z), num(p.yaw)]))
                    .collect(),
            )
        }
        "foePlaces" => {
            let at = [f(&a[1][0]), f(&a[1][1])];
            Value::Array(
                foe_places(a[0].as_str().unwrap(), at, f(&a[2]) as usize)
                    .into_iter()
                    .enumerate()
                    .map(|(i, p)| json!([num(p.x), num(p.z), num(p.yaw), format!("e1:{i}")]))
                    .collect(),
            )
        }
        _ => panic!("unknown case {name}"),
    });
}
