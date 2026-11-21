//! World of Daggerfall's spawn markers and Privateer's Hold (`dfo_scene::wod::{spawner, privateers_hold}`) against
//! src/world/worldOfDaggerfall/wodSpawner.js and wodPrivateersHold.js (conformance/portb-scene/wod.mjs). Skips without
//! the fixture.

mod sdcommon;

use dfo_scene::wod::objects::Spawner;
use dfo_scene::wod::privateers_hold::{hold_fire_lights, hold_flats, hold_model_matrix, hold_models, roll_hold_foes};
use dfo_scene::wod::spawner::{Gender, SpawnAction, WodSpawner};
use sdcommon::{eq, first_diff};
use serde_json::{json, Value};
use std::path::PathBuf;

fn rng(seed: u32) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        s as f64 / 4294967296.0
    }
}
fn same(what: &str, got: &Value, want: &Value) {
    assert!(eq(got, want), "{what}: {}", first_diff(String::new(), got, want).unwrap_or_default());
}
fn gender(g: Gender) -> &'static str {
    match g {
        Gender::Male => "male",
        Gender::Female => "female",
    }
}
fn action(a: &Option<SpawnAction>) -> Value {
    match a {
        None => Value::Null,
        Some(SpawnAction::Foe { mobile_type, hostile, allied, gender: g, yaw_deg }) => json!({
            "kind": "foe", "mobileType": mobile_type, "hostile": hostile, "allied": allied, "gender": gender(*g), "yawDeg": yaw_deg
        }),
        Some(SpawnAction::Loot { record }) => json!({"kind": "loot", "record": record}),
        Some(SpawnAction::Billboard { archive, record }) => {
            json!({"kind": "billboard", "archive": archive, "record": record})
        }
    }
}

#[test]
fn markers_and_the_hold_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/portb-scene/wod.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("no fixture portb-scene/wod.json: run `node conformance/portb-scene.fixture.mjs`; skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    for case in fx["spawner"].as_array().unwrap() {
        let s = &case[0];
        let spec = Spawner {
            spawn_type: s["spawnType"].as_i64().unwrap() as i32,
            enemy_id: s["enemyID"].as_i64().unwrap() as i32,
            quest_id: s["questID"].as_i64().unwrap() as i32,
        };
        let mut m = WodSpawner::new(spec);
        let mut r = rng(case[2].as_u64().unwrap() as u32);
        let steps: Vec<Value> = case[1]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| {
                let a = m.tick(d.as_f64().unwrap(), &mut r);
                json!([action(&a), m.active, m.spawn_finished])
            })
            .collect();
        m.on_load(250.0);
        same(&format!("spawner {case}"), &json!([steps, m.active]), &json!([case[3], case[4]]));
    }
    let h = &fx["hold"];
    let models: Vec<Value> =
        hold_models().iter().map(|m| json!([m.model_id, m.pos, m.yaw_deg, hold_model_matrix(m)])).collect();
    same("models", &json!(models), &h["models"]);
    let flats: Vec<Value> = hold_flats().iter().map(|f| json!([f.archive, f.record, f.pos, f.fire_light])).collect();
    same("flats", &json!(flats), &h["flats"]);
    let lights: Vec<Value> =
        hold_fire_lights().iter().map(|l| json!({"pos": l.pos, "range": l.range, "color": l.color})).collect();
    same("lights", &json!(lights), &h["lights"]);
    for f in h["foes"].as_array().unwrap() {
        let foes: Vec<Value> = roll_hold_foes(&mut rng(f[0].as_u64().unwrap() as u32))
            .iter()
            .map(
                |x| json!({"mobileType": x.mobile_type, "pos": x.pos, "gender": gender(x.gender), "yawDeg": x.yaw_deg}),
            )
            .collect();
        same("foes", &json!(foes), &f[1]);
    }
}
