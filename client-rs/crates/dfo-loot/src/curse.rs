//! The temple's lifting of a curse (`src/systems/loot/lootCurse.js`): its price, the pieces a temple sees a curse on,
//! why a lifting is refused, and the lifting itself. The payer's gold is the caller's: it hands in what the payer
//! holds and takes the answered price off the purse.

use dfo_items::Item;
use serde_json::Value;

use crate::rarity::mint::{is_cursed, is_damned};
use crate::rarity::{identified, Ladder};
use crate::shared::{js, round};

/// The least a lifting costs, in gold.
pub const LIFT_FLOOR: f64 = 300.0;
/// The share of the piece's own price a lifting costs above the floor.
pub const LIFT_SHARE: f64 = 0.25;

/// `liftPrice(item)`: a quarter of the piece's price, at least `LIFT_FLOOR`; `None` for a piece with no curse.
pub fn lift_price(ladder: &Ladder, item: &Item) -> Option<f64> {
    if !is_cursed(item) {
        return None;
    }
    let value = item.get("value").and_then(Value::as_f64).filter(|v| v.is_finite());
    let value = value.unwrap_or_else(|| ladder.rules.item_base_value(item));
    Some(js::max(LIFT_FLOOR, round(value * LIFT_SHARE)))
}

/// `cursedKnown(items)`: the pieces a temple sees a curse on - cursed and identified. Answers their indices.
pub fn cursed_known(items: &[Item]) -> Vec<usize> {
    (0..items.len()).filter(|&i| is_cursed(&items[i]) && identified(&items[i])).collect()
}

/// `liftRefusal(item, player)`: 'off', 'not', 'unknown', 'damned', 'worn', 'gold', or `None`. `gold` is what the payer
/// holds (`totalGoldAmount`).
pub fn lift_refusal(ladder: &Ladder, item: &Item, gold: f64) -> Option<&'static str> {
    if !ladder.on {
        return Some("off");
    }
    if !is_cursed(item) {
        return Some("not");
    }
    if !identified(item) {
        return Some("unknown");
    }
    if is_damned(item) {
        return Some("damned");
    }
    if item.get("equipSlot").is_some_and(|v| !v.is_null()) {
        return Some("worn");
    }
    if gold < lift_price(ladder, item).unwrap_or(f64::NAN) {
        return Some("gold");
    }
    None
}

/// `makerLaid(e)`: a row an item maker laid (it carries its cost).
fn maker_laid(e: &Value) -> bool {
    e.get("enchantCost").is_some()
}

/// `liftCurse(item, player)`: the drawback out of the piece's enchantments and its mark gone; the line and price kept.
/// `in_pack` is whether the piece is in the payer's pack ('gone' when not). Answers the price to take off the payer's
/// purse, or the reason, with nothing changed.
pub fn lift_curse(ladder: &Ladder, item: &mut Item, in_pack: bool, gold: f64) -> Result<f64, &'static str> {
    if !in_pack {
        return Err("gone");
    }
    if let Some(why) = lift_refusal(ladder, item, gold) {
        return Err(why);
    }
    let price = lift_price(ladder, item).unwrap_or(f64::NAN);
    let c = item.get("cursed").cloned().unwrap_or(Value::Null);
    let list = item.get("enchantments").and_then(Value::as_array).cloned().unwrap_or_default();
    let at = list.iter().rposition(|e| {
        !maker_laid(e) && js::strict_eq(e.get("type"), c.get("type")) && js::strict_eq(e.get("param"), c.get("param"))
    });
    let kept: Vec<Value> = list.into_iter().enumerate().filter(|(i, _)| Some(*i) != at).map(|(_, e)| e).collect();
    item.set("enchantments", Value::Array(kept));
    item.0.shift_remove("cursed");
    Ok(price)
}
