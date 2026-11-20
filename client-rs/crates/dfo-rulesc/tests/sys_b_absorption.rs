//! Spell absorption against the JS: conformance/fixtures/rulesc/b_absorption.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::absorption as a;
use serde_json::{json, Value};

fn roller(v: &Value) -> impl FnMut() -> f64 {
    let list: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    move || {
        i += 1;
        *list.get(i - 1).expect("the Rust drew more rolls than the JS")
    }
}

#[test]
fn absorption() {
    common::check("b_absorption.json", 220, |name, x| match name {
        "absorbRefund" => num(a::absorb_refund(dfo_rulesc::js::to_number(Some(&x[0])))),
        "careerAbsorbs" => json!(a::career_absorbs(Some(&x[0]), x[1].as_bool().unwrap(), x[2].as_bool().unwrap())),
        "spellAbsorptionChance" => num(a::spell_absorption_chance(Some(&x[0]).filter(|v| !v.is_null()))),
        "tryAbsorption" => {
            let c = &x[3];
            let ctx = a::AbsorbCtx {
                day: c["day"].as_bool().unwrap(),
                inside: c["inside"].as_bool().unwrap(),
                absorbing: c["absorbing"].as_bool().unwrap(),
                paid: f(&c["paid"]),
            };
            num(a::try_absorption(x[0].as_bool().unwrap(), f(&x[1]), Some(&x[2]), &ctx, &[], &mut roller(&x[4])))
        }
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn a_registered_chance_drinks_the_spell() {
    let t = json!({ "maxMagicka": 100, "magicka": 0, "career": {} });
    let ctx = a::AbsorbCtx { inside: true, ..Default::default() };
    assert_eq!(a::try_absorption(true, 12.0, Some(&t), &ctx, &[100.0], &mut || 0.5), 12.0);
    assert_eq!(a::try_absorption(true, 12.0, Some(&t), &ctx, &[f64::NAN, 0.0], &mut || 0.5), 0.0);
}
