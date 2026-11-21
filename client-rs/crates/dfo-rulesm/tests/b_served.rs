//! src/scenes/gsBlowHost.js servedSwings and servedSwingHeld, hostCombat.js zeroDamageHitSound, against the JS
//! (conformance/dfo-rulesm/b_served.mjs).
mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesm::served_swings::{swing_zero_sound, zero_damage_hit_sound, ReachedFoe, ServedSwings, SoundAt};

fn opt(v: &Value) -> Option<f64> {
    v.as_f64()
}

/// The hand: whether it holds an item, and its swing clip as the fixture's swingSoundFor gave it.
fn hand(w: &Value, clip: &Value) -> (bool, i32) {
    (!w.is_null(), clip.as_i64().unwrap() as i32)
}

fn sound(s: Option<(i32, SoundAt)>) -> Value {
    s.map_or(
        Value::Null,
        |(sound, at)| json!({ "sound": sound, "at": if at == SoundAt::Enemy { "enemy" } else { "player" } }),
    )
}

#[test]
fn b_served() {
    check("b_served.json", 400, |name, args| match name {
        "zeroDamageHitSound" => {
            // claws are an item that swings as a fist; a null hand is none
            let (a, p, r) = (args[1].as_bool().unwrap(), args[2].as_bool().unwrap(), f(&args[3]));
            let (has, clip) = hand(&args[0], &args[4]);
            sound(zero_damage_hit_sound(has, clip, a, p, r))
        }
        "servedSwings" => {
            let from_server = args[0].as_bool().unwrap();
            let listed: Vec<u64> = args[2].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
            let foes: Vec<ReachedFoe> = args[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| {
                    let id = v["id"].as_u64().unwrap();
                    ReachedFoe {
                        id,
                        led_held: v["held"].as_bool().unwrap(),
                        own_from: v.get("_ownFrom").is_some_and(|o| !o.is_null()),
                        room_foe: v["room"].as_bool().unwrap(),
                        enc_id: opt(&v["_encId"]),
                        gs: opt(&v["_gs"]),
                        sur_i: opt(&v["_surI"]),
                        index: listed.iter().position(|&l| l == id).map_or(-1.0, |p| p as f64),
                    }
                })
                .collect();
            let mut pass = ServedSwings::default();
            let mut out = Vec::new();
            for p in args[3].as_array().unwrap() {
                let reach: Vec<ReachedFoe> = p[1]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|i| foes.iter().find(|f| f.id == i.as_u64().unwrap()).unwrap().clone())
                    .collect();
                let got = pass.swing(&reach, from_server, f(&p[0]));
                let hits: Vec<Value> =
                    got.iter().map(|h| json!([h.foe, if h.served { 0 } else { 3 }, h.served])).collect();
                let sent: Vec<u64> = got.iter().filter(|h| h.led).map(|h| h.foe).collect();
                let held: Vec<bool> = foes.iter().map(|f| pass.held(f.id)).collect();
                let (has, clip) = hand(&p[4], &p[5]);
                let zero: Vec<Value> = foes
                    .iter()
                    .map(|fo| sound(swing_zero_sound(&pass, fo.id, has, clip, p[3].as_bool().unwrap(), f(&p[2]))))
                    .collect();
                out.push(json!([hits, sent, held, zero]));
            }
            // the kept swings by key, in the probe's order
            let order = ["x3", "x0", "x17", "x2.5", "x5", "x99", "l-1", "l0", "l1", "l2", "l3", "l4", "l5", "l12"];
            let kept: Vec<Value> = order
                .iter()
                .filter_map(|k| {
                    let c = pass.kept().iter().filter(|s| s.key == *k).count();
                    (c > 0).then(|| json!([k, c]))
                })
                .collect();
            out.push(Value::Array(kept));
            Value::Array(out)
        }
        _ => panic!("unknown case {name}"),
    });
}
