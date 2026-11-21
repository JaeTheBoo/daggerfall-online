//! src/scenes/hostCombat.js's weapon and kit laws against the JS (conformance/dfo-rulesw/a_kit.mjs).
mod common;

use common::{check, f, num};
use dfo_items::rri::Rri;
use dfo_rulesd::ai::enemy_motor::{EnemyAi, EnemyOpts};
use dfo_rulesd::ai::tactics_brain::BlowShot;
use dfo_rulesw::kit::*;
use serde_json::{json, Value};

fn tmpl(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

#[test]
fn a_kit() {
    let rri = Rri::default();
    check("a_kit.json", 300, |name, a| match name {
        "attackSkillOf" => {
            let t = tmpl(&a[0]);
            json!([attack_skill_of(t, &rri), is_bow_weapon(t, &rri)])
        }
        "hasBowAttack" if a[0].is_null() => json!(false),
        "hasBowAttack" => json!(has_bow_attack(a[0] == true, a[1] == true, a[2] == true)),
        "swingCost" => json!([SWING_WEAPON_FATIGUE_LOSS, SWING_FATIGUE_COST]),
        "tallySwingSkills" => {
            let mut t = SwingTally::default();
            let mut n = 0;
            let out: Vec<Value> = a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|w| {
                    n += i32::from(t.tally(f(w)));
                    json!([n, n])
                })
                .collect();
            json!(out)
        }
        "backstabChanceOf" => {
            let (c, tallied) = backstab_chance_of(a[0] == true, a[1] == true, f(&a[2]));
            json!([c, i32::from(tallied)])
        }
        "makeEnemiesHostile" if a[0].is_null() => json!(0),
        "makeEnemiesHostile" => {
            let shape = a[0].as_array().unwrap();
            let mut ais: Vec<Option<EnemyAi>> = shape
                .iter()
                .map(|s| {
                    let kind = s[0].as_str().unwrap();
                    (kind != "noai" && kind != "null").then(|| {
                        let mut ai = EnemyAi::new([0.0; 3], 0.0, EnemyOpts::default());
                        ai.is_hostile = s[1] == true;
                        ai
                    })
                })
                .collect();
            let flipped = make_enemies_hostile(
                shape
                    .iter()
                    .zip(ais.iter_mut())
                    .filter(|(s, _)| s[0] != "null")
                    .map(|(s, ai)| (s[0] == "dead", ai.as_mut())),
            );
            json!([flipped, ais.iter().map(|ai| ai.as_ref().map(|a| a.is_hostile)).collect::<Vec<_>>()])
        }
        "aimed" => {
            let mut ai = EnemyAi::new([0.0; 3], 0.0, EnemyOpts::default());
            if let Some(s) = a[0].as_str() {
                ai.io.blow_shot = Some(BlowShot { yaw: f(&a[1]), at: 0.0, fired: s == "fired" });
            }
            let taken = take_aimed_shot(&mut ai);
            let dir: Vec<f64> = a[2].as_array().unwrap().iter().map(f).collect();
            let d = aimed_direction([dir[0], dir[1], dir[2]], taken.map(|s| s.yaw));
            let meta = aimed_arrow_meta(taken.is_some());
            json!([
                taken.map(|s| num(s.yaw)),
                // the JS writes null over a spent shot only; a plain one is left as it was
                taken.is_some(),
                d.iter().map(|x| num(*x)).collect::<Vec<_>>(),
                meta.map(|s| json!({ "aimed": true, "speedScale": s })),
                meta.map(|_| json!({ "aimed": true })),
                Value::Null
            ])
        }
        "plainFoeLootKeep" => json!(plain_foe_loot_keep(f(&a[0]))),
        "wildLootAfter" => {
            let ring = if a[1].is_null() { f64::NAN } else { f(&a[1]) };
            let m = if a[0] == true { dfo_arena::wild::zone::wild_ring_loot(ring) } else { 1.0 };
            let mut items: Vec<(bool, Option<f64>)> =
                a[2].as_array().unwrap().iter().map(|s| (s[0] == true, tmpl(&s[1]))).collect();
            wild_loot_after(m, &mut items);
            json!(items.iter().map(|(_, s)| s.map(num)).collect::<Vec<_>>())
        }
        _ => panic!("unknown case {name}"),
    });
}
