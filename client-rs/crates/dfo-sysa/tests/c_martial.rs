//! Part c's martial powers against the real JS (conformance/sysa/c_martial.mjs): every script's ops as the JS answered.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // `!(x > 0)` is the JS reading, true for NaN

mod common;

use common::check;
use dfo_loot::powers::Ceiling;
use dfo_sysa::martial_powers::{fold, Body, Effect, MartialPowers};
use serde_json::{json, Value};

fn opt_f(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn body(v: &Value) -> Body {
    Body {
        id: v["id"].as_str().unwrap_or("").into(),
        path: v["path"].as_str().map(String::from),
        own_powers: v["own"] == true,
        is_player: v["isPlayer"] == true,
        warded: v["warded"] == true,
        never_counts: v["never"] == true,
        group: v["group"].as_str().map(String::from),
        share: common::f(&v["share"]),
        health: opt_f(&v["health"]),
        max_health: common::f(&v["maxHealth"]),
        fatigue: opt_f(&v["fatigue"]),
        max_fatigue: common::f(&v["maxFatigue"]),
        mentor: common::f(&v["mentor"]),
    }
}

/// src/systems/playerHeal.js `healMine`: the whole points of a heal, its fraction carried to the next.
struct Heal {
    owed: f64,
}
impl Heal {
    fn apply(&mut self, health: &mut f64, max: f64, amount: f64) {
        if !(*health > 0.0) || !(amount > 0.0) {
            return;
        }
        let exact = amount + self.owed;
        let whole = (exact + 1e-9).floor();
        self.owed = exact - whole;
        if whole <= 0.0 {
            return;
        }
        *health = dfo_sysa::js::jsmath::min(max, *health + whole);
    }
}

fn script(ops: &[Value]) -> Value {
    let mut s = MartialPowers::default();
    let mut ceiling = Ceiling::default();
    let mut heal = Heal { owed: 0.0 };
    let mut outs = Vec::new();
    for op in ops {
        let now = common::f(&op["now"]);
        let me = body(&op["me"]);
        let foe = body(&op["foe"]);
        let foe_ix: usize = foe.id[1..].parse().unwrap_or(0);
        let pending = op["pending"] == true;
        let attacker = op["attacker"].as_str();
        let unaware = op["unaware"] == true;
        let damage = common::f(&op["damage"]);
        let mut fx: Vec<Effect> = Vec::new();
        let r: Value = match op["kind"].as_str().unwrap_or("") {
            "pct" => json!(s.blow_pct(now, &me, &foe, unaware)),
            "blow" => {
                json!(s.blow(
                    &mut ceiling,
                    now,
                    op["weapon"].as_str(),
                    damage,
                    &me,
                    &foe,
                    unaware,
                    op["estimate"] == true
                ))
            }
            "strike" => {
                fx = s.strike(now, &me, &foe, damage, op["blow"] == true);
                Value::Null
            }
            "pace" => json!(s.pace(now, &me)),
            "guard" => json!(s.guard_pct(now, &me, pending.then_some(attacker))),
            "dmg" => json!(s.damage_mod(&mut ceiling, now, &me, pending.then_some(attacker), damage)),
            "evade" => {
                let (b, e) = s.evade(now, &me, pending, || common::f(&op["roll"]));
                fx = e;
                json!(b)
            }
            "hurt" => {
                fx = s.hurt(now, &me, common::f(&op["before"]), common::f(&op["after"]), op["saved"] == true);
                Value::Null
            }
            "round" => {
                fx = s.round(&me, |x| x);
                Value::Null
            }
            "kill" => {
                fx = s.kill(now, &me, &foe);
                Value::Null
            }
            "fold" => {
                let f = fold(&me);
                let stats: serde_json::Map<String, Value> =
                    f.stats.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
                let skills: serde_json::Map<String, Value> =
                    f.skills.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
                json!({ "stats": stats, "skills": skills })
            }
            "used" => {
                s.used(now, op["sig"].as_str().unwrap_or(""), &me);
                Value::Null
            }
            "landed" => {
                let token = op["token"].as_f64().map(|t| format!("u{t}"));
                fx = s.landed(now, &me, op["sig"].as_str().unwrap_or(""), token.as_deref(), &foe, unaware, damage);
                Value::Null
            }
            "chips" => Value::Array(
                s.hud_chips(now, &me)
                    .into_iter()
                    .map(|c| json!({ "key": c.key, "set": c.set, "name": c.name, "text": c.text, "state": c.state }))
                    .collect(),
            ),
            other => panic!("no op {other}"),
        };
        let h0 = me.health.unwrap_or(f64::NAN);
        let mut health = h0;
        let mut fatigue = me.fatigue;
        let mut owed = [0.0; 3];
        let (mut casts, mut says) = (Vec::new(), Vec::new());
        for e in fx {
            match e {
                Effect::Heal(a) => heal.apply(&mut health, me.max_health, a),
                Effect::Fatigue(v) => fatigue = Some(v),
                Effect::Again { n, .. } => owed[foe_ix] += n,
                Effect::Cast { name, kind, sub, rounds } => {
                    casts.push(json!({ "name": name, "kind": kind, "sub": sub, "rounds": rounds }))
                }
                Effect::Say(l) => says.push(l),
            }
        }
        outs.push(json!({
            "r": r,
            "health": [h0, health],
            "fatigue": fatigue,
            "owed": owed,
            "casts": casts,
            "says": says,
        }));
    }
    Value::Array(outs)
}

#[test]
fn martial_powers_match_the_js() {
    check("c_martial.json", 60, |name, args| match name {
        "script" => script(args[0].as_array().map_or(&[][..], Vec::as_slice)),
        other => panic!("no case {other}"),
    });
}
