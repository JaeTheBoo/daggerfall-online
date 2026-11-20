//! The peer pace, indoor floor, arrival door, range, effects choice and climb held to the JS: every case of
//! `conformance/fixtures/netrest/peer_small.json`.

mod common;
use common::{check, f, num};

use std::collections::HashSet;

use dfo_netrest::peer::arrival::{PeerArrival, Placed, ARRIVALS_A_FRAME};
use dfo_netrest::peer::{climb, effects, indoor, pace, range};
use serde_json::{json, Value};

const MIN_CASES: usize = 800;

fn opt_f(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}
fn v3(v: &Value) -> Option<[f64; 3]> {
    v.as_array().filter(|a| a.len() == 3).map(|a| [f(&a[0]), f(&a[1]), f(&a[2])])
}
fn placed(v: &Value) -> Vec<Placed> {
    v.as_array()
        .map(|a| a.iter().map(|p| Placed { id: p["id"].as_str().unwrap_or("").into(), at: v3(&p["at"]) }).collect())
        .unwrap_or_default()
}
fn sorted(s: &HashSet<String>) -> Value {
    let mut v: Vec<_> = s.iter().cloned().collect();
    v.sort();
    json!(v)
}
fn nopt(x: Option<f64>) -> Value {
    x.map_or(Value::Null, num)
}
/// Fixture objects carry -0 as a tag; the rules read the number.
fn untag(v: &Value) -> Value {
    match v {
        Value::String(s) if s == "#num:-0" => json!(-0.0),
        Value::Array(a) => Value::Array(a.iter().map(untag).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), untag(v))).collect()),
        _ => v.clone(),
    }
}

#[test]
fn peer_small() {
    check("peer_small.json", MIN_CASES, |name, args| {
        let a = |i: usize| untag(&args[i]);
        match name {
            "pace.consts" => json!([pace::JUMP_UNITS]),
            "pace.step" => {
                let to = v3(&args[2]).unwrap_or([f64::NAN; 3]);
                num(pace::step_peer_pace(f(&args[0]), v3(&args[1]), to, f(&args[3])))
            }
            "indoor.of" => nopt(indoor::indoor_floor_of(opt_f(&args[0]), f(&args[1]))),
            "indoor.with" => nopt(indoor::with_indoor_floor(opt_f(&args[0]), f(&args[1]))),
            "indoor.sceneY" => num(indoor::indoor_scene_y(Some(&a(0)), opt_f(&args[1]), f(&args[2]))),
            "indoor.keep" => indoor::keep_indoor_floor(&a(0), Some(&a(1))),
            "arrival.run" => {
                let mut door = PeerArrival::new();
                let frames = args[0].as_array().unwrap();
                Value::Array(
                    frames
                        .iter()
                        .map(|fr| {
                            door.on = fr[2].as_bool().unwrap_or(true);
                            door.a_frame = f(&fr[3]);
                            let mut gone = HashSet::new();
                            let out = door.admit(&placed(&fr[0]), v3(&fr[1]), Some(&mut gone));
                            json!([out, sorted(&gone), door.size()])
                        })
                        .collect(),
                )
            }
            "range.consts" => {
                json!([range::PEER_RANGE_TIERS, range::PEER_RANGE_DEFAULT, range::PEER_RANGE_HOLD, ARRIVALS_A_FRAME])
            }
            "range.of" => num(range::peer_range_of(args[0].as_f64().or_else(|| common::tagged(&args[0])))),
            "range.run" => {
                let mut r = range::PeerRange::new();
                Value::Array(
                    args[0]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|fr| {
                            let crowd = placed(&fr[0]);
                            let mates: HashSet<String> =
                                fr[4].as_array().unwrap().iter().map(|m| m.as_str().unwrap().to_string()).collect();
                            let out = r
                                .cut(&crowd, fr[1].as_bool().unwrap(), v3(&fr[2]), f(&fr[3]), &|id| mates.contains(id));
                            let shows: Vec<bool> = crowd.iter().map(|p| r.shows(&p.id)).collect();
                            json!([out, shows, sorted(r.held()), r.live()])
                        })
                        .collect(),
                )
            }
            "range.drawn" => {
                let crowd = placed(&args[0]);
                let mates: Vec<&str> = args[3].as_array().unwrap().iter().filter_map(Value::as_str).collect();
                let was: HashSet<String> =
                    args[4].as_array().unwrap().iter().map(|m| m.as_str().unwrap().to_string()).collect();
                sorted(&range::range_drawn(
                    &crowd,
                    v3(&args[1]),
                    f(&args[2]),
                    &|id| mates.contains(&id),
                    Some(&was),
                    f(&args[5]),
                ))
            }
            "effects.consts" => json!([effects::KILL_FX_NEAR_M]),
            "effects.of" => json!(effects::kill_fx_others_of(Some(&args[0]))),
            "effects.shown" => json!(effects::others_effect_shown(Some(&args[0]), v3(&args[1]), v3(&args[2]))),
            "climb.consts" => {
                json!([{"HANG": climb::HANG, "FACE": climb::FACE, "MOVE": climb::MOVE}, climb::PEER_CUE_MS,
                climb::PEER_RHYTHM_MS, climb::PEER_MOVE_DUR])
            }
            "climb.pose" => {
                let s = a(0);
                json!([climb::peer_climbing(Some(&s)), climb::peer_body_yaw(Some(&s)), climb::peer_moving(Some(&s))])
            }
            "climb.cues" => {
                let c = climb::peer_climb_cues(f(&args[0]) as i32, f(&args[1]) as i32);
                Value::Array(c.into_iter().map(|(s, v)| json!([s, num(v)])).collect())
            }
            "climb.move" => climb::peer_move(
                args[0].as_str().unwrap(),
                v3(&args[1]).unwrap(),
                v3(&args[2]).unwrap(),
                opt_f(&args[3]),
                f(&args[4]),
            )
            .to_value(),
            "climb.track" => {
                let mut tr = climb::PeerClimbTrack::new();
                Value::Array(
                    args[0]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|s| {
                            let shown = untag(&s[0]);
                            tr.input(Some(&shown), v3(&s[1]), f(&s[2]), f(&s[3]), f(&s[4])).unwrap_or(Value::Null)
                        })
                        .collect(),
                )
            }
            _ => panic!("unknown case {name}"),
        }
    });
}
