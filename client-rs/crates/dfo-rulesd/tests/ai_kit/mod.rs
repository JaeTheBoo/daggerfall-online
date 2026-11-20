//! What the enemy-motor tests share: the level on dfo-motor's Collider, a host that replays the JS's recorded dice,
//! and the replay of one scripted run (conformance/rulesd/ai_enemy_motor.mjs).
#![allow(dead_code)]

use std::collections::VecDeque;

use dfo_motor::collider::Collider;
use dfo_motor::terrain::HeightSource;
use dfo_rulesd::ai::enemy_motor::*;
use dfo_rulesd::ai::tactics_brain::TacticsBrain;
use serde_json::{json, Value};

use super::common::{f, num, same};

const IDENTITY: [f64; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

pub fn v3(v: &Value) -> Option<[f64; 3]> {
    (!v.is_null()).then(|| [f(&v[0]), f(&v[1]), f(&v[2])])
}

struct Slope(f64);
impl HeightSource for Slope {
    fn height_at(&self, x: f64, _z: f64) -> f64 {
        0.02 * (x - self.0)
    }
}

/// The level's buckets (`{ key: [x, y, z, ...] }`), shifted by `o`, on a Collider with the run's sloped ground.
pub fn build(buckets: &Value, o: [f64; 3], ground: Option<f64>) -> Collider {
    let mut col = match ground {
        Some(g) => Collider::with_ground(Box::new(Slope(g))),
        None => Collider::new(),
    };
    for (k, t) in buckets.as_object().unwrap() {
        let pos: Vec<f64> = t.as_array().unwrap().iter().enumerate().map(|(i, v)| f(v) + o[i % 3]).collect();
        let idx: Vec<usize> = (0..pos.len() / 3).collect();
        col.add_mesh(k, &pos, &idx, &IDENTITY, None);
    }
    col
}

/// A host that answers from the run's spec and replays the motor's recorded dice.
#[derive(Default)]
pub struct Host {
    pub rolls: VecDeque<f64>,
    pub water: Option<[f64; 2]>,
    pub caster: bool,
    pub magicka: bool,
    pub seat: Option<([f64; 3], f64)>,
    pub leader: Option<[f64; 3]>,
    pub trail: Option<Vec<[f64; 3]>>,
    pub vitals: Option<Vitals>,
    pub speed: f64,
}

impl MotorHost for Host {
    fn is_action_door(&self, key: &str) -> bool {
        key == "door"
    }
    fn can_cast_ranged_spell(&mut self) -> bool {
        self.caster
    }
    fn has_magicka_to_cast(&mut self) -> bool {
        self.magicka
    }
    fn live_speed(&mut self) -> f64 {
        self.speed
    }
    fn roll(&mut self) -> f64 {
        self.rolls.pop_front().expect("the Rust drew a motor roll the JS did not")
    }
    fn water_surface_y(&mut self, x: f64, _z: f64) -> Option<f64> {
        self.water.filter(|w| x < w[0]).map(|w| w[1])
    }
    fn vitals(&mut self) -> Option<&mut Vitals> {
        self.vitals.as_mut()
    }
    fn seat(&mut self) -> Option<([f64; 3], f64)> {
        self.seat
    }
    fn leader_feet(&mut self) -> Option<[f64; 3]> {
        self.leader
    }
    fn leader_trail(&mut self) -> Option<Vec<[f64; 3]>> {
        self.trail.clone()
    }
}

/// A value shown without serde's float writer (Cranelift builds lack the SIMD it uses).
pub fn show(v: &Value) -> String {
    match v {
        Value::Number(n) => format!("{:?}", n.as_f64().unwrap()),
        Value::Array(a) => format!("[{}]", a.iter().map(show).collect::<Vec<_>>().join(",")),
        Value::Object(o) => {
            format!("{{{}}}", o.iter().map(|(k, v)| format!("{k}:{}", show(v))).collect::<Vec<_>>().join(","))
        }
        Value::String(s) => format!("{s:?}"),
        _ => format!("{v:?}"),
    }
}

fn o3(p: Option<[f64; 3]>) -> Value {
    p.map_or(Value::Null, |p| json!([num(p[0]), num(p[1]), num(p[2])]))
}

/// enemyMotor.mjs's FIELDS, read off the Rust foe.
pub fn fields(ai: &EnemyAi, walked: bool) -> Value {
    json!([
        num(ai.feet[0]),
        num(ai.feet[1]),
        num(ai.feet[2]),
        num(ai.yaw),
        ai.moving,
        ai.detected,
        ai.in_sight,
        ai.obstacle_detected,
        ai.fall_detected,
        num(ai.give_up_timer),
        num(ai.avoid_obstacles_timer),
        o3(Some(ai.destination)),
        num(ai.search_mult),
        num(ai.vel_y),
        ai.is_grounded,
        num(ai.last_had_los_timer),
        ai.door_key,
        num(ai.landed_fall),
        ai.would_be_spawned,
        ai.has_encountered_player,
        ai.just_encountered,
        ai.can_act,
        ai.hurt_knock,
        num(ai.knockback_speed),
        num(ai.fleeing_left),
        if walked { json!(ai.walk_arrived) } else { Value::Null },
        o3(ai.predicted_target_pos),
        num(ai.stop_distance),
        num(ai.last_grounded_y),
        num(ai.dist),
        ai.following,
        ai.checking_clockwise,
        o3(Some(ai.detour_destination)),
        ai.found_door,
    ])
}

fn opts(o: &Value) -> EnemyOpts {
    let mut e = EnemyOpts::default();
    if let Some(v) = o.get("isHostile") {
        e.is_hostile = v.as_bool().unwrap();
    }
    if let Some(v) = o.get("height") {
        e.height = f(v);
    }
    if let Some(v) = o.get("seesThroughInvisibility") {
        e.sees_through_invisibility = v.as_bool().unwrap();
    }
    if let Some(v) = o.get("behaviour") {
        e.behaviour = match v.as_str().unwrap() {
            "Flying" => Behaviour::Flying,
            "Spectral" => Behaviour::Spectral,
            "Aquatic" => Behaviour::Aquatic,
            _ => Behaviour::General,
        };
    }
    if let Some(v) = o.get("mobileId") {
        e.mobile_id = f(v) as i64;
    }
    if let Some(v) = o.get("spawnDistanceType") {
        e.spawn_distance_type = f(v);
    }
    if let Some(v) = o.get("hasBowAttack") {
        e.has_bow_attack = v.as_bool().unwrap();
    }
    if let Some(v) = o.get("centreOffset") {
        e.centre_offset = Some(f(v));
    }
    e
}

fn shift(p: &Value, o: [f64; 3]) -> [f64; 3] {
    let p = v3(p).unwrap();
    [p[0] + o[0], p[1] + o[1], p[2] + o[2]]
}

/// Replays one run (`spec`, `frames`) and fails at the first frame whose state differs.
pub fn replay(spec: &Value, frames: &Value, brain_on: bool) {
    let name = spec[0].as_str().unwrap();
    let spec = &spec[1];
    let o = v3(&spec["offset"]).unwrap_or([0.0; 3]);
    let ground = (!spec["ground"].is_null() && spec.get("ground").is_some()).then(|| f(&spec["ground"]));
    let level = &super::common::cases("ai_enemy_motor_runs0.json")[0][1][0];
    let mut col = build(level, o, ground);
    let mut host = Host {
        water: spec["water"].as_bool().unwrap_or(false).then_some([-24.0 + o[0], 3.0 + o[1]]),
        caster: spec["caster"].as_bool().unwrap_or(false),
        magicka: spec["magicka"].as_bool().unwrap_or(false),
        speed: f(&spec["opts"]["liveSpeed"]),
        ..Host::default()
    };
    let mut ai = EnemyAi::new(shift(&spec["feet"], o), f(&spec["yaw"]), opts(&spec["opts"]));
    let mut brain = TacticsBrain::new(brain_on, Box::new(|| panic!("the brain drew Math.random")));
    let mut shared = f64::NAN;
    let mut tallies = 0.0;
    let mut walked = false;
    for (fi, fr) in frames.as_array().unwrap().iter().enumerate() {
        for e in fr["ev"].as_array().unwrap() {
            match e["k"].as_str().unwrap() {
                "knock" => {
                    ai.knockback_speed = f(&e["speed"]);
                    ai.knockback_dir = v3(&e["dir"]);
                }
                "flee" => {
                    let from = shift(&e["from"], o);
                    let mut cx = Cx { collider: &col, host: &mut host };
                    ai.flee(&mut cx, &mut brain, from, f(&e["seconds"]), f(&e["pace"]));
                }
                "walkTo" => {
                    walked = true;
                    ai.walk_to(shift(&e["point"], o), f(&e["pace"]));
                }
                "hostile" => {
                    let feet = (!e["feet"].is_null() && e.get("feet").is_some()).then(|| shift(&e["feet"], o));
                    ai.make_hostile_to_player(f(&e["ticks"]), feet);
                }
                "levitate" => ai.levitating = e["on"].as_bool().unwrap(),
                "openDoor" => col.remove_bucket("door"),
                "follow" => {
                    ai.follow = Some(Follow {
                        stop: e.get("stop").filter(|v| !v.is_null()).map(f),
                        leash: e.get("leash").filter(|v| !v.is_null()).map(f),
                    })
                }
                "offset" => ai.offset_origin(v3(&e["o"]).unwrap()),
                "resume" => ai.resume_live(),
                "seat" => {}
                "hostileFlag" => ai.is_hostile = e["on"].as_bool().unwrap(),
                k => panic!("unknown event {k}"),
            }
        }
        host.seat = (!fr["seat"].is_null()).then(|| (v3(&fr["seat"]["feet"]).unwrap(), f(&fr["seat"]["yaw"])));
        let player = v3(&fr["player"]).unwrap();
        host.leader = ai.follow.map(|_| player);
        host.trail =
            (!fr["trail"].is_null()).then(|| fr["trail"].as_array().unwrap().iter().map(|c| v3(c).unwrap()).collect());
        host.rolls = fr["motorRolls"].as_array().unwrap().iter().map(f).collect();
        let mut srolls: VecDeque<f64> = fr["sensesRolls"].as_array().unwrap().iter().map(f).collect();
        let mut sr = || srolls.pop_front().expect("the Rust drew a senses roll the JS did not");
        let mut tally = || tallies += 1.0;
        let s = &fr["senses"];
        let armed = &fr["armed"];
        let pick = if armed.is_null() {
            None
        } else if !armed["foe"].as_bool().unwrap() {
            Some(Target { id: 1, is_player: true, ..Target::default() })
        } else {
            Some(Target {
                id: 2,
                foe: Some(TargetBody {
                    feet: v3(&armed["feet"]).unwrap(),
                    height: Some(1.2),
                    centre_offset: Some(0.6),
                }),
                concealment: Some(Concealment { blending: true, ..Concealment::default() }),
                stealth: Some(30.0),
                ..Target::default()
            })
        };
        // The JS candidate's feet are the dummy's own array, live between the target machine's passes.
        if let (Some(t), false) = (ai.target.as_mut(), armed.is_null()) {
            if let Some(b) = t.foe.as_mut() {
                b.feet = v3(&armed["feet"]).unwrap();
            }
        }
        let mut targeting = |a: &mut EnemyAi, _: [f64; 3], _: f64| a.target = pick.clone();
        let mut senses = (!s.is_null()).then(|| Senses {
            game_minutes: f(&s["gameMinutes"]),
            player_stealth: f(&s["playerStealth"]),
            moving_less_than_half_speed: s["moving"].as_bool().unwrap(),
            player_blending: s["blending"].as_bool().unwrap(),
            player_invisible: s["invisible"].as_bool().unwrap(),
            player_shade: s["shade"].as_bool().unwrap(),
            shared_stealth: Some(&mut shared),
            tally_stealth: Some(&mut tally),
            rolls: Some(&mut sr),
            inside_dungeon_castle: s["castle"].as_bool().unwrap(),
            player_height: (!s["playerHeight"].is_null()).then(|| f(&s["playerHeight"])),
            player_unseen: s["unseen"].as_bool().unwrap(),
            targeting: if armed.is_null() { None } else { Some(&mut targeting) },
        });
        let paralyzed = fr["paralyzed"].as_bool().unwrap();
        let paused = fr["paused"].as_bool().unwrap();
        if fr["held"].as_bool().unwrap() {
            ai.hold_frame();
        } else {
            let mut cx = Cx { collider: &col, host: &mut host };
            ai.update(&mut cx, &mut brain, f(&fr["dt"]), player, senses.as_mut(), paralyzed, paused);
        }
        drop(senses);
        brain.tick(f(&fr["dt"]));
        assert!(
            host.rolls.is_empty(),
            "{name} frame {fi}: the JS drew {} motor rolls the Rust did not",
            host.rolls.len()
        );
        assert!(srolls.is_empty(), "{name} frame {fi}: the JS drew {} senses rolls the Rust did not", srolls.len());
        assert_eq!(tallies, f(&fr["tallies"]), "{name} frame {fi}: stealth tallies");
        if !fr["shot"].is_null() {
            let mut cx = Cx { collider: &col, host: &mut host };
            let clear = ai.has_clear_path_to_shoot_projectile(&mut cx, 35.0, 0.0, 0.15);
            let p = ai.predict_next_target_pos(&col, 25.0);
            let got = json!([clear, o3(p)]);
            assert!(same(&got, &fr["shot"]), "{name} frame {fi}: shot js {} rust {}", show(&fr["shot"]), show(&got));
        }
        let got = fields(&ai, walked);
        if !same(&got, &fr["s"]) {
            let want = fr["s"].as_array().unwrap();
            let diff: Vec<String> = got
                .as_array()
                .unwrap()
                .iter()
                .zip(want)
                .enumerate()
                .filter(|(_, (g, w))| !same(g, w))
                .map(|(i, (g, w))| format!("#{i} js {} rust {}", show(w), show(g)))
                .collect();
            panic!("{name} frame {fi}: {}", diff.join("; "));
        }
    }
}
