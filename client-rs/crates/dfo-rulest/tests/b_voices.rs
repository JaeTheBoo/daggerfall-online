//! src/scenes/hostCombat.js's combat voices against the JS (conformance/dfo-rulest/b_voices.mjs).
mod common;

use common::{check, f, num};
use dfo_actors::combat::voices::Voice;
use dfo_powers::forms::{Curse, FormsEntity, LycanthropyCurse, VampirismCurse};
use dfo_rulest::voices::*;
use serde_json::{json, Value};

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

fn voice(v: Option<Voice>) -> Value {
    v.map_or(Value::Null, |v| json!({ "clip": v.clip, "pitchLift": num(v.pitch_lift) }))
}

/// The dice the JS drew, given back in order.
fn dice(v: &Value) -> impl FnMut() -> f64 {
    let d: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    move || {
        i += 1;
        d[i - 1]
    }
}

#[test]
fn b_voices() {
    check("b_voices.json", 1800, |name, a| match name {
        "foeVoice" => {
            let mut foe = VoiceFoe {
                is_class: a[4] == true,
                max_health: opt(&a[5]),
                gender: match a[2].as_str() {
                    Some("male") => Gender::Male,
                    Some("female") => Gender::Female,
                    _ => Gender::Unspecified,
                },
                mobile_type: a[3].as_i64().unwrap(),
                voice_race: opt(&a[6]).map(|r| r as i32),
            };
            let mut r = dice(&a[8]);
            let on = a[1] == true;
            let v = match a[0].as_str().unwrap() {
                "attack" => enemy_attack_voice(&mut foe, on, &mut r),
                "pain" => enemy_pain_voice(&mut foe, f(&a[7]), on, &mut r),
                _ => Some(enemy_heavy_pain_voice(&mut foe, &mut r)),
            };
            let feet: Vec<f64> = a[9].as_array().unwrap().iter().map(f).collect();
            let mut asked = 0;
            let p = play_foe_voice([feet[0], feet[1], feet[2]], v, || {
                asked += 1;
                0.6
            });
            let played: Vec<Value> =
                p.iter().map(|p| json!([p.clip, p.at, p.volume, p.max_distance, p.pitch.map(num)])).collect();
            json!([voice(v), foe.voice_race, played, asked])
        }
        "playerVoice" => {
            let curse = match a[4].as_str() {
                Some("vampirism") => Some(Curse::Vampirism(VampirismCurse::default())),
                Some("lycanthropy") => Some(Curse::Lycanthropy(LycanthropyCurse::default())),
                Some("beast") => {
                    Some(Curse::Lycanthropy(LycanthropyCurse { is_transformed: true, ..Default::default() }))
                }
                _ => None,
            };
            let entity = FormsEntity { curse, female: a[3] == true, max_health: opt(&a[5]), ..Default::default() };
            let p = VoicePlayer { entity: &entity, race: opt(&a[2]).map(|r| r as i32) };
            let on = a[1] == true;
            let mut r = dice(&a[8]);
            let v = match a[0].as_str().unwrap() {
                "grunt" => player_attack_grunt(&p, on, a[6] == true, &mut r),
                "strain" => player_climb_strain(&p, on, &mut r),
                _ => player_pain_voice(&p, on, f(&a[7]), &mut r),
            };
            let shot = play_player_voice(v);
            json!([
                voice(v),
                shot.map(|s| s.0),
                shot.map(|(c, vol, rate)| vec![json!([c, vol, num(rate)])]).unwrap_or_default()
            ])
        }
        "playerVoice:none" => {
            json!([play_player_voice(None), play_player_voice(Some(Voice { clip: -1, pitch_lift: 0.0 }))])
        }
        _ => panic!("unknown case {name}"),
    });
}
