//! The weapon past 100 against the JS: conformance/fixtures/sysb/sw_mastery.json.

mod common;

use common::{f, num};
use serde_json::{json, Value};

use dfo_combat::damage::rules::{health_share, ShareOf};
use dfo_combat::technique::roster::PieceRef;
use dfo_loot::powers::ceiling::Ceiling;
use dfo_magic::power::Who;
use dfo_sheet::character::Character;
use dfo_sysb::sw::weapon_mastery::{self as wm, MasteryCarry, Striker, Struck};

fn sheet(v: &Value) -> Character {
    serde_json::from_value(v.clone()).expect("a sheet")
}

fn who(v: &Value) -> (Who, bool) {
    let t = |k: &str| v.get(k).is_some_and(|x| !matches!(x, Value::Null | Value::Bool(false)));
    (
        Who { is_player: t("isPlayer"), peer: t("peer"), served_player: v["servedPlayer"] == json!(true) },
        t("isInBeastForm"),
    )
}

fn piece(v: &Value) -> Option<PieceRef<'_>> {
    (!v.is_null()).then(|| PieceRef {
        group: v["group"].as_str().unwrap_or(""),
        template_index: v["templateIndex"].as_i64(),
        skill_used: v["skillUsed"].as_i64(),
    })
}

fn struck(v: &Value) -> Struck {
    let share = if v["relayHealth"] == json!(true) {
        health_share(ShareOf::Relay(v["relayShare"].as_f64()))
    } else {
        health_share(ShareOf::Own { health: v["health"].as_f64(), max_health: v["maxHealth"].as_f64() })
    };
    Struck { is_player: v["isPlayer"] == json!(true), warded: v["warded"] == json!(true), share }
}

fn skill(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

#[test]
fn sw_mastery_matches_js() {
    common::check("sw_mastery.json", 1000, |name, a| {
        let empty = json!({});
        let e = sheet(if a[0].is_null() { &empty } else { &a[0] });
        let (w, beast) = who(&a[0]);
        let s = Striker { e: &e, who: w, beast };
        match name {
            "climbGear" => {
                let on = a[2] == json!(true);
                json!([num(wm::weapon_climb(s, skill(&a[1]), on)), num(wm::weapon_gear_pct(s, skill(&a[1]), on))])
            }
            "blowSkillOf" => json!(wm::blow_skill_of(piece(&a[0]).as_ref())),
            "weaponPastPct" => {
                let t = if a[2].is_null() { struck(&json!({})) } else { struck(&a[2]) };
                num(wm::weapon_past_pct(piece(&a[1]).as_ref(), s, t.share, true))
            }
            "weaponMasteryBlow" => {
                let ws = a[1].as_array().unwrap();
                let ts = a[2].as_array().unwrap();
                let mut carry = MasteryCarry::default();
                let mut out = Vec::new();
                for p in a[3].as_array().unwrap() {
                    let (wi, ti) = (f(&p[0]) as usize, f(&p[1]) as usize);
                    let wp = piece(&ws[wi]);
                    let key = if wp.is_some() { wi as u64 } else { 1000 };
                    let t = (!ts[ti].is_null()).then(|| struck(&ts[ti]));
                    let online = w.is_player && w.served_player;
                    let d = carry.blow(
                        key,
                        wp.as_ref(),
                        f(&p[2]),
                        s,
                        t,
                        false,
                        online,
                        &mut Ceiling::default(),
                        p[3] == json!(true),
                    );
                    out.push(num(d));
                }
                Value::Array(out)
            }
            "weaponMasteryPace" => {
                let st = (!a[0].is_null()).then_some(s);
                num(wm::weapon_mastery_pace(st, a[1] == json!("shortBlade"), false, w.is_player && w.served_player))
            }
            _ => panic!("unknown case {name}"),
        }
    });
}
