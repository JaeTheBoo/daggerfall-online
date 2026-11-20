//! src/systems/comeSailAway/comeSailAwayItems.js, src/systems/comeSailAway/comeSailAwayHulls.js VARIANT_NAMES and src/systems/comeSailAway/peaceWay.js peaceWayOf, against the JS.

mod common;
mod netkit;

use dfo_items::item::Item;
use dfo_rulesd::systems::come_sail_away::items::{
    assign_variants_to_shop_items, boat_item_message, boat_item_name, mint_shelf_boat_uids, repair_parts_weights,
};
use dfo_rulesd::systems::come_sail_away::leaves::{peace_way_of, VARIANT_NAMES};
use dfo_sea::js::Mulberry32;
use netkit::{b, f, st};
use serde_json::{json, Value};

fn items(v: &Value) -> Vec<Item> {
    v.as_array().unwrap().iter().map(|x| Item::from_value(x).unwrap()).collect()
}
fn out(l: &[Item]) -> Value {
    json!(l.iter().map(|i| i.to_value()).collect::<Vec<_>>())
}
fn nan_or(v: &Value) -> f64 {
    if v.is_null() {
        f64::NAN
    } else {
        common::f(v)
    }
}

#[test]
fn csa_items() {
    common::check("sys_csa_items.json", 45, |name, args| match name {
        "boatItemName" => json!(boat_item_name(st(args, 0), nan_or(&args[1]), nan_or(&args[2]))),
        "boatItemMessage" => common::num(boat_item_message(f(args, 0), f(args, 1))),
        "variantNames" => json!(VARIANT_NAMES),
        "peaceWayOf" => common::num(peace_way_of(b(args, 0), b(args, 1), b(args, 2))),
        "repairPartsWeights" => {
            let mut l = items(&args[0]);
            let n = repair_parts_weights(&mut l);
            json!([n, out(&l)])
        }
        "mintShelfBoatUids" => {
            let mut l = items(&args[0]);
            let mut k = 100;
            mint_shelf_boat_uids(&mut l, &mut || {
                k += 1;
                json!(k - 1)
            });
            out(&l)
        }
        "assignVariants" => {
            let mut l = items(&args[0]);
            let mut die = Mulberry32::new(f(args, 1) as u32);
            let _ = assign_variants_to_shop_items(&mut l, &mut |lo, hi| lo + (die.next_f64() * (hi - lo)).floor());
            out(&l)
        }
        _ => panic!("unknown case {name}"),
    });
}
