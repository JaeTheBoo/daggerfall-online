//! Stealing and its mark: the theft basket and the rolls a theft makes where the server does not judge it
//! (src/systems/theft.js, DaggerfallInventoryWindow / DaggerfallTradeWindow), and the stolen mark a piece carries
//! (src/systems/stolenGoods.js). Pieces are named by the host's id for each record (the JS compares references).
//!
//! CLIENT-DECIDES: `privatePropertyTheft` (src/systems/theft.js:47) and `shopliftAttempt` (src/systems/theft.js:91) roll detection on the
//! page where the server does not judge the theft (src/systems/stockTheft.js theftServed false). The server needs the basket,
//! the Pickpocket skill and the shop's quality to roll it itself, as src/net/realm/theftLaw.js does for stocked rooms.

use std::collections::HashSet;

use dfo_combat::damage::dice100;
use dfo_combat::damage::rules::calculate_shoplifting_chance;
use serde_json::Value;

/// `theftBasket(before, after)`: what left the owner's keeping, in the keeping's order.
pub fn theft_basket(before: &[u64], after: &[u64]) -> Vec<u64> {
    let kept: HashSet<u64> = after.iter().copied().collect();
    before.iter().copied().filter(|it| !kept.contains(it)).collect()
}

/// `shopliftingLoad(basket)`: `trunc(total weight) + count`. `total_weight` is the basket's
/// src/systems/inventory.js totalWeight (dfo-items `total_weight`).
pub fn shoplifting_load(total_weight: f64, count: usize) -> f64 {
    total_weight.trunc() + count as f64
}

/// A theft's roll: the load, the chance of being seen, and whether it was seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TheftRoll {
    /// `weightAndNumItems`.
    pub load: f64,
    /// The chance of being seen, 5..95.
    pub chance: f64,
    /// Seen: detected (private property) or caught (a shop's counter).
    pub seen: bool,
}

fn roll(total_weight: f64, count: usize, pickpocket: f64, quality: f64, roll01: f64) -> TheftRoll {
    let load = shoplifting_load(total_weight, count);
    let chance = calculate_shoplifting_chance(pickpocket, quality, load);
    TheftRoll { load, chance, seen: dice100(chance, roll01) }
}

/// `privatePropertyTheft({ basket, pickpocketSkill, shopQuality, rolls })`: None for an empty basket.
pub fn private_property_theft(
    total_weight: f64,
    count: usize,
    pickpocket: f64,
    quality: f64,
    roll01: f64,
) -> Option<TheftRoll> {
    (count > 0).then(|| roll(total_weight, count, pickpocket, quality, roll01))
}

/// `shopliftAttempt(...)`: the open shop's shoplift; no empty-basket gate (the window's `cost > 0` gates it).
pub fn shoplift_attempt(total_weight: f64, count: usize, pickpocket: f64, quality: f64, roll01: f64) -> TheftRoll {
    roll(total_weight, count, pickpocket, quality, roll01)
}

/// `shopShelfTheft(keeping, after)`: any piece of the shop's gone out of its keeping.
pub fn shop_shelf_theft(keeping: &[u64], after: &[u64]) -> bool {
    !theft_basket(keeping, after).is_empty()
}

/// The mark's field (`STOLEN_MARK`).
pub const STOLEN_MARK: &str = "stolen";

/// `markStolen(items)`: every object piece (not an array) marked.
pub fn mark_stolen(items: &mut [Value]) {
    for it in items {
        if let Some(o) = it.as_object_mut() {
            o.insert(STOLEN_MARK.into(), Value::Bool(true));
        }
    }
}

/// `clearStolen(item)`: the field absent.
pub fn clear_stolen(item: &mut Value) {
    if let Some(o) = item.as_object_mut() {
        o.remove(STOLEN_MARK);
    }
}

/// `takenFromKeeping(keeping, source, moved)`: a take off the owner's piece marks the moved record and adds it to
/// the keeping. Answers whether it marked: on true the host marks `moved` ([`mark_stolen`]).
pub fn taken_from_keeping(keeping: Option<&mut HashSet<u64>>, source: u64, moved: u64) -> bool {
    let Some(k) = keeping.filter(|k| k.contains(&source)) else { return false };
    k.insert(moved);
    true
}

/// `returnedToKeeping(keeping, source, moved)`: whether the piece put back is the owner's; on true the host clears
/// its mark ([`clear_stolen`]) before it lands.
pub fn returned_to_keeping(keeping: Option<&HashSet<u64>>, source: u64) -> bool {
    keeping.is_some_and(|k| k.contains(&source))
}

/// `landedInKeeping(keeping, source, moved, held)`: where the owner's piece came to rest joins the keeping, and a
/// moved record that merged leaves it.
pub fn landed_in_keeping(keeping: Option<&mut HashSet<u64>>, source: u64, moved: u64, held: u64) -> bool {
    let Some(k) = keeping.filter(|k| k.contains(&source)) else { return false };
    if held != moved {
        k.remove(&moved);
    }
    k.insert(held);
    true
}

/// `piecesOf(items)`: how many pieces a list holds, a stack counting its own.
pub fn pieces_of(items: &[Value]) -> f64 {
    items
        .iter()
        .map(|it| match it.get("stackCount").and_then(Value::as_f64) {
            Some(n) if n.fract() == 0.0 && n > 0.0 => n,
            _ => 1.0,
        })
        // reduce from 0: f64's own sum of nothing is -0
        .fold(0.0, |n, k| n + k)
}

/// `confiscatedText(n)`, English.
pub fn confiscated_text(n: f64) -> String {
    let what = if n == 1.0 { "item" } else { "items" };
    format!("The guards take the stolen goods you carried ({} {what}).", crate::js::number_to_string(n))
}

/// `stolenLine()`, English.
pub const STOLEN_LINE: &str =
    "Stolen. Merchants buy it but never sell it on, and the court takes it if you are convicted.";
/// `stolenTag()`, English.
pub const STOLEN_TAG: &str = "Stolen";
