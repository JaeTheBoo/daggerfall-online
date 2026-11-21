//! src/scenes/hostCombat.js tellCues against the JS (conformance/dfo-rulesm/a_tell.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesm::tell_cues::{BlowHold, TellBlow, TellCue, TellFoe};

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

#[test]
fn a_tell() {
    check("a_tell.json", 100, |name, args| match name {
        "noAi" => Value::Null,
        "tellCues" => {
            let blows: Vec<TellBlow> = args[0]
                .as_array()
                .unwrap()
                .iter()
                .enumerate()
                .map(|(i, b)| TellBlow {
                    id: i as u64,
                    land: f(&b["land"]),
                    feint: b["feint"].as_bool().unwrap(),
                    wind_pitch: opt(&b["windPitch"]),
                    kind: b["kind"].as_str().unwrap().into(),
                    cut: b["cut"].as_bool().unwrap(),
                })
                .collect();
            let feet = [f(&args[3][0]), f(&args[3][1]), f(&args[3][2])];
            let hearing = f(&args[4]);
            let mut cue = TellCue::default();
            let mut out = Vec::new();
            for fr in args[5].as_array().unwrap() {
                let foe = TellFoe {
                    blow: fr[1].as_u64().map(|i| &blows[i as usize]),
                    at_me: fr[2].as_bool().unwrap(),
                    mobile_type: args[1].as_i64().unwrap(),
                    quiet_voice: args[2].as_bool().unwrap(),
                    melee_seq: f(&fr[6]),
                    landed_at: opt(&fr[3]),
                    hold: match fr[4].as_str().unwrap() {
                        "no" => BlowHold::No,
                        "spent" => BlowHold::Spent,
                        _ => BlowHold::Other,
                    },
                    perfect_at: opt(&fr[5]),
                    feet,
                };
                let c = cue.step(&foe, hearing, f(&fr[0]));
                let played: Vec<Value> = c
                    .played
                    .iter()
                    .map(|p| json!([p.clip, p.at.map(num), num(p.volume), num(p.max_distance), "linear", num(p.pitch)]))
                    .collect();
                assert_eq!(c.perfect, c.played.iter().any(|p| p.clip == 433));
                out.push(json!([played, c.threat]));
            }
            Value::Array(out)
        }
        _ => panic!("unknown case {name}"),
    });
}
