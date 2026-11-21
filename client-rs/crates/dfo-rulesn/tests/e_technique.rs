//! The technique key's runner, against the JS (conformance/dfo-rulesn/e_technique.mjs): the frames the JS ran, replayed
//! through `TechRunner` with dfo-combat's refusal, cooldowns and blow, and execute's swing and leap as the fixture's
//! host makes them (the strike taken or not; the leap's launch always refused).
mod common;

use common::{check, f};
use dfo_combat::technique::aim::{swing_blow, Cam};
use dfo_combat::technique::roster::{Mech, Technique, TECHNIQUES};
use dfo_combat::technique::runner::{
    ready_again_text, refusal, technique_fatigue, technique_name, Cooldowns, Hand, MotorFlags, RefusalInput,
};
use dfo_rulesn::technique_run::{AimOut, HandKey, TechRunner};
use serde_json::{json, Value};

fn tech(id: &str) -> &'static Technique {
    TECHNIQUES.iter().find(|t| t.id == id).unwrap()
}
fn hand(h: &HandKey) -> Hand<'static> {
    Hand { tech: tech(&h.id), value: 20.0, known: h.item != 2, signature: None, en: None }
}
fn v3(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])])
}

#[test]
fn runner_matches_js() {
    check("e_technique.json", 15, |_, a| {
        let ids: Vec<Option<String>> = a[0].as_array().unwrap().iter().map(|v| v.as_str().map(String::from)).collect();
        let mut fatigue = f(&a[2]);
        let mut run: TechRunner<Value> = TechRunner::default();
        let mut cool = Cooldowns::default();
        let mut out = Vec::new();
        for fr in a[1].as_array().unwrap() {
            let w = fr["w"].as_u64().unwrap();
            let hand_of = |key: u8| {
                let id = ids[w as usize].clone().filter(|_| key == 1)?;
                Some(HandKey { aims: tech(&id).aim.is_some(), id, item: w })
            };
            let (mut said, mut started) = (Vec::<String>::new(), Vec::<String>::new());
            let feet = v3(&fr["feet"]);
            let yaw = fr["yaw"].as_f64();
            let cam = Cam {
                pos: Some(feet.map_or([0.0, 1.7, 0.0], |p| [p[0], 1.7, p[2]])),
                feet,
                yaw,
                pitch: fr["pitch"].as_f64(),
            };
            let blocked = fr["blocked"] == true;
            if blocked {
                run.blocked();
            } else {
                let dt = f(&fr["dt"]);
                let step = if dt.is_finite() && dt > 0.0 { dt.min(0.25) } else { 0.0 };
                for id in cool.tick(step) {
                    if let Some(h) = hand_of(1).filter(|h| h.id == id) {
                        said.push(ready_again_text(&technique_name(Some(&hand(&h)))));
                    }
                }
                let e = run.edges(fr["held"] == true, fr["held2"] == true);
                if run.swing.is_some() {
                    run.run_swing(step, fr["paralyzed"] == true, fr["idle"] == true, feet, yaw);
                }
                let acting = run.swing.is_some();
                let target = fr["target"].clone();
                let got = run.run_aim(
                    step,
                    e,
                    fr["ready"] == true,
                    fr["cancel"] == true,
                    hand_of,
                    |h, key| {
                        refusal(&RefusalInput {
                            key,
                            hand: h.map(hand),
                            claws: false,
                            weapon_in_hand: w != 3,
                            gloves_have_line: false,
                            loot_rarity_on: true,
                            dueling: false,
                            sheathed: false,
                            acting,
                            ready: fr["ready"] == true,
                            gun_busy: false,
                            wait_left: h.map_or(0.0, |h| cool.left(&h.id)),
                            fatigue,
                            can_fire: false,
                            ammo: 0.0,
                            motor: Some(MotorFlags { grounded: true, ..Default::default() }),
                            made_refuses_flight: None,
                        })
                    },
                    |_| target.clone(),
                    |t| if t["ok"] == true { Ok(()) } else { Err(t["why"].as_str().map(String::from)) },
                );
                match got {
                    AimOut::Say(s) => said.push(s),
                    AimOut::Execute { hand: h, target, .. } => {
                        let t = tech(&h.id);
                        if t.mech == Mech::Swing {
                            let blow = swing_blow(t, 20.0, &cam);
                            started.push(t.strike.unwrap_or("StrikeDown").to_string());
                            if run.begin_swing(blow, fr["start"] == true) {
                                fatigue -= technique_fatigue(t.fatigue);
                                cool.start(&h.id);
                            }
                        } else if feet.is_some() && target.is_some_and(|t| t["point"] == true) {
                            said.push("You cannot leap from here.".into());
                        }
                    }
                    _ => {}
                }
            }
            let blow = run.swing.as_ref().map(|s| json!([s.blow.feet, s.blow.yaw]));
            out.push(json!([said, started, run.aim.is_some(), run.swing.as_ref().map(|_| "swing"), fatigue, blow]));
        }
        Value::Array(out)
    });
}
