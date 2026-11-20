//! The festival's two items (`src/systems/festival/soulCake.js`): the Soul Cake and the Hearth Offering. The account
//! service holds their counts; the pack's stacks are the counts' face, restacked on every answer that carries one,
//! and a face anywhere else a save holds is folded away at load. Their pictures and the offering's placer are the
//! host's.

use dfo_items::{Item, ItemRules};
use dfo_society::guild_words::{t, Words};
use serde_json::{Map, Value};

use super::{HEARTH_OFFERING_TEMPLATE, SOUL_CAKE_TEMPLATE};
use crate::lockpick::item::{mint, number};

const GROUP: &str = "UselessItems2";

pub fn is_soul_cake(item: &Item) -> bool {
    item.is(GROUP, SOUL_CAKE_TEMPLATE)
}
pub fn is_hearth_offering(item: &Item) -> bool {
    item.is(GROUP, HEARTH_OFFERING_TEMPLATE)
}
/// Either face.
pub fn is_festival_face(item: &Item) -> bool {
    is_soul_cake(item) || is_hearth_offering(item)
}
/// `soulCakes(n)`: `n` Soul Cakes (at least one), one stack.
pub fn soul_cakes(rules: &ItemRules, n: f64) -> Item {
    mint(rules, GROUP, SOUL_CAKE_TEMPLATE, n)
}
/// `hearthOffering(n)`.
pub fn hearth_offering(rules: &ItemRules, n: f64) -> Item {
    mint(rules, GROUP, HEARTH_OFFERING_TEMPLATE, n)
}
/// `Math.max(1, it.stackCount ?? 1)`.
fn face_count(it: &Item) -> f64 {
    match it.get("stackCount") {
        None | Some(Value::Null) => 1.0,
        v => {
            let x = number(v);
            if x.is_nan() {
                f64::NAN
            } else {
                x.max(1.0)
            }
        }
    }
}
/// `soulCakesHeld(items)`.
pub fn soul_cakes_held(items: &[Item]) -> f64 {
    items.iter().filter(|it| is_soul_cake(it)).fold(0.0, |s, it| s + face_count(it))
}
fn is_count(n: f64) -> bool {
    n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0 && n >= 0.0
}
fn restack(items: &mut Vec<Item>, n: f64, is: fn(&Item) -> bool, make: impl Fn(f64) -> Item) -> bool {
    if !is_count(n) {
        return false;
    }
    let held: Vec<usize> = (0..items.len()).filter(|&i| is(&items[i])).collect();
    let stack_n = |it: &Item| match it.get("stackCount") {
        None | Some(Value::Null) => Some(1.0),
        Some(v) => v.as_f64(),
    };
    if held.len() == usize::from(n > 0.0) && (n == 0.0 || stack_n(&items[held[0]]) == Some(n)) {
        return false;
    }
    for &i in held.iter().rev() {
        items.remove(i);
    }
    if n > 0.0 {
        items.push(make(n));
    }
    true
}
/// The restack: the pack's Soul Cakes set to the account's count `n`, one stack of n or none. Answers whether the
/// pack changed.
pub fn restack_soul_cakes(rules: &ItemRules, items: &mut Vec<Item>, n: f64) -> bool {
    restack(items, n, is_soul_cake, |n| soul_cakes(rules, n))
}
/// The same for the Hearth Offerings and the account's bowls.
pub fn restack_hearth_offerings(rules: &ItemRules, items: &mut Vec<Item>, n: f64) -> bool {
    restack(items, n, is_hearth_offering, |n| hearth_offering(rules, n))
}
/// `foldStrayFaces(lists, records)`: every face in a save's other lists, or set out in a room's records, folded
/// away. Answers how many.
pub fn fold_stray_faces(lists: &mut [Vec<Item>], records: &mut [Map<String, Value>]) -> f64 {
    let mut n = 0.0;
    for list in lists.iter_mut() {
        for i in (0..list.len()).rev() {
            if is_festival_face(&list[i]) {
                n += face_count(&list.remove(i));
            }
        }
    }
    for r in records.iter_mut() {
        let keys: Vec<String> = r
            .iter()
            .filter(|(_, v)| Item::from_value(v).is_some_and(|it| is_festival_face(&it)))
            .map(|(k, _)| k.clone())
            .collect();
        for k in keys {
            if let Some(v) = r.remove(&k) {
                n += Item::from_value(&v).map_or(1.0, |it| face_count(&it));
            }
        }
    }
    n
}

/// The cards' lines (`SOUL_CAKE_TEXT`).
pub fn cake_card(w: &dyn Words) -> Vec<String> {
    vec![
        t(w, "festival.item.cake.what", "A spiced cake set out for the restless dead.", &[]),
        t(w, "festival.item.cake.use", "The Wyrd Sisters trade for them.", &[]),
    ]
}
pub fn offering_card(w: &dyn Words) -> Vec<String> {
    vec![
        t(w, "festival.item.offering.what", "A bowl for Soul Cakes, under a tallow lantern.", &[]),
        t(w, "festival.item.offering.use", "Use it at your own door to set it out.", &[]),
    ]
}
/// What the offering's Use says where no placer stands.
pub fn offering_cold(w: &dyn Words) -> String {
    t(w, "festival.offering.cold", "Set it out at your own door, while online.", &[])
}
