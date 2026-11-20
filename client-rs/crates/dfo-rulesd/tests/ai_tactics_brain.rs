//! Holds `dfo_rulesd::ai::tactics_brain` to src/ai/tactics.js's brain: the gap-closers and the shapes case by case, and
//! conformance/rulesd/ai_tactics_brain.mjs's scripted fights replayed on the motor level, every foe's motor and brain
//! state, the boards, the poise track and the glint compared each frame.

pub mod ai_kit;
mod common;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use common::*;
use dfo_actors::ai::tells::{Revenant, TellFoe};
use dfo_motor::collider::Collider;
use dfo_rulesd::ai::enemy_motor::*;
use dfo_rulesd::ai::tactics_brain::*;
use serde_json::{json, Value};

fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}

fn level() -> Collider {
    ai_kit::build(&cases("ai_enemy_motor_runs0.json")[0][1][0], [0.0; 3], None)
}

/// The JS entity, as the motor and the brain read it.
fn vitals(e: &Value, weight: f64, flying: bool) -> Vitals {
    let rev = &e["revenant"];
    let sig = &rev["sigBlow"];
    let bout = &e["bout"];
    Vitals {
        health: f(&e["health"]),
        max_health: f(&e["maxHealth"]),
        mobile_type: f(&e["mobileType"]) as i64,
        level: e.get("level").map(f),
        kind_weight: weight,
        kind_flying: flying,
        tell: TellFoe {
            elite_foe: b(&e["eliteFoe"]),
            champion: e["champion"].as_str().map(Into::into),
            revenant: (!rev.is_null()).then(|| Revenant { rank: rev.get("rank").map(f), ..Revenant::default() }),
            max_health: f(&e["maxHealth"]),
            health_mult: f64::NAN,
            ..TellFoe::default()
        },
        closes: b(&rev["edge"]["closes"]),
        sig_blow: (!sig.is_null()).then(|| SigBlow {
            kind: sig["kind"].as_str().unwrap().into(),
            iron: b(&sig["iron"]),
            color: ai_kit::v3(&sig["color"]),
            mult: f(&sig["mult"]),
            wind_pitch: Some(f(&sig["windPitch"])),
            cooldown: (f(&sig["cooldown"][0]), f(&sig["cooldown"][1])),
        }),
        bout: (!bout.is_null()).then(|| Bout {
            id: bout["id"].as_str().unwrap().into(),
            side: f(&bout["side"]) as i32,
            ..Bout::default()
        }),
        ..Vitals::default()
    }
}

fn stub(feet: &Value) -> EnemyAi {
    EnemyAi::new(ai_kit::v3(feet).unwrap(), 0.0, EnemyOpts::default())
}

fn strs(v: Vec<&str>) -> Value {
    json!(v)
}

#[test]
fn laws_match_js() {
    let col = level();
    let mut host = ai_kit::Host::default();
    let brain = TacticsBrain::new(true, Box::new(|| panic!("a law drew Math.random")));
    check("ai_tactics_brain.json", 600, |name, a| {
        let cx = Cx { collider: &col, host: &mut host };
        match name {
            "gapCloses" => {
                let ai = stub(&a[0]);
                let v = Vitals { kind_flying: b(&a[6]), mobile_type: f(&a[5]) as i64, ..Vitals::default() };
                json!(gap_closes(&ai, &cx, a[1].as_str().unwrap(), f(&a[2]), f(&a[3]), f(&a[4]), Some(&v)))
            }
            "blowPool" => {
                let ai = stub(&a[0]);
                let v = vitals(&a[1], 0.0, b(&a[6]));
                strs(brain.blow_pool(&ai, &cx, Some(&v), f(&a[2]), b(&a[3]), f(&a[4]), f(&a[5])))
            }
            "signatureReaches" => {
                let mut ai = stub(&a[0]);
                ai.in_sight = b(&a[6]);
                let v = Vitals { kind_flying: b(&a[8]), mobile_type: f(&a[7]) as i64, ..Vitals::default() };
                let (kind, near) = (a[1].as_str().unwrap(), b(&a[3]));
                json!(brain.signature_reaches(&ai, &cx, Some(&v), kind, f(&a[2]), near, f(&a[4]), f(&a[5])))
            }
            "aimsShots" => {
                let mut ai = stub(&json!([0, 0, 0]));
                ai.has_bow_attack = b(&a[1]);
                json!(aims_shots(&ai, Some(&vitals(&a[0], 0.0, false))))
            }
            "tellTaken" => {
                let opt = |v: &Value| (!v.is_null()).then(|| f(v));
                let v = Vitals { stagger_until: opt(&a[0]), overreach_until: opt(&a[1]), ..Vitals::default() };
                let now = f(&a[2]);
                json!([
                    staggered_now(Some(&v), now),
                    overreached_now(Some(&v), now),
                    num(tell_taken_mult(Some(&v), now))
                ])
            }
            _ => panic!("unknown case {name}"),
        }
    });
}

fn o3(p: [f64; 3]) -> Value {
    json!([num(p[0]), num(p[1]), num(p[2])])
}
fn on(x: Option<f64>) -> Value {
    x.map_or(Value::Null, num)
}

/// ai_tactics_brain.mjs's MOTOR.
fn motor(ai: &EnemyAi) -> Value {
    json!([
        num(ai.feet[0]),
        num(ai.feet[1]),
        num(ai.feet[2]),
        num(ai.yaw),
        ai.moving,
        ai.detected,
        ai.in_sight,
        num(ai.give_up_timer),
        o3(ai.destination),
        num(ai.vel_y),
        ai.can_act,
        num(ai.fleeing_left),
        num(ai.dist),
        num(ai.avoid_obstacles_timer),
    ])
}

/// ai_tactics_brain.mjs's BRAIN; `base` turns a bout-mate's id back into its place in the fight.
fn brain_of(ai: &EnemyAi, base: u64) -> Value {
    let s = ai.tac.as_deref();
    let key = |k: Option<Key>| match k {
        None => Value::Null,
        Some(Key::Local) => json!("local"),
        Some(Key::Id(id)) => json!(id - base - 1),
    };
    let io = &ai.io;
    json!([
        s.map(|s| s.state.clone()),
        s.map(|s| s.kind),
        key(s.and_then(|s| s.key)),
        s.and_then(|s| s.blow.as_ref()).map(|t| json!([
            t.b.kind,
            num(t.b.land),
            t.feint,
            t.b.guard,
            num(t.b.yaw),
            num(t.b.origin[1])
        ])),
        io.strike,
        io.shoot,
        io.aim_ready,
        match io.blow_hold {
            Hold::None => json!(false),
            Hold::Held => json!(true),
            Hold::Cancel => json!("cancel"),
            Hold::Spent => json!("spent"),
        },
        io.blow_verdict,
        on(io.blow_mult),
        io.blow_swing,
        num(ai.stagger_until),
        num(ai.overreach_until),
        ai.tac_dir.map(|d| json!([num(d[0]), num(d[1])])),
        num(ai.tac_speed),
        io.blow_shot.map(|s| json!([num(s.yaw), num(s.at)])),
        on(io.blow_landed_at),
        on(s.map(|s| s.blow_ready)),
    ])
}

/// Fails at the first slot that differs, naming every one that does.
fn hold(what: &str, got: &Value, want: &Value) {
    if same(got, want) {
        return;
    }
    let diff: Vec<String> = match (got.as_array(), want.as_array()) {
        (Some(g), Some(w)) if g.len() == w.len() => g
            .iter()
            .zip(w)
            .enumerate()
            .filter(|(_, (g, w))| !same(g, w))
            .map(|(i, (g, w))| format!("#{i} js {} rust {}", ai_kit::show(w), ai_kit::show(g)))
            .collect(),
        _ => vec![format!("js {} rust {}", ai_kit::show(want), ai_kit::show(got))],
    };
    panic!("{what}: {}", diff.join("; "));
}

struct Foe {
    ai: EnemyAi,
    host: ai_kit::Host,
    weight: f64,
}

/// Replays one fight on `brain`, whose die pops `dice`.
fn fight(file: &str, base: u64, brain: &mut TacticsBrain, dice: &Rc<RefCell<VecDeque<f64>>>) {
    let case = &cases(file)[0];
    let (name, spec, frames) = (case[1][0].as_str().unwrap(), &case[1][1], case[2].as_array().unwrap());
    brain.reset();
    let col = level();
    let boutish = !spec["bout"].is_null();
    let mut foes: Vec<Foe> = spec["foes"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(i, fs)| {
            let max = fs.get("maxHealth").map_or(60.0, f);
            let mut e = json!({ "health": max, "maxHealth": max, "mobileType": fs["mt"], "level": fs.get("level").cloned().unwrap_or(json!(12)) });
            if let Some(extra) = fs["ent"].as_object() {
                for (k, v) in extra {
                    e[k] = v.clone();
                }
            }
            let weight = f(&fs["weight"]);
            let host = ai_kit::Host {
                speed: 50.0,
                vitals: Some(vitals(&e, weight, b(&fs["flying"]))),
                ..ai_kit::Host::default()
            };
            let opts = EnemyOpts { height: 1.8, has_bow_attack: b(&fs["bow"]), ..EnemyOpts::default() };
            let mut ai = EnemyAi::new(ai_kit::v3(&fs["feet"]).unwrap(), f(&fs["yaw"]), opts);
            ai.id = base + i as u64 + 1;
            if !boutish {
                ai.make_hostile_to_player(200.0, ai_kit::v3(&spec["player"]));
            }
            Foe { ai, host, weight }
        })
        .collect();
    let poise_hit = spec.get("poiseHit").map_or(30.0, f);
    for (fi, fr) in frames.iter().enumerate() {
        let at = |what: &str| format!("{name} frame {fi}: {what}");
        let player = ai_kit::v3(&fr["player"]).unwrap();
        brain.note_local_player(Some(player), ai_kit::v3(&fr["fwd"]));
        *dice.borrow_mut() = fr["dice"].as_array().unwrap().iter().map(f).collect();
        let mut srolls: VecDeque<f64> = fr["sensesRolls"].as_array().unwrap().iter().map(f).collect();
        for i in 0..foes.len() {
            let x = &fr["foes"][i];
            let fs = &spec["foes"][i];
            let mate = (boutish && foes.len() == 2).then(|| {
                let o = &foes[1 - i];
                Target {
                    id: o.ai.id,
                    foe: Some(TargetBody { feet: o.ai.feet, height: Some(1.8), centre_offset: Some(0.9) }),
                    bout: o.host.vitals.as_ref().and_then(|v| v.bout.clone()),
                    ..Target::default()
                }
            });
            let Foe { ai, host, weight } = &mut foes[i];
            let h = &x["host"];
            if let Some(n) = h.get("swung") {
                ai.io.swung += 1.0;
                assert_eq!(ai.io.swung, f(n), "{}", at("swung"));
            }
            if let Some(n) = h.get("shot") {
                ai.io.shot += 1.0;
                assert_eq!(ai.io.shot, f(n), "{}", at("shot"));
            }
            if h.get("want").is_some() {
                ai.io.want_aimed = true;
            }
            if let Some(hp) = h.get("health") {
                host.vitals.as_mut().unwrap().health = f(hp);
            }
            if let Some(want) = h.get("struck") {
                let mut cx = Cx { collider: &col, host };
                let got = brain.windup_struck(ai, &mut cx, *weight, poise_hit);
                hold(&at(&format!("foe {i} struck")), &json!(got), want);
            }
            if let Some(want) = h.get("roar") {
                let mut cx = Cx { collider: &col, host };
                hold(&at(&format!("foe {i} roar")), &json!(brain.begin_roar(ai, &mut cx, 1.5)), want);
            }
            if h.get("knock").is_some() {
                ai.knockback_speed = 8.0;
                ai.knockback_dir = Some([1.0, 0.0, 0.0]);
            }
            host.rolls = x["motorRolls"].as_array().unwrap().iter().map(f).collect();
            // The JS bout-mate is the other foe itself, read live.
            if ai.target.is_some() {
                ai.target = mate.clone();
            }
            let mut targeting = |a: &mut EnemyAi, _: [f64; 3], _: f64| a.target = mate.clone();
            let mut shared = f64::NAN;
            let mut sr = || srolls.pop_front().expect("the Rust drew a senses roll the JS did not");
            let mut senses = Senses {
                game_minutes: (fi / 40) as f64,
                player_stealth: 20.0,
                moving_less_than_half_speed: false,
                player_blending: false,
                player_invisible: false,
                player_shade: false,
                shared_stealth: Some(&mut shared),
                tally_stealth: None,
                rolls: Some(&mut sr),
                inside_dungeon_castle: false,
                player_height: None,
                player_unseen: false,
                targeting: if boutish { Some(&mut targeting) } else { None },
            };
            let paralyzed = fs["paralyzed"].as_array().is_some_and(|p| p.iter().any(|v| f(v) == fi as f64));
            let mut cx = Cx { collider: &col, host };
            ai.update(&mut cx, brain, 1.0 / 60.0, player, Some(&mut senses), paralyzed, false);
            drop(senses);
            assert!(
                host.rolls.is_empty(),
                "{}",
                at(&format!("foe {i}: the JS drew {} more motor rolls", host.rolls.len()))
            );
            hold(&at(&format!("foe {i} motor")), &motor(ai), &x["m"]);
            let mut want_b = x["b"].clone();
            if want_b[7].is_null() {
                want_b[7] = json!(false);
            }
            // `s.blowReady` is undefined until a first wind-up; read as `?? 0`, the Rust's 0.
            if want_b[17].is_null() && !want_b[0].is_null() {
                want_b[17] = json!(0);
            }
            hold(&at(&format!("foe {i} brain")), &brain_of(ai, base), &want_b);
            let v = host.vitals.as_ref().unwrap();
            hold(
                &at(&format!("foe {i} ent")),
                &json!([num(v.health), on(v.stagger_until), on(v.overreach_until)]),
                &x["ent"],
            );
        }
        brain.tick(1.0 / 60.0);
        assert!(dice.borrow().is_empty(), "{}", at(&format!("the JS drew {} more dice", dice.borrow().len())));
        assert!(srolls.is_empty(), "{}", at("the JS drew more senses rolls"));
        let tokens = json!([
            brain.tokens_out(Key::Local, "melee"),
            brain.tokens_out(Key::Local, "ranged"),
            brain.tokens_out(Key::Local, "waiting"),
            brain.boards_held(),
        ]);
        hold(&at("tokens"), &tokens, &fr["tokens"]);
        let track: Vec<Value> = foes
            .iter()
            .map(|x| {
                brain
                    .poise_track(&x.ai)
                    .map_or(Value::Null, |t| json!({ "state": t.state, "fill": num(t.fill), "word": t.word }))
            })
            .collect();
        hold(&at("track"), &json!(track), &fr["track"]);
        let glint: Vec<Value> =
            foes.iter().map(|x| brain.foe_glint(&x.ai, false).map_or(Value::Null, |g| json!(g.map(num)))).collect();
        hold(&at("glint"), &json!(glint), &fr["glint"]);
    }
}

#[test]
fn fights_match_js() {
    let dice: Rc<RefCell<VecDeque<f64>>> = Rc::default();
    let d = dice.clone();
    // One brain for every fight: the JS clock and the live marks are module state no reset clears.
    let mut brain = TacticsBrain::new(
        true,
        Box::new(move || d.borrow_mut().pop_front().expect("the Rust drew a die the JS did not")),
    );
    for i in 0..6 {
        fight(&format!("ai_tactics_brain_fight{i}.json"), 10 * i, &mut brain, &dice);
    }
}
