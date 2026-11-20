//! What a player's clothes say of her against the JS: conformance/fixtures/rulesc/b_clothing_standing.json.

mod common;

use common::num;
use dfo_rulesc::systems::clothing_standing as c;
use serde_json::{json, Value};

fn standing(d: ([f64; 5], f64)) -> Value {
    json!({ "groups": d.0.map(num).to_vec(), "temple": num(d.1) })
}

#[test]
fn clothing_standing() {
    common::check("b_clothing_standing.json", 180, |name, a| match name {
        "wornClothing" => json!(c::worn_clothing(&a[0])),
        "dressStanding" => standing(c::dress_standing(&a[0])),
        "applyDressStanding" => {
            let mut e = a[0].clone();
            let d = c::apply_dress_standing(&mut e);
            json!([d.map(standing), e])
        }
        "dressTempleBonus" => num(c::dress_temple_bonus(a[0].as_f64(), a[1].as_f64())),
        _ => panic!("unknown case {name}"),
    });
}
