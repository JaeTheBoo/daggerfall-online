//! src/systems/thunderlock.js: the pellets' count and spending and a find's stack, against the JS.

mod common;
mod netkit;

use dfo_items::item::Item;
use dfo_rulesd::systems::thunderlock::{pellet_count, pellet_find_stack, spend_pellet};
use dfo_sea::js::Mulberry32;
use netkit::f;
use serde_json::{json, Value};

fn items(v: &Value) -> Vec<Item> {
    v.as_array().unwrap().iter().map(|x| Item::from_value(x).unwrap()).collect()
}

#[test]
fn thunderlock() {
    common::check("sys_thunderlock.json", 40, |name, args| match name {
        "pelletCount" => common::num(pellet_count(&items(&args[0]))),
        "spendPellet" => {
            let mut l = items(&args[0]);
            let ok = spend_pellet(&mut l);
            json!([ok, l.iter().map(|i| i.to_value()).collect::<Vec<_>>()])
        }
        "pelletFindStack" => {
            let mut die = Mulberry32::new(f(args, 0) as u32);
            common::num(pellet_find_stack(&mut || die.next_f64()))
        }
        "pelletFindStackAt" => common::num(pellet_find_stack(&mut || f(args, 0))),
        _ => panic!("unknown case {name}"),
    });
}
