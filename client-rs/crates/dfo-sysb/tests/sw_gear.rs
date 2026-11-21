//! The starting kit against the JS: conformance/fixtures/sysb/sw_gear.json.

mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_items::rri::Rri;
use dfo_items::ItemRules;
use dfo_loot::generate::Gen;
use dfo_sysb::js::mulberry32;
use dfo_sysb::sw::starting_gear::{starting_kit, KitAsk};

#[test]
fn sw_gear_matches_js() {
    let gen = Gen::new(ItemRules::new(Rri::OFF));
    check("sw_gear.json", 50, |_, a| {
        let mut rolls = mulberry32(f(&a[0]) as u32);
        let ask = KitAsk {
            female: a[2] == json!(true),
            class_index: f(&a[1]),
            is_custom: a[3] == json!(true),
            torches_from_items: a[4] == json!(true),
        };
        Value::Array(starting_kit(&gen, ask, &mut rolls).into_iter().map(|it| Value::Object(it.0)).collect())
    });
}
