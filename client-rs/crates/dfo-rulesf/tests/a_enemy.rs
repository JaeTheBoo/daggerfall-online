//! src/characters/enemy/enemyEntity.js and src/characters/enemy/enemyCasting.js castEnemySpell against the JS: conformance/fixtures/rulesf/a_enemy.json.

mod common;

use dfo_rulesf::characters::enemy::{enemy_casting, enemy_entity};
use serde_json::{json, Value};

/// A die that replays the rolls the JS drew.
fn replay(rolls: &Value) -> impl FnMut() -> f64 + '_ {
    let mut it = rolls.as_array().unwrap().iter();
    move || it.next().and_then(Value::as_f64).unwrap()
}

fn triple(v: &Value) -> [f64; 3] {
    let a = v.as_array().unwrap();
    [a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap()]
}

#[test]
fn enemy_matches_js() {
    common::check("a_enemy.json", 200, |name, a| match name {
        "rollEnemyClassMaxHealth" => {
            json!(enemy_entity::roll_enemy_class_max_health(common::f(&a[0]), common::f(&a[1]), &mut replay(&a[2])))
        }
        "makeEnemyEntity" => {
            let career = (!a[2].is_null()).then_some(&a[2]);
            enemy_entity::make_enemy_entity(
                a[0].as_i64().unwrap(),
                &a[1],
                career,
                common::f(&a[3]),
                &mut replay(&a[5]),
                a[4] == json!(true),
                None,
            )
            .unwrap_or(Value::Null)
        }
        "applyProgressionScaling" => {
            let mut e = a[0].clone();
            enemy_entity::apply_progression_scaling(&mut e, &a[1]);
            // the Rust writes the JS NaN as null; these keys are numbers in the JS answer
            for k in ["skills", "maxHealth", "health"] {
                if let Some(v) = e.get_mut(k).filter(|v| v.is_null()) {
                    *v = common::num(f64::NAN);
                }
            }
            e
        }
        "castEnemySpell" => {
            let ai = &a[3];
            let caster = enemy_casting::Caster {
                feet: triple(&ai["feet"]),
                centre_offset: ai.get("centreOffset").and_then(Value::as_f64),
                height: ai.get("height").and_then(Value::as_f64),
                magicka: a[4].as_f64(),
            };
            let free = a[0] == json!(true);
            match enemy_casting::cast_enemy_spell(
                free,
                a[1] == json!(true),
                &caster,
                common::f(&a[5]),
                a[2].as_i64().unwrap(),
            ) {
                None => json!({"ok": false, "magicka": a[4], "log": []}),
                Some(p) => {
                    let mut log = vec![json!(["sound", p.from])];
                    if p.sparkles {
                        log.push(json!(["sparkles"]));
                    }
                    log.push(match p.arm {
                        enemy_casting::CastArm::OnCaster => json!(["self"]),
                        enemy_casting::CastArm::Blast => json!(["blast", p.from]),
                        enemy_casting::CastArm::Missile => json!(["missile", p.from]),
                    });
                    json!({"ok": true, "magicka": p.magicka.map_or(a[4].clone(), |m| json!(m)), "log": log})
                }
            }
        }
        _ => panic!("unknown case {name}"),
    });
}
