//! `src/systems/comeSailAway/comeSailAwayItems.js`: the boats' parts and deeds - their names, messages, the load's weight repair, the shelf's
//! UIDs and the shelf's variants. Minting them waits on the template rows 1320/1321, which no crate's table holds.
//!
//! Full paths of the JS this module ports: `src/systems/comeSailAway/comeSailAwayItems.js`.

use dfo_items::item::Item;
use dfo_sea::boat::{hull_from_message, packed_hull_weight, HULL_PRICES, HULL_WEIGHTS};
use dfo_sea::tables::HULL_NAMES;
use serde_json::Value;

use super::leaves::VARIANT_NAMES;
use crate::js;

pub const BOAT_PARTS_TEMPLATE: i64 = 1320;
pub const BOAT_DEED_TEMPLATE: i64 = 1321;
pub const BOAT_ITEM_GROUP: &str = "UselessItems2";

fn at<T: Copy>(table: &[T], i: f64) -> Option<T> {
    (i.fract() == 0.0 && i >= 0.0 && i < table.len() as f64).then(|| table[i as usize])
}

/// `boatItemName(name, hull, variant)`: "Parts of Rowboat 'I'"; None where the C#'s arrays would throw.
pub fn boat_item_name(name: &str, hull: f64, variant: f64) -> Option<String> {
    Some(format!("{name} {} '{}'", at(&HULL_NAMES, hull)?, at(&VARIANT_NAMES, variant)?))
}

/// `boatItemMessage(hull, variant)`.
pub fn boat_item_message(hull: f64, variant: f64) -> f64 {
    hull * 10.0 + variant
}

/// `repairPartsWeights(list)`: each boat's parts given its hull's packed weight; how many it changed.
pub fn repair_parts_weights(list: &mut [Item]) -> usize {
    let mut n = 0;
    for item in list.iter_mut() {
        if !item.is_template(BOAT_PARTS_TEMPLATE) {
            continue;
        }
        let message = js::to_int32(js::to_number(item.get("message")));
        let kg = packed_hull_weight(hull_from_message(f64::from(message)) as i64);
        if kg.is_finite() && item.num("weightInKg") != Some(kg) {
            item.set_num("weightInKg", kg);
            n += 1;
        }
    }
    n
}

/// `mintShelfBoatUids(items, uid)`: the shelf's parts and deeds given a UID where they have none.
pub fn mint_shelf_boat_uids(items: &mut [Item], uid: &mut dyn FnMut() -> Value) {
    for item in items.iter_mut() {
        let boat = item.is_template(BOAT_PARTS_TEMPLATE) || item.is_template(BOAT_DEED_TEMPLATE);
        if boat && item.get("UID").is_none_or(Value::is_null) {
            item.set("UID", uid());
        }
    }
}

fn name_of(item: &Item) -> String {
    match item.get("name") {
        None => "undefined".into(),
        Some(v) => js::value_to_string(v),
    }
}

/// `assignVariantsToShopItems(items, range)`: each deed a hull of 1..3, variant I, priced as it; each parts a Rowboat
/// 'I'. `range(min, max)` is Random.Range's int form. None where the C# would throw (a hull off the table).
pub fn assign_variants_to_shop_items(items: &mut [Item], range: &mut dyn FnMut(f64, f64) -> f64) -> Option<()> {
    for item in items.iter_mut() {
        let (hull, deed) = if item.is_template(BOAT_DEED_TEMPLATE) {
            (range(1.0, 4.0), true)
        } else if item.is_template(BOAT_PARTS_TEMPLATE) {
            (0.0, false)
        } else {
            continue;
        };
        item.set_num("message", boat_item_message(hull, 0.0));
        item.set_num("value", at(&HULL_PRICES, hull)?);
        if !deed {
            item.set_num("weightInKg", HULL_WEIGHTS[0]);
        }
        let name = boat_item_name(&name_of(item), hull, 0.0)?;
        item.set("name", Value::String(name));
    }
    Some(())
}
