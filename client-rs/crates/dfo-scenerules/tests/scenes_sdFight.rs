//! The Remnant's fight reads of src/scenes/superDungeon against the JS: conformance/fixtures/scenerules/scenes_sdFight.json.

mod common;

use common::{check, f, num};
use dfo_events::super_dungeon::fight::SdFightState;
use dfo_scenerules::scenes::super_dungeon::{sd_arena_read::*, sd_remnant::*};
use serde_json::{json, Value};

/// The fixture's tagged -0 back as a number, so serde reads the state.
fn untag(v: &Value) -> Value {
    match v {
        Value::String(_) if common::tagged(v).is_some() => json!(f(v)),
        Value::Array(a) => Value::Array(a.iter().map(untag).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), untag(x))).collect()),
        _ => v.clone(),
    }
}
fn st(v: &Value) -> SdFightState {
    serde_json::from_value(untag(v)).expect("a fight state")
}
fn pose(p: SdPose) -> Value {
    json!({ "x": num(p.x), "z": num(p.z), "yw": num(p.yw), "sink": num(p.sink), "shown": p.shown })
}

#[test]
fn scenes_sd_fight_matches_js() {
    check("scenes_sdFight.json", 1500, |name, a| match name {
        "sdTellsAt" => json!(sd_tells_at(&st(&a[0]), f(&a[1]) as i32, f(&a[2]))),
        "sdDialHandAt" => {
            let [turn, look] = sd_dial_hand_at(&st(&a[0]), f(&a[1]) as i32, f(&a[2]));
            json!([num(turn), num(look)])
        }
        "sdRibLampsLit" => json!(sd_rib_lamps_lit(&st(&a[0]), f(&a[1]))),
        "heartsOpenAt" => json!(hearts_open_at(&st(&a[0]), f(&a[1]))),
        "remnantOpenAt" => json!(remnant_open_at(&st(&a[0]), f(&a[1]))),
        "remnantPose" => pose(remnant_pose(&st(&a[0]), f(&a[1]))),
        "echoPose" => pose(echo_pose(&st(&a[0]), f(&a[1]) as usize, f(&a[2]))),
        "sdPerilAt" => {
            let yaw = (!a[4].is_null()).then(|| f(&a[4]));
            match sd_peril_at(&st(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), yaw, a[5] == json!(true)) {
                None => Value::Null,
                Some(p) => json!({
                    "name": p.name,
                    "t": num(p.t),
                    "now": p.now,
                    "color": p.color.map(num),
                    "arrow": p.arrow.map(num),
                    "way": p.way.map(|w| json!({ "dir": w.dir.map(num), "m": num(w.m) })),
                    "jump": p.jump,
                }),
            }
        }
        "sdTint" => json!(sd_tint(a[0].as_str().unwrap(), a[1].as_str()).map(num)),
        _ => panic!("unknown case {name}"),
    });
}
