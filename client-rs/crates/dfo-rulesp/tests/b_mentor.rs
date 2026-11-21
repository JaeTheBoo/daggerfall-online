//! src/systems/mentorMode.js against the JS (conformance/dfo-rulesp/b_mentor.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Map, Value};

use dfo_rulesp::mentor::*;

fn levels(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(f).collect()
}
fn opt(x: Option<f64>) -> Value {
    x.map_or(Value::Null, num)
}
fn profile(p: &Option<MentorProfile>) -> Value {
    let Some(p) = p else { return Value::Null };
    let cut: Map<String, Value> = STAT_KEYS.iter().zip(p.stat_cut).map(|(k, v)| (k.to_string(), num(v))).collect();
    json!({
        "level": num(p.level), "worldLevel": num(p.world_level), "realLevel": num(p.real_level),
        "skillFactor": num(p.skill_factor), "skillCeiling": num(p.skill_ceiling), "statCut": cut,
        "mentoredMaxHealth": num(p.mentored_max_health), "damageTakenMult": num(p.damage_taken_mult),
        "gearScale": num(p.gear_scale), "powerScale": num(p.power_scale), "reference": num(p.reference),
    })
}
fn change(c: Option<MentorChange>) -> Value {
    match c {
        Some(MentorChange::On) => json!("on"),
        Some(MentorChange::Off) => json!("off"),
        Some(MentorChange::Moved) => json!("moved"),
        None => Value::Null,
    }
}
fn body(e: &Value) -> MentorBody {
    let o = |k: &str| e.get(k).filter(|v| !v.is_null()).map(f);
    let mut stats = [0.0; 8];
    for (i, k) in STAT_KEYS.iter().enumerate() {
        stats[i] = e.get("stats").and_then(|s| s.get(*k)).map_or(0.0, f);
    }
    MentorBody {
        level: o("level"),
        stats,
        raw_max_health: o("rawMaxHealth").or(o("maxHealth")).unwrap_or(0.0),
        even_hp: o("evenHp"),
    }
}

#[test]
fn b_mentor() {
    check("b_mentor.json", 1200, |name, a| match name {
        "levels" => {
            let (real, ls) = (f(&a[0]), levels(&a[1]));
            let r = group_reference_level(&ls);
            json!([
                opt(r),
                mentor_engages(real, r.unwrap_or(f64::NAN)),
                opt(mentor_target_level(real, &ls)),
                opt(mentor_world_level(real, &ls)),
                opt(pupil_mentor_level(real, &ls)),
            ])
        }
        "profile" => {
            let (e, partners) = (body(&a[0]), levels(&a[1]));
            // only the level and the world level of the profile it had are read
            let mut slot = match &a[2] {
                Value::Null => None,
                w => Some(MentorProfile {
                    level: f(&w["level"]),
                    world_level: f(&w["worldLevel"]),
                    ..Default::default()
                }),
            };
            let said = refresh_mentor(&mut slot, &e, &partners, a[3] == json!(true));
            let mut pupil = a[4].as_f64();
            let pupil_said = refresh_pupil(&mut pupil, e.level.unwrap_or(1.0), &partners);
            json!([
                profile(&mentor_profile(&e, &partners)),
                change(said),
                profile(&slot),
                change(pupil_said),
                pupil.map_or(Value::Null, |m| json!({ "mentor": num(m) })),
            ])
        }
        "presence" => {
            let mut p: MentorPresence<Value> = MentorPresence::default();
            let mut out = Vec::new();
            for fr in a.iter().flat_map(|v| v.as_array().unwrap()) {
                let fr = fr.as_array().unwrap();
                if fr[0] == json!(true) {
                    p.reset();
                }
                let near: Vec<Near<Value>> = fr[1]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|n| !n.is_null() && !n["acct"].is_null())
                    .map(|n| Near { acct: n["acct"].clone(), level: f(&n["level"]) })
                    .collect();
                let fight = fr[3].clone();
                let mut fighting = || fight == json!(true) || fight == json!("fn-true");
                let members = fr[4].as_array().cloned();
                let m = members.as_ref().map(|ms| move |acct: &Value| ms.contains(acct));
                let got = p.levels(&near, f(&fr[2]), &mut fighting, m.as_ref().map(|m| m as &dyn Fn(&Value) -> bool));
                out.push(json!(got.into_iter().map(num).collect::<Vec<_>>()));
            }
            Value::Array(out)
        }
        _ => panic!("{name}"),
    });
}
