//! Part c's Mysticism and martial paths against the real JS (conformance/sysa/c_magic.mjs).

mod common;

use common::{check, f};
use dfo_sysa::martial_paths as mp;
use dfo_sysa::mysticism as my;
use serde_json::{json, Value};

fn ent(v: &Value) -> Option<&Value> {
    (!v.is_null()).then_some(v)
}
fn words(w: Option<mp::Words>) -> Value {
    w.map_or(Value::Null, |w| {
        json!({ "name": w.name, "passiveName": w.passive_name, "passive": w.passive, "technique": w.technique, "techniqueText": w.technique_text, "rider": w.rider })
    })
}
fn untag(v: &Value) -> Value {
    match v {
        Value::String(s) if s == "#num:NaN" => json!(f64::NAN),
        x => x.clone(),
    }
}

#[test]
fn mysticism_and_martial_paths_match_the_js() {
    check("c_magic.json", 550, |name, a| match name {
        "isMysticism" => json!(my::is_mysticism(a[0].as_f64(), if a[1].is_null() { Some(0.0) } else { a[1].as_f64() })),
        "castBySkeletonKey" => json!(my::cast_by_skeleton_key(ent(&a[0]))),
        "doorSpells" => {
            let door = my::Door {
                current_lock_value: f(&a[0]["currentLockValue"]),
                state: a[0]["state"].as_str().unwrap().into(),
            };
            let (mut d1, mut d2) = (door.clone(), door.clone());
            let o = my::trigger_open(&mut d1, f(&a[1]), a[2].as_bool().unwrap());
            let (locked, closed, alert) = my::trigger_lock(&mut d2, f(&a[1]));
            let (opened, ex) = my::trigger_exterior_open(door.current_lock_value, f(&a[1]));
            let dj = |d: &my::Door| json!({ "currentLockValue": d.current_lock_value, "state": d.state });
            json!([{ "unlocked": o.unlocked, "opened": o.opened, "alert": o.alert }, dj(&d1), { "locked": locked, "closed": closed, "alert": alert }, dj(&d2), { "opened": opened, "alert": ex }])
        }
        "bundles" => {
            let e = &a[0];
            let live = my::live_bundles(Some(e));
            let (mut e1, mut e2) = (e.clone(), e.clone());
            let (removed, alert) = my::dispel_bundle(&mut e1, &a[1], a[4].as_bool().unwrap(), f(&a[2]), f(&a[3]));
            let ended = my::end_bundle(&mut e2, &a[1]);
            json!({
                "live": live,
                "dispellable": my::dispellable_bundles(&live),
                "can": live.iter().map(|b| my::can_end_bundle(Some(b))).collect::<Vec<_>>(),
                "dispel": [{ "removed": removed, "alert": alert }, e1["activeEffects"]],
                "end": [ended, e2["activeEffects"]],
                "silenced": [my::is_silenced(Some(e)), my::silence_blocks_cast(Some(e), true), my::silence_blocks_cast(Some(e), false)],
                "peerTrap": my::peer_soul_trap_of(Some(e)),
            })
        }
        "dispelNearby" => {
            let d = vec![json!({ "a": 1 }), Value::Null, json!({ "a": 2 }), json!(0), json!({ "a": 3 })];
            let mut draws = Vec::new();
            let mut r = common_draws(&[0.8762584002688527, 0.6989725860767066, 0.18055021832697093]);
            let got = my::dispel_nearby(&d, &mut || {
                let x = r();
                draws.push(x);
                x < 0.5
            });
            json!([draws, got.iter().map(|&i| d[i].clone()).collect::<Vec<_>>()])
        }
        "souls" => {
            let items: Vec<Value> = a[0].as_array().unwrap().clone();
            let id = f(&untag(&a[1]));
            let soul = &a[2];
            let only = a[3].as_bool().unwrap();
            let (mut i1, mut i2, mut i3) = (items.clone(), items.clone(), items.clone());
            let removed = my::remove_filled_trap(&mut i1, id);
            let filled = my::fill_empty_trap(&mut i2, soul, only);
            let att = my::attempt_soul_trap(ent(&a[5]), soul, &mut i3, f(&a[4]), only);
            json!({
                "found": my::enumerate_filled_traps(&items),
                "removed": [removed, i1],
                "filled": [filled, i2],
                "attempt": [{ "allowDeath": att.allow_death, "alert": att.alert, "filled": att.filled }, i3],
                "suffix": items.iter().map(|it| my::soul_trap_name_suffix(it, |s| match s.as_f64() {
                    Some(12.0) => Some("Orc".into()),
                    Some(3.0) => Some(String::new()),
                    _ => None,
                })).collect::<Vec<_>>(),
            })
        }
        "mysticismText" => {
            let map = |keys: &[&str], g: fn(&str) -> Option<&'static str>| {
                Value::Object(keys.iter().map(|k| (k.to_string(), json!(g(k)))).collect())
            };
            json!([
                map(&["dispelMagicSuccess", "dispelMagicFailed"], my::dispel_magic_text),
                map(&["trapActive", "trapHumanoid", "trapSuccess", "trapFail", "trapNoneEmpty"], my::soul_trap_text),
                map(
                    &[
                        "readyToOpen",
                        "openFailed",
                        "readyToLock",
                        "doorLocked",
                        "doorAlreadyLocked",
                        "spellEffectFailed"
                    ],
                    my::door_spell_text
                ),
                my::SILENCED_TEXT,
                my::PRESS_BUTTON_TO_FIRE_SPELL,
                my::ended_spell_text("Haste"),
                my::ENDABLE_KINDS,
            ])
        }
        "SIGNATURE_TECHNIQUES" => json!(mp::SIGNATURE_IDS.iter().map(|id| mp::signature_by_id(id)).collect::<Vec<_>>()),
        "MARTIAL_NUMBERS" => mp::martial_numbers(),
        "MARTIAL_PATHS" => json!(mp::MARTIAL_PATHS
            .iter()
            .map(|p| {
                let w = p.words();
                let forms: serde_json::Map<String, Value> =
                    p.forms().into_iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
                json!({
                    "id": p.id, "skills": p.skills, "forms": forms, "name": w.name,
                    "passive": { "name": w.passive_name, "text": w.passive },
                    "technique": { "name": w.technique, "text": w.technique_text },
                    "rider": w.rider, "words": words(Some(w.clone())), "rows": mp::martial_power_rows(p),
                    "about": mp::martial_about_rows(Some(p)), "skillsText": mp::martial_skills_text(p),
                })
            })
            .collect::<Vec<_>>()),
        "martialWordsNone" => json!([
            words(mp::martial_words("x")),
            mp::martial_about_rows(None),
            mp::signature_by_id("x"),
            mp::is_signature_technique("cyclone"),
            mp::is_martial_path_id(Some("toString")),
            mp::MARTIAL_DECLINED_TEXT,
            mp::MARTIAL_DECLINED_GROWTH_TEXT,
        ]),
        "martialOfPair" => json!(mp::martial_of_pair(f(&a[0]) as usize, f(&a[1]) as usize).map(|p| p.id)),
        "martialEntity" => {
            let e = mp::MartialEntity::of(&a[0]);
            let id = a[1].as_str().unwrap();
            let mut c = e.clone();
            let (ok, text) = mp::choose_martial_path(&mut c, id);
            let open = mp::martial_choices(&e);
            json!({
                "possible": mp::martial_possible(&e),
                "mastered": mp::mastered_weapons(&e),
                "pathOf": mp::martial_path_of(&e).map(|p| p.id),
                "choices": open.iter().map(|p| p.id).collect::<Vec<_>>(),
                "refusal": mp::martial_refusal(&e, Some(id)),
                "choose": [{ "ok": ok, "text": text }, c.martial_path],
                "next": mp::next_martial_choice(&e).map(|p| p.id),
                "choiceRows": mp::martial_choice_rows(&e, id, true),
                "choiceRowsAlone": mp::martial_choice_rows(&e, id, false),
                "openRows": [mp::martial_open_rows(&open, false), mp::martial_open_rows(&open, true)],
                "held": mp::martial_held(&e).map(|p| p.id),
                "signature": mp::signature_for(&e, a[2].as_str()).map(|s| s["id"].clone()),
            })
        }
        _ => panic!("unknown case {name}"),
    });
}

fn common_draws(d: &[f64]) -> impl FnMut() -> f64 + '_ {
    let mut i = 0;
    move || {
        i += 1;
        d[i - 1]
    }
}
