//! The peer gathering act, the body's pure law and the blow/hurt/kill sender and receiver held to the JS: every case
//! of `conformance/fixtures/netrest/peer_law.json`.

mod common;
use common::{check, f, num};

use dfo_netrest::peer::fx::{MyFx, PeerFxPlay, PeerFxPlayer};
use dfo_netrest::peer::util::finite;
use dfo_netrest::peer::{bodies, fx, gather, riders};
use serde_json::{json, Value};

const MIN_CASES: usize = 360;

fn v3(v: &Value) -> Option<[f64; 3]> {
    v.as_array().filter(|a| a.len() == 3).map(|a| [f(&a[0]), f(&a[1]), f(&a[2])])
}
fn nums(v: &Value) -> Vec<f64> {
    v.as_array().map(|a| a.iter().map(f).collect()).unwrap_or_default()
}
fn nv3(p: [f64; 3]) -> Value {
    json!([num(p[0]), num(p[1]), num(p[2])])
}
fn opt_f(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}
fn untag(v: &Value) -> Value {
    match v {
        Value::String(s) if s == "#num:-0" => json!(-0.0),
        Value::Array(a) => Value::Array(a.iter().map(untag).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), untag(v))).collect()),
        _ => v.clone(),
    }
}
fn tool_v(t: Option<gather::GatherTool>) -> Value {
    t.map_or(Value::Null, |t| json!({"group": t.group, "templateIndex": t.template_index, "material": t.material}))
}
fn to_wire(mode: f64) -> impl Fn([f64; 3]) -> Option<Vec<f64>> {
    move |q| match mode as i32 {
        0 => Some(vec![q[0] - 1.0, q[1], q[2] + 3.0]),
        1 => None,
        _ => Some(vec![f64::NAN, 0.0, 0.0]),
    }
}

#[test]
fn peer_law() {
    check("peer_law.json", MIN_CASES, |name, args| match name {
        "gather.consts" => {
            let tools: serde_json::Map<String, Value> = ["chop", "mine", "steady", "trace"]
                .iter()
                .map(|k| (k.to_string(), tool_v(gather::gather_pose_tool(k))))
                .collect();
            json!([gather::GATHER_POSE_ACTS, gather::GATHER_POSE_BEATS, gather::PEER_GATHER_CUE_MS, gather::PEER_ACT_REACH_M,
                gather::PEER_ACT_HIGH_M, {"chop": gather::PEER_BLOW_DELAY_S, "mine": gather::PEER_BLOW_DELAY_S}, tools,
                {"chop": gather::gather_pose_strike("chop"), "mine": gather::gather_pose_strike("mine")}])
        }
        "gather.code" => json!(gather::gather_act_code(Some(&args[0]))),
        "gather.of" => {
            let s = Some(&args[0]);
            json!([gather::gather_act_of(s), gather::peer_kneeling(s), tool_v(gather::peer_gather_tool(s))])
        }
        "gather.beat" => {
            json!(gather::gather_beat_of(dfo_netrest::js::to_int32(dfo_netrest::peer::util::num(Some(&args[0])))))
        }
        "gather.swing" => {
            let mut seen = gather::GatherSeen::default();
            Value::Array(
                args[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| json!(gather::peer_gather_swing(&mut seen, Some(s))))
                    .collect(),
            )
        }
        "gather.at" => nv3(gather::peer_act_at(v3(&args[0]).unwrap(), f(&args[1]), f(&args[2]), f(&args[3]))),
        "bodies.consts" => {
            use bodies::*;
            let cad: Vec<Value> = POSE_CADENCE.iter().map(|(w, e)| json!([num(*w), e])).collect();
            json!([
                BODIES_MAX,
                BODY_GATE_STALL_MS,
                BODY_RETRY_MS,
                BODY_LINGER_MS,
                BODY_RANGE,
                dfo_netrest::peer::pace::JUMP_UNITS,
                SWAP_MARGIN,
                BODY_REBUILD_MS,
                PENDING_FRAMES,
                PEER_BLOW_MIN_S,
                PEER_BLOW_MAX_S,
                YAW_EASE,
                cad,
                SKIN_BUDGET,
                SWAP_DWELL_MS,
                SWAP_EVERY_MS,
                SPARE_MS,
                SPARE_MAX,
                BODY_SPHERE_SHARE,
                CULL_MARGIN_M,
                TURN_LEAD_FRAMES,
                TURN_LEAD_MAX,
                EFFECTS_BANK_MAX_S
            ])
        }
        "bodies.blow" => {
            let p = bodies::peer_blow_pace(opt_f(&args[0]), f(&args[1]));
            let b = bodies::peer_blow(p).map_or(Value::Null, |(s, h)| json!({"seconds": num(s), "hitAt": num(h)}));
            json!([p.map_or(Value::Null, num), b])
        }
        "bodies.lead" => num(bodies::turn_lead_margin(f(&args[0]), f(&args[1]))),
        "bodies.cadence" => json!(bodies::pose_cadence_for(f(&args[0]))),
        "bodies.d2" => num(bodies::cadence_d2(v3(&args[0]).unwrap(), v3(&args[1]).unwrap(), f(&args[2]))),
        "bodies.wolf" => json!(bodies::peer_is_wolf(Some(&args[0]))),
        "bodies.camera" => {
            bodies::peer_camera(Some(&args[0]), v3(&args[1]).unwrap(), f(&args[2]), &untag(&args[3]), &untag(&args[4]))
        }
        "bodies.view" => {
            let planes = bodies::view_planes(&nums(&args[0]), &nums(&args[1]));
            let ins: Vec<Value> = args[2]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| {
                    let s = nums(s);
                    json!(planes.as_ref().is_some_and(|p| bodies::sphere_in_view(p, s[0], s[1], s[2], s[3])))
                })
                .collect();
            json!([planes.map_or(Value::Null, |p| Value::Array(p.iter().map(|x| num(*x)).collect())), ins])
        }
        "bodies.lens" => num(bodies::lens_of(opt_f(&args[0]), f(&args[1]))),
        "fx.consts" => json!([
            fx::HIT_CLIP_FIRST,
            fx::HIT_CLIP_LAST,
            fx::FX_MIN_GAP_S,
            fx::PEER_POSE_EASE_M,
            fx::KILL_FX_SAY_M,
            fx::KILL_FX_PEER_M,
            fx::BLOW_PEER_M,
            fx::KILL_FX_RIDE_S
        ]),
        "fx.hurtClip" => json!(fx::is_hurt_clip(f(&args[0]), f(&args[1]), f(&args[2]))),
        "fx.sender" => {
            let mut me = MyFx::new();
            let mut out = Vec::new();
            for op in args[0].as_array().unwrap() {
                match op[0].as_str().unwrap() {
                    "b" => {
                        let w = op[1].as_array().map(|a| a.iter().map(f).collect::<Vec<_>>());
                        let hit = op[3].as_array().map(|h| (f(&h[0]), f(&h[1])));
                        me.note_my_blow(w.as_deref(), f(&op[2]), hit);
                    }
                    "h" => me.note_my_hurt(opt_f(&op[1])),
                    "k" => out.push(json!(me.note_my_kill(&nums(&op[1]), f(&op[2]), v3(&op[3]), f(&op[4])))),
                    _ => {
                        // mode -1: no mapping handed in
                        let tw = to_wire(f(&op[2]));
                        let tw: Option<&dyn Fn([f64; 3]) -> Option<Vec<f64>>> = (f(&op[2]) >= 0.0).then_some(&tw);
                        out.push(me.pose_fx(tw, f(&op[1])));
                    }
                }
            }
            Value::Array(out)
        }
        "fx.receiver" => {
            let mut p = PeerFxPlayer::new();
            let to_scene =
                |q: [f64; 3], fy: Option<&Value>| Some([q[0] + 1.0, q[1] + finite(fy).unwrap_or(0.0), q[2] - 2.0]);
            let mut out = Vec::new();
            for op in args[0].as_array().unwrap() {
                let mut log: Vec<Value> = Vec::new();
                match op[0].as_str().unwrap() {
                    "u" => {
                        let pose = untag(&op[2]);
                        p.update(
                            op[1].as_str().unwrap(),
                            Some(&pose),
                            v3(&op[3]),
                            f(&op[4]),
                            op[5].as_str(),
                            &to_scene,
                            f(&op[6]),
                        );
                        log.extend(p.flinches.drain(..).map(|id| json!(["flinch", id])));
                    }
                    "s" => p.splashed(v3(&op[1]).unwrap(), f(&op[2])),
                    "x" => p.forget(op[1].as_str().unwrap()),
                    _ => {
                        for q in p.frame(f(&op[1])) {
                            log.push(match q {
                                PeerFxPlay::Blow { at, blood_index, share } => {
                                    json!(["blow", nv3(at), blood_index, num(share)])
                                }
                                PeerFxPlay::Hurt { at, share } => json!(["hurt", nv3(at), num(share)]),
                                PeerFxPlay::Kill { at, kill, h } => json!(["kill", kill, nv3(at), num(h)]),
                            });
                        }
                    }
                }
                out.push(Value::Array(log));
            }
            Value::Array(out)
        }
        "riders.consts" => {
            json!([riders::CLAW_TABLE, riders::RIDER_RETRY_MS, riders::RIDER_LOOKS_KEPT, riders::RIDER_LOOK_IDLE_MS,
            riders::RIDER_PIXELS_KEPT, riders::PEER_SWING_SPEED,
            {"blow": riders::WALK_GATHER_STROKE_BLOW, "throw": riders::WALK_GATHER_STROKE_THROW}, riders::WARM_QUEUE_MAX])
        }
        "riders.ride" => json!(riders::ride_table(Some(&untag(&args[0])))),
        "riders.beast" => json!(riders::beast_table(Some(&args[0]))),
        "riders.look" => riders::sprite_look_of(Some(&args[0])).unwrap_or(Value::Null),
        "riders.hands" => {
            let h = riders::walker_hands(Some(&args[0]));
            json!({"sheathed": h.sheathed, "spellcasting": h.spellcasting, "usingBow": h.using_bow})
        }
        _ => panic!("unknown case {name}"),
    });
}
