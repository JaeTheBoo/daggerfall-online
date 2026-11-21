//! src/systems/bossTraits.js against the JS: conformance/fixtures/rulesf/c_boss_traits.json.

mod common;

use dfo_items::rri::Rri;
use dfo_rulesf::systems::boss_traits::{self as b, BlowKind, BossClock, BossFoe, Taught};
use serde_json::{json, Value};

fn strs(v: &Value) -> Vec<&str> {
    v.as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect()
}

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| common::f(v))
}

fn on(x: Option<f64>) -> Value {
    x.map_or(Value::Null, common::num)
}

fn plain(e: &BossFoe) -> Value {
    json!({
        "bossTraits": e.boss_traits,
        "bossTitle": e.boss_title,
        "bossWard": e.boss_ward.map_or(Value::Null, |w| json!({ "f": common::num(w.f), "at": common::num(w.at) })),
        "bossFoughtS": on(e.boss_fought_s),
        "bossWrathFrom": on(e.boss_wrath_from),
        "bossWrath": e.boss_wrath,
        "damageScale": on(e.damage_scale),
    })
}

fn ward_now(e: &BossFoe, now: f64) -> Value {
    b::boss_ward_now(e, now).map_or(Value::Null, |(n, m)| json!({ "now": common::num(n), "max": common::num(m) }))
}

fn replay(v: &Value) -> impl FnMut() -> f64 {
    let rolls: Vec<f64> = v.as_array().unwrap().iter().map(common::f).collect();
    let mut i = 0;
    move || {
        i += 1;
        rolls[i - 1]
    }
}

fn blow_kind<'a>(kind: &'a str, element: &Value) -> BlowKind<'a> {
    match kind {
        "melee" => BlowKind::Melee,
        "arrow" => BlowKind::Arrow,
        "spell" => BlowKind::Spell(element.as_f64().filter(|x| x.fract() == 0.0).map(|x| x as i64)),
        other => BlowKind::Other(other),
    }
}

#[test]
fn boss_traits_match_js() {
    let rri = Rri::default();
    common::check("c_boss_traits.json", 500, |name, a| match name {
        "tickBossClock" => {
            let mut c = BossClock::default();
            let out: Vec<Value> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| common::num(c.tick(common::f(&t[0]), t[1].as_bool().unwrap())))
                .collect();
            json!(out)
        }
        "bossTraitsMost" => json!(b::boss_traits_most(a[0].as_bool().unwrap(), a[1].as_bool().unwrap())),
        "bossTraitsOfMask" => {
            json!(b::boss_traits_of_mask(common::f(&a[0]), a[1].as_f64().map(|m| m as usize)))
        }
        "giveBossTraits" => {
            let mut e = BossFoe { max_health: common::f(&a[0]), boss_ward_shown: opt(&a[1]), ..BossFoe::default() };
            let gave = b::give_boss_traits(&mut e, &strs(&a[2]), a[3].as_bool().unwrap(), common::f(&a[4]));
            let now = common::f(&a[5]);
            json!([
                gave,
                plain(&e),
                ward_now(&e, now),
                common::num(b::boss_ward_share(&e, now)),
                b::give_boss_traits(&mut e, &["curbing"], true, 0.0)
            ])
        }
        "bossStrike" => {
            let traits = strs(&a[0]);
            let damage = common::f(&a[1]);
            let kind = blow_kind(a[2].as_str().unwrap(), &a[4]);
            let weapon = (!a[3].is_null()).then_some(&a[3]);
            let whole = a[5].as_bool().unwrap();
            let (d, t) = b::boss_strike(&traits, damage, kind, weapon, whole, &rri);
            let mut thorns = Vec::new();
            let at = b::boss_strike_at(&traits, damage, kind, weapon, whole, &rri, &mut |n| thorns.push(n));
            json!([{ "damage": common::num(d), "thorns": common::num(t) }, common::num(at), thorns])
        }
        "bossTake" => {
            let mut e = BossFoe { max_health: common::f(&a[0]), damage_scale: opt(&a[2]), ..BossFoe::default() };
            b::give_boss_traits(&mut e, &strs(&a[1]), false, 0.0);
            b::stand_boss_ward(&mut e, common::f(&a[3]));
            let mut out = Vec::new();
            for s in a[4].as_array().unwrap() {
                let now = common::f(&s[1]);
                out.push(match s[0].as_str().unwrap() {
                    "take" => {
                        let damage = common::f(&s[2]);
                        let [whole, blow, mine, door] = [3, 4, 5, 6].map(|k| s[k].as_bool().unwrap());
                        let mut said = Vec::new();
                        let got = if door {
                            common::num(b::boss_take_at(
                                &mut e,
                                damage,
                                whole,
                                now,
                                &mut |l| said.push(l),
                                &|| "Orc".to_string(),
                                blow,
                                mine,
                            ))
                        } else {
                            let t = b::boss_take(&mut e, damage, whole, now, blow, mine);
                            json!({ "damage": common::num(t.damage), "ward": common::num(t.ward), "broke": t.broke })
                        };
                        json!(["take", s[1], s[2], whole, blow, mine, door, got, said, plain(&e)])
                    }
                    "tick" => {
                        let w = b::boss_traits_tick(&mut e, now);
                        json!(["tick", s[1], if w { json!("wrath") } else { Value::Null }, plain(&e)])
                    }
                    "share" => json!(["share", s[1], common::num(b::boss_ward_share(&e, now)), ward_now(&e, now)]),
                    _ => json!(["mark", s[1], b::mark_boss_wrath(&mut e), plain(&e)]),
                });
            }
            json!(out)
        }
        "words" => {
            let id = a[0].as_str().unwrap();
            json!([b::trait_word(id), b::trait_rule(id)])
        }
        "bossTraitWords" => {
            let t = strs(&a[0]);
            json!([b::boss_trait_words(&t), b::boss_trait_rules(&t)])
        }
        "bossTraitsTaught" => {
            let mut taught = Taught::default();
            json!(a[0].as_array().unwrap().iter().map(|t| taught.teach(&strs(t))).collect::<Vec<_>>())
        }
        "lines" => {
            let n = a[0].as_str().unwrap();
            json!([
                b::boss_ward_broke_line(n),
                b::boss_wrath_line(n),
                b::boss_traits_met_line(n, &["Warded".to_string(), "Thorned".to_string()])
            ])
        }
        "relayBossTraits" => json!(b::relay_boss_traits(a[0].as_str().unwrap(), a[1].as_str().unwrap())),
        "eliteTraits" => {
            let mut e = BossFoe::default();
            b::elite_traits(&mut e, &mut replay(&a[0]), 0.0);
            json!(e.boss_traits)
        }
        other => panic!("unknown case {other}"),
    });
}
