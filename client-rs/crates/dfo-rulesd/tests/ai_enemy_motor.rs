//! Holds `dfo_rulesd::ai::enemy_motor` to src/characters/enemy/enemyMotor.js: the exported laws case by case, and
//! conformance/rulesd/ai_enemy_motor.mjs's scripted runs replayed on the same level built on dfo-motor's Collider,
//! every frame's state compared.

pub mod ai_kit;
mod common;

use common::*;
use dfo_rulesd::ai::enemy_motor::*;
use serde_json::{json, Value};

fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}

#[test]
fn laws_match_js() {
    let col = ai_kit::build(&cases("ai_enemy_motor_runs0.json")[0][1][0], [0.0; 3], None);
    check("ai_enemy_motor.json", 1400, |name, a| match name {
        "stealthChance" => num(stealth_chance(f(&a[0]), f(&a[1]))),
        "stealthMinute" => json!(stealth_minute(b(&a[0]), b(&a[1]), f(&a[2]))),
        "wouldBeSpawnedInClassic" => {
            json!(would_be_spawned_in_classic(f(&a[0]), f(&a[1]), b(&a[2]), f(&a[3]), b(&a[4])))
        }
        "blockedByIllusionEffect" => {
            let c = Concealment {
                invisible: b(&a[1]["invisible"]),
                blending: b(&a[1]["blending"]),
                shade: b(&a[1]["shade"]),
            };
            let mut drew = false;
            let got = blocked_by_illusion_effect(b(&a[0]), c, &mut || {
                drew = true;
                f(&a[2])
            });
            json!([got, drew])
        }
        "withinYaw" => json!(within_yaw(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]))),
        "turnTowards" => num(turn_towards(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]))),
        "yawOf" => num(yaw_of(f(&a[0]), f(&a[1]))),
        "enemyMoveSpeed" => num(enemy_move_speed(f(&a[0]))),
        "foeFrameDt" => num(foe_frame_dt(f(&a[0]))),
        "rotY" => {
            let r = EnemyAi::rot_y(ai_kit::v3(&a[0]).unwrap(), f(&a[1]));
            json!([num(r[0]), num(r[1]), num(r[2])])
        }
        "openDoorsStep" => {
            let door = (!a[2].is_null()).then(|| DoorRead {
                state: a[2]["state"].as_str().unwrap().into(),
                current_lock_value: (!a[2]["currentLockValue"].is_null()).then(|| f(&a[2]["currentLockValue"])),
                center: ai_kit::v3(&a[2]["center"]).unwrap(),
            });
            let mut asked = 0;
            let got = open_doors_step(ai_kit::v3(&a[0]).unwrap(), b(&a[1]), door.as_ref(), &mut |_| {
                asked += 1;
                b(&a[3])
            });
            json!([got, asked])
        }
        "canSeeTarget" => {
            let (feet, tf) = (ai_kit::v3(&a[0]).unwrap(), ai_kit::v3(&a[3]).unwrap());
            let radius = (!a[5].is_null()).then(|| f(&a[5]));
            let cover = |_: [f64; 3], _: [f64; 3], _: f64| f64::INFINITY;
            let mut key = None;
            let seen =
                can_see_target(&col, &cover, feet, f(&a[1]), f(&a[2]), tf, f(&a[4]), Some(&mut key), None, radius);
            let plain = can_see_target(&col, &cover, feet, f(&a[1]), f(&a[2]), tf, f(&a[4]), None, None, radius);
            json!([seen, key, plain])
        }
        "canHearTarget" => {
            let (feet, tf) = (ai_kit::v3(&a[0]).unwrap(), ai_kit::v3(&a[2]).unwrap());
            json!(can_hear_target(&col, feet, tf, f(&a[3]), f(&a[4]), f(&a[5])))
        }
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn runs_match_js() {
    let mut runs = 0;
    for i in 0..9 {
        for c in &cases(&format!("ai_enemy_motor_runs{i}.json"))[1..] {
            ai_kit::replay(&c[1], &c[2], false);
            runs += 1;
        }
    }
    assert!(runs >= 20, "{runs} runs");
}

#[test]
fn height_adjust_crouches_and_stands() {
    let mut ai = EnemyAi::new([0.0; 3], 0.0, EnemyOpts { height: 2.6, ..EnemyOpts::default() });
    ai.collided_sides = true;
    ai.height_adjust(1.0 / 60.0);
    assert_eq!(ai.controller_height, DOOR_CROUCHING_HEIGHT);
    ai.collided_sides = false;
    for _ in 0..40 {
        ai.height_adjust(1.0 / 60.0);
    }
    assert_eq!(ai.controller_height, 2.6);
    let mut short = EnemyAi::new([0.0; 3], 0.0, EnemyOpts { height: 1.6, ..EnemyOpts::default() });
    short.collided_sides = true;
    short.height_adjust(1.0 / 60.0);
    assert_eq!(short.controller_height, 1.6);
}
