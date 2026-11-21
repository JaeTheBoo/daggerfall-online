//! src/scenes/hostCombat.js's blow landing and first meeting against the JS (conformance/dfo-rulesw/d_landing.mjs).
mod common;

use common::{check, f, num};
use dfo_rulesd::ai::enemy_motor::{EnemyAi, EnemyOpts};
use dfo_rulesd::ai::tactics_brain::{BlowFx, Key};
use dfo_rulesw::kit::try_language_pacification;
use dfo_rulesw::landing::*;
use dfo_rulesw::voices::{Gender, VoiceFoe};
use dfo_rulesw::Play3d;
use serde_json::{json, Value};

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

fn pt(v: &Value) -> Option<[f64; 3]> {
    let a = v.as_array()?;
    Some([f(&a[0]), f(&a[1]), f(&a[2])])
}

fn dice(v: &Value) -> impl FnMut() -> f64 {
    let d: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    move || {
        i += 1;
        d[i - 1]
    }
}

fn ai_at(feet: [f64; 3]) -> EnemyAi {
    EnemyAi::new(feet, 0.0, EnemyOpts::default())
}

fn play(p: &Play3d) -> Value {
    json!([p.clip, p.at.map(num), num(p.volume), num(p.max_distance)])
}

fn word(v: &Value) -> Option<Word> {
    v.as_str().and_then(Word::parse)
}

#[test]
fn d_landing() {
    check("d_landing.json", 2200, |name, a| match name {
        "parrySounds" => json!(parry_sounds(a[0].as_i64().unwrap())),
        "applyDamageToNonPlayer" => {
            let damage = f(&a[0]);
            let weapon =
                StrikeWeapon { held: a[2] == true, armed: a[2] == true, swing_clip: a[1].as_i64().unwrap() as i32 };
            let attacker = Striker { is_class: a[3] == true, feet: pt(&a[4]) };
            let mut ai = (!a[5].is_null()).then(|| {
                let b = &a[5];
                let mut ai = ai_at(pt(&b["feet"]).unwrap());
                ai.height = f(&b["height"]);
                ai.knockback_speed = f(&b["knockbackSpeed"]);
                ai.knockback_dir = pt(&b["knockbackDir"]);
                ai
            });
            let basics = a[10].as_array();
            let gender = match a[9].as_str() {
                Some("male") => Gender::Male,
                Some("female") => Gender::Female,
                _ => Gender::Unspecified,
            };
            let mut target = Struck {
                ai: ai.as_mut(),
                windup_holds: a[6] == true,
                staff_boss: a[7] == true,
                is_class: a[8] == true,
                female: gender == Gender::Female,
                basics_weight: basics.map(|b| f(&b[0])),
                items_kg: f(&a[11]),
                blood_index: basics.and_then(|b| opt(&b[1])),
                parry_sounds: basics.is_some_and(|b| b[2] == true),
                voice: VoiceFoe {
                    is_class: a[8] == true,
                    max_health: opt(&a[13]),
                    gender,
                    mobile_type: a[12].as_i64().unwrap(),
                    voice_race: opt(&a[14]).map(|r| r as i32),
                },
            };
            let (mut r, mut u) = (dice(&a[17]), dice(&a[18]));
            let got = apply_damage_to_non_player(
                damage,
                attacker,
                &mut target,
                weapon,
                pt(&a[15]),
                a[16] == true,
                a[19] == true,
                &mut r,
                &mut u,
            );
            let race = target.voice.voice_race;
            json!([
                num(got.damage),
                i32::from(got.break_concealment && a[20] == true),
                got.plays.iter().map(play).collect::<Vec<_>>(),
                got.blood.iter().map(|b| json!([num(b.index), b.at.map(num), true])).collect::<Vec<_>>(),
                [json!(true), num(got.damage)],
                ai.is_some().then(|| json!([true, got.hostile_at.map(|p| p.map(num))])),
                ai.as_ref().map(|ai| json!([num(ai.knockback_speed), ai.knockback_dir.map(|d| d.map(num))])),
                race
            ])
        }
        "windup" => {
            let body = a[3].as_array().map(|b| (pt(&b[0]).unwrap(), f(&b[1])));
            let mut r = dice(&a[5]);
            let fb = windup_feedback(word(&a[0]), a[1].as_i64().unwrap(), a[2] == true, body, &mut r);
            let tag = windup_tag(word(&a[0]), a[4] == true).map(Tag::text);
            json!([
                fb.plays
                    .iter()
                    .map(|p| json!([p.clip, p.at.map(num), num(p.volume), num(p.max_distance), p.pitch.map(num)]))
                    .collect::<Vec<_>>(),
                fb.clang.iter().map(|at| json!(["clang", at.map(num), 2.5])).collect::<Vec<_>>(),
                fb.shake.iter().collect::<Vec<_>>(),
                tag
            ])
        }
        "foeMeleeReaches" => {
            let mut ai = ai_at(pt(&a[0]).unwrap());
            ai.yaw = f(&a[1]);
            ai.dist = f(&a[2]);
            ai.in_sight = a[3] == true;
            ai.io.blow_verdict = a[4].as_bool();
            let now = 100.0;
            ai.io.blow_at = opt(&a[5]).map(|d| now + d);
            ai.io.blow_for = match a[6].as_str() {
                Some("local") => Some(Key::Local),
                Some(_) => Some(Key::Id(9)),
                None => None,
            };
            ai.io.blow_mult = opt(&a[8]);
            let (hit, _) = foe_melee_reaches(&mut ai, pt(&a[7]).unwrap(), Some(now));
            json!([hit, ai.io.blow_verdict, ai.io.blow_mult])
        }
        "landBlowEffect" => {
            let mut ai = ai_at(pt(&a[1]).unwrap());
            let now = 12.0;
            if let Some(fx) = a[0].as_array() {
                ai.io.blow_fx =
                    Some(BlowFx { kind: fx[0].as_str().unwrap().into(), iron: fx[1] == true, at: now + f(&fx[2]) });
            }
            let q = land_blow_effect(&mut ai, f(&a[2]), pt(&a[3]), now);
            let pushed: Vec<Value> = q
                .iter()
                .filter(|q| q.fx.push > 0.0)
                .filter_map(|q| {
                    let l = dfo_motor::jsmath::hypot2(q.dir[0], q.dir[1]);
                    (l > 0.0).then(|| json!([num(q.dir[0] / l * q.fx.push), num(q.dir[1] / l * q.fx.push)]))
                })
                .collect();
            json!([
                q.map(|q| json!({ "push": q.fx.push, "rattle": q.fx.rattle, "bleed": q.fx.bleed, "knockdown": q.fx.knockdown })),
                ai.io.blow_fx.as_ref().map(|_| 1),
                pushed
            ])
        }
        "tryLanguagePacification" => {
            let mut ai = ai_at([0.0; 3]);
            ai.just_encountered = a[0] == true;
            ai.is_hostile = true;
            let mut asked = 0;
            let r = try_language_pacification(
                &mut ai,
                a[1] == true,
                a[2] == true,
                || {
                    asked += 1;
                    f(&a[3])
                },
                |_| false,
                |_| a[4] == true,
            );
            json!([
                r.map(|p| json!({ "pacified": p.pacified, "lang": num(p.lang) })),
                ai.just_encountered,
                ai.is_hostile,
                r.is_some_and(|p| p.pacified),
                asked,
                r.map_or(0, |p| p.tally)
            ])
        }
        _ => panic!("unknown case {name}"),
    });
}
