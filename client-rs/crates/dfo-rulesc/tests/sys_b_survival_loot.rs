//! The food a corpse carries and survival's switch against the JS: conformance/fixtures/rulesc/b_survival_loot.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::survival::{env, loot, switch};
use serde_json::{json, Value};

fn roller(v: &Value) -> impl FnMut() -> f64 {
    let list: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    move || {
        i += 1;
        *list.get(i - 1).expect("the Rust drew more rolls than the JS")
    }
}

fn shown(d: &loot::Drop) -> Value {
    json!([d.template, num(d.stack_count), d.water.map(num), d.spoiled])
}

#[test]
fn survival_loot() {
    common::check("b_survival_loot.json", 700, |name, a| match name {
        "isAnimal" => json!(loot::is_animal(&a[0])),
        "isHumanoid" => json!(loot::is_humanoid(&a[0])),
        "corpseFood" => {
            let out = loot::corpse_food(Some(&a[1]), a[2].as_f64(), &mut roller(&a[0]));
            Value::Array(out.iter().map(shown).collect())
        }
        "humanoidFood" => shown(&loot::humanoid_food(&mut roller(&a[0]))),
        "fullEnv" => Value::Object(env::full_env(a[0].as_object().unwrap())),
        "restGateEnv" => {
            let e = |k: &str| dfo_rulesc::js::truthy(a[1].get(k));
            let (w, fire, inside) = env::rest_gate_env(a[0].as_f64(), e("byFire"), e("insideBuilding"));
            json!({ "tempWord": w, "byFire": fire, "insideBuilding": inside })
        }
        "tierOfStored" => json!(switch::tier_of_stored(Some(&a[0]))),
        _ => panic!("unknown case {name}"),
    });
}
