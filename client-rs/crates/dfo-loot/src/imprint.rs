//! The imprint's law (`src/systems/loot/lootImprint.js`): a Rare, known, not worn and not imprinted yet, takes the
//! power of a found Legendary of its own group, for 20 Welkynd Shards and 5,000 gold. Which Legendaries are found is
//! asked of `found` (a codex's). The payer's shards and gold are the caller's: it hands in what the payer holds and
//! spends the price when the imprint is made.

use dfo_items::Item;
use serde_json::Value;

use crate::rarity::{identified, Ladder, LegendaryRec};

/// What an imprint costs: shards, then gold.
pub const IMPRINT_PRICE_SHARDS: f64 = 20.0;
pub const IMPRINT_PRICE_GOLD: f64 = 5000.0;
/// The vendor the codex's record rides a save's `modData` under.
pub const CODEX_SAVE_VENDOR: &str = "LootCodex";

/// `CODEX_ID_RE`: `/^[a-z0-9][a-z0-9-]{0,63}$/`.
pub fn codex_id_ok(id: &str) -> bool {
    let b = id.as_bytes();
    let ok = |c: &u8| c.is_ascii_lowercase() || c.is_ascii_digit();
    !b.is_empty() && b.len() <= 64 && ok(&b[0]) && b[1..].iter().all(|c| ok(c) || *c == b'-')
}

/// `Number.isSafeInteger(v) && v >= 0`.
pub(crate) fn whole_day(v: &Value) -> bool {
    v.as_f64().is_some_and(|d| d.fract() == 0.0 && d.abs() <= 9_007_199_254_740_991.0 && d >= 0.0)
}

/// `codexFoundIn(r)(id)`: whether a codex as a save holds it has found Legendary `id`.
pub fn codex_found_in(ladder: &Ladder, r: &Value, id: &str) -> bool {
    let Some(m) = r.get("legendary").and_then(Value::as_object) else { return false };
    codex_id_ok(id) && m.get(id).is_some_and(whole_day) && ladder.legendary_by_id(id).is_some()
}

/// `imprintChoicesOf(item, found)`: the found Legendaries of the Rare's group with a power it can use.
pub fn imprint_choices_of<'l>(ladder: &'l Ladder, item: &Item, found: &dyn Fn(&str) -> bool) -> Vec<&'l LegendaryRec> {
    if item.str("rarity") != Some("rare") {
        return Vec::new();
    }
    ladder
        .all_legendaries()
        .filter(|r| {
            Ladder::record_fits_group(r, item)
                && found(&r.id)
                && ladder.power_fits(item, ladder.power_of(&r.id).as_ref())
        })
        .collect()
}

/// `imprintRefusalOf(item, recordId, player, found)`: 'off', 'not', 'unknown', 'worn', 'imprinted', 'unfound',
/// 'shards', 'gold', or `None`. `shards` and `gold` are what the payer holds.
pub fn imprint_refusal_of(
    ladder: &Ladder,
    item: &Item,
    record_id: &str,
    shards: f64,
    gold: f64,
    found: &dyn Fn(&str) -> bool,
) -> Option<&'static str> {
    if !ladder.on {
        return Some("off");
    }
    if item.str("rarity") != Some("rare") {
        return Some("not");
    }
    if !identified(item) {
        return Some("unknown");
    }
    if item.get("equipSlot").is_some_and(|v| !v.is_null()) {
        return Some("worn");
    }
    if item.get("imprint").is_some_and(Value::is_string) {
        return Some("imprinted");
    }
    if !imprint_choices_of(ladder, item, found).iter().any(|r| r.id == record_id) {
        return Some("unfound");
    }
    if shards < IMPRINT_PRICE_SHARDS {
        return Some("shards");
    }
    if gold < IMPRINT_PRICE_GOLD {
        return Some("gold");
    }
    None
}

/// `imprintPieceOf(item, recordId, player, found)`: the power taken; the caller spends `IMPRINT_PRICE_*`. `in_pack` is
/// whether the piece is in the payer's pack ('gone' when not).
pub fn imprint_piece_of(
    ladder: &Ladder,
    item: &mut Item,
    record_id: &str,
    in_pack: bool,
    shards: f64,
    gold: f64,
    found: &dyn Fn(&str) -> bool,
) -> Result<(), &'static str> {
    if !in_pack {
        return Err("gone");
    }
    if let Some(why) = imprint_refusal_of(ladder, item, record_id, shards, gold, found) {
        return Err(why);
    }
    item.set("imprint", Value::from(record_id));
    Ok(())
}
