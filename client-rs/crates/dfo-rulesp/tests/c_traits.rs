//! src/scenes/foeTraitsHost.js against the JS (conformance/dfo-rulesp/c_traits.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Map, Value};

use dfo_items::rri::Rri;
use dfo_rulesf::systems::boss_traits::{BlowKind, BossFoe, Taught, Ward};
use dfo_rulesp::foe_traits::*;
use dfo_trades::hunt::mark::BOSS_TRAITS;

fn id(s: &str) -> &'static str {
    BOSS_TRAITS.iter().copied().find(|t| *t == s).unwrap()
}
fn opt(e: &Value, k: &str) -> Option<f64> {
    e.get(k).map(f)
}
fn foe(e: &Value) -> TraitFoe {
    TraitFoe {
        boss: BossFoe {
            boss_traits: e
                .get("bossTraits")
                .map_or(vec![], |t| t.as_array().unwrap().iter().map(|x| id(x.as_str().unwrap())).collect()),
            boss_title: e.get("bossTitle").and_then(Value::as_str).unwrap_or("").into(),
            boss_ward: e.get("bossWard").map(|w| Ward { f: f(&w["f"]), at: f(&w["at"]) }),
            boss_ward_shown: opt(e, "bossWardShown"),
            max_health: f(&e["maxHealth"]),
            boss_fought_s: opt(e, "bossFoughtS"),
            boss_wrath_from: opt(e, "bossWrathFrom"),
            boss_wrath: e.get("bossWrath") == Some(&json!(true)),
            damage_scale: opt(e, "damageScale"),
        },
        elite_foe: e.get("eliteFoe") == Some(&json!(true)),
        raid_leader: e.get("raidLeader").is_some(),
    }
}
/// The entity's fields as the fixture writes them (the ones it had, and the ones the rules set).
fn snap(before: &Value, t: &TraitFoe) -> Value {
    let b = &t.boss;
    let mut m = Map::new();
    if before.get("bossTraits").is_some() || !b.boss_traits.is_empty() {
        m.insert("bossTraits".into(), json!(b.boss_traits));
    }
    let given = before.get("bossTraits").is_none_or(|t| t.as_array().unwrap().is_empty()) && !b.boss_traits.is_empty();
    if before.get("bossTitle").is_some() || given {
        m.insert("bossTitle".into(), json!(b.boss_title));
    }
    if let Some(w) = b.boss_ward {
        m.insert("bossWard".into(), json!({ "f": num(w.f), "at": num(w.at) }));
    }
    if let Some(x) = b.boss_ward_shown {
        m.insert("bossWardShown".into(), num(x));
    }
    m.insert("maxHealth".into(), num(b.max_health));
    for (k, v) in [("bossFoughtS", b.boss_fought_s), ("bossWrathFrom", b.boss_wrath_from)] {
        match v {
            Some(x) => {
                m.insert(k.into(), num(x));
            }
            // a fight over writes null where the field stood
            None if before.get(k).is_some() => {
                m.insert(k.into(), Value::Null);
            }
            None => {}
        }
    }
    if b.boss_wrath {
        m.insert("bossWrath".into(), json!(true));
    }
    if let Some(x) = b.damage_scale {
        m.insert("damageScale".into(), num(x));
    }
    if t.elite_foe {
        m.insert("eliteFoe".into(), json!(true));
    }
    if let Some(r) = before.get("raidLeader") {
        m.insert("raidLeader".into(), r.clone());
    }
    Value::Object(m)
}

#[test]
fn c_traits() {
    let rri = Rri::default();
    let mut taught = Taught::default();
    check("c_traits.json", 800, |name, a| {
        let s = f(&a[0]);
        let mut e = foe(&a[1]);
        let mut said: Vec<String> = vec![];
        let answer = match name {
            "wire" => {
                let w = Value::Object(trait_wire(&e, a[2] == json!(true), s));
                json!([w, trait_wire_key(&w)])
            }
            "read" => {
                said = read_trait_wire(&mut e, &a[2], "Foe");
                Value::Null
            }
            "auth" => {
                traits_authority(&mut e, a[2] == json!(true), s);
                Value::Null
            }
            "lord" => {
                let q = &a[2];
                e = foe(&a[3]);
                let n = q["name"].as_str().or(q["ename"].as_str()).unwrap_or("");
                said.extend(host_lord_traits(&mut e, q["lord"] == json!(true), n, q["mobile"].as_str().unwrap()));
                Value::Null
            }
            "strike" => {
                let kind = match a[3].as_str().unwrap() {
                    "arrow" => BlowKind::Arrow,
                    _ => BlowKind::Spell(a[4].as_f64().map(|x| x as i64)),
                };
                let st = strike_traits(&e, f(&a[2]), kind, None, a[5] == json!(true), &rri, &mut taught);
                said = st.taught;
                json!([num(st.damage), st.thorns.into_iter().map(num).collect::<Vec<_>>()])
            }
            "frame" => {
                let before = a[2].as_array().unwrap();
                let mut foes: Vec<TraitFoe> = before.iter().map(|x| foe(&x["entity"])).collect();
                let mut ff: Vec<FrameFoe> = before
                    .iter()
                    .zip(foes.iter_mut())
                    .map(|(x, t)| FrameFoe {
                        dead: x["dead"] == json!(true),
                        name: x["name"].as_str().unwrap(),
                        foe: t,
                    })
                    .collect();
                let said = traits_frame(s, &mut ff, a[1] == json!(true));
                let snaps: Vec<Value> = before.iter().zip(&foes).map(|(x, t)| snap(&x["entity"], t)).collect();
                return json!([said, snaps]);
            }
            _ => panic!("{name}"),
        };
        let before = if name == "lord" { &a[3] } else { &a[1] };
        json!([answer, said, snap(before, &e)])
    });
}
