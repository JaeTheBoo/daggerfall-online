//! The enchant chain the item maker ends in: `src/systems/enchanting.js` applyEnchantments (DFU's SetEnchantments),
//! the created payloads it fires (`src/systems/enchantments.js` doEnchantedPayloads, classicEnchantmentType) and the
//! owner's unequip (`src/systems/equip.js` unequipItem).
//!
//! The payloads that fire on a made item are four: FeatherWeight (0.25 kg), ExtraWeight (four times the weight),
//! SoulBound (the bound soul's gem taken from the owner's pack, src/systems/mysticism.js removeFilledTrap) and HealthLeech (its
//! clock started). The unequip clears the owner's slots that hold the piece; the armour give-back and the Unequipped
//! payloads are the host's (src/systems/equip.js unequipSlot), so the slots cleared are answered for it to run them.

use dfo_items::{js, Item, ItemRules};
use serde_json::{json, Value};

/// SetEnchantments' `maxEnchantments`. The loop adds a row before it tests, so eleven rows are stored.
pub const MAX_ENCHANTMENTS: usize = 10;

/// What applyEnchantments throws for no rows.
pub const NO_ROWS: &str = "applyEnchantments: enchantments cannot be null or empty";

/// FeatherWeight's weight (FeatherWeight.cs).
pub const FEATHER_WEIGHT_KG: f64 = 0.25;

/// `classicEnchantmentType(type)`: a catalogue key as its classic type number (`None`'s for a key the table lacks);
/// anything else as it is.
pub fn classic_enchantment_type(kind: Option<&Value>) -> Option<Value> {
    match kind {
        Some(Value::String(k)) => {
            let law = dfo_items::lawdata::LawData::get();
            let n = law.t(k);
            Some(js::number(if n.is_nan() { law.t("None") } else { n }))
        }
        other => other.cloned(),
    }
}

/// The created payload a row fires (`REGISTRY.get(classicEnchantmentType(e.type))` with the Enchanted flag).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Created {
    FeatherWeight,
    ExtraWeight,
    SoulBound,
    HealthLeech,
}

fn created_of(row: &Value) -> Option<Created> {
    let n = classic_enchantment_type(row.get("type"))?.as_f64()?;
    let law = dfo_items::lawdata::LawData::get();
    [
        ("FeatherWeight", Created::FeatherWeight),
        ("ExtraWeight", Created::ExtraWeight),
        ("SoulBound", Created::SoulBound),
        ("HealthLeech", Created::HealthLeech),
    ]
    .into_iter()
    .find(|(k, _)| law.t(k) == n)
    .map(|(_, c)| c)
}

/// `doEnchantedPayloads(item, enchantments, { entity, nowMinutes })`: each row's created payload, in order.
/// `pack` is the owner's pack (`entity.items`; None with no owner), `now_minutes` the classic-minute clock. `at` is
/// where the pack holds the piece itself, if it does: answered moved past the gems taken, or None when the bound
/// soul's gem taken was the piece (the JS lays the rows on a piece the pack no longer holds).
pub fn do_enchanted_payloads(
    rules: &ItemRules,
    item: &mut Item,
    rows: &[Value],
    mut pack: Option<&mut Vec<Item>>,
    now_minutes: f64,
    mut at: Option<usize>,
) -> Option<usize> {
    for row in rows {
        match created_of(row) {
            None => {}
            Some(Created::FeatherWeight) => item.set_num("weightInKg", FEATHER_WEIGHT_KG),
            Some(Created::ExtraWeight) => {
                let kg = item.num("weightInKg").filter(|x| x.is_finite()).unwrap_or_else(|| rules.unit_weight_kg(item));
                item.set_num("weightInKg", kg * 4.0);
            }
            Some(Created::SoulBound) => {
                // only a newly consumed soul rearms a binding
                let param = row.get("param").and_then(Value::as_f64).unwrap_or(f64::NAN);
                if let Some(list) = pack.as_deref_mut() {
                    let mut values: Vec<Value> = list.iter().map(Item::to_value).collect();
                    let was = values.clone();
                    let taken = dfo_sysa::mysticism::remove_filled_trap(&mut values, param);
                    *list = values.iter().filter_map(Item::from_value).collect();
                    if taken.is_some() {
                        item.0.remove("soulBoundReleased");
                        if values.len() < was.len() {
                            // a gem was taken out: the indexes past it move down one
                            if let (Some(i), Some(gone)) =
                                (at, (0..was.len()).find(|&j| values.get(j) != Some(&was[j])))
                            {
                                at = if gone == i { None } else { Some(if gone < i { i - 1 } else { i }) };
                            }
                        } else if at.is_some_and(|i| values.get(i) != was.get(i)) {
                            // Azura's Star is emptied in place, not taken: when it is the piece, the piece is emptied
                            item.set("trappedSoulType", Value::Null);
                        }
                    }
                }
            }
            Some(Created::HealthLeech) => item.set_num("timeHealthLeechLastUsed", now_minutes),
        }
    }
    at
}

/// `unequipItem(entity, item)` (DFU UnequipItem): every slot that holds the piece (`worn`, found by identity) is
/// cleared, and the piece's `equipSlot` mark goes. Answers the slots cleared, for the host's
/// unequipSlot (the slot emptied, the armour given back, the Unequipped payloads).
pub fn unequip_item(worn: &[usize], item: &mut Item) -> Vec<usize> {
    if !worn.is_empty() {
        item.0.remove("equipSlot");
    }
    worn.to_vec()
}

/// unequipItem's search (`slots[i] === item`) over a host's equip table that holds pack pieces by their index: each
/// slot and the pack index of the piece in it (None: a piece that is not the pack's, such as a record copy). The
/// slots that hold the piece at pack index `at` itself, for [`Owner::worn`]; a piece equal to it elsewhere is not it.
pub fn held_slots(table: &[(usize, Option<usize>)], at: usize) -> Vec<usize> {
    table.iter().filter(|(_, held)| *held == Some(at)).map(|(slot, _)| *slot).collect()
}

/// The owner a made piece is laid on (SetEnchantments' second parameter): its pack, where the pack holds the piece
/// (`at`), and the slots of its equip table that hold the piece itself (`worn`). The JS finds those by identity, not
/// by the piece's `equipSlot` mark; a record copy has no identity, so the host, which holds the table, names them.
pub struct Owner<'a> {
    pub items: &'a mut Vec<Item>,
    pub at: Option<usize>,
    pub worn: &'a [usize],
}

/// What laying the rows did to the owner: the slots cleared (for the host's unequipSlot) and where the pack now holds
/// the piece (None: not held, or its own gem was the soul taken).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Laid {
    pub cleared: Vec<usize>,
    pub at: Option<usize>,
}

/// `applyEnchantments(item, enchantments, { owner, nowMinutes })`: the rows laid on the piece. At most eleven new
/// rows (DFU's add-then-test loop), counted with the rows a kept piece already holds (keptEnchantments: a crafted
/// jewel's, a Rare's, a Gilded's; `ladder_on` is lootRarityOn); their created payloads fired; the piece taken off
/// the owner; the rows stored by classic type number after the kept ones; the piece identified. Err for no rows (the
/// JS throws). The host writes the piece back at the answered `at`.
pub fn apply_enchantments(
    rules: &ItemRules,
    item: &mut Item,
    enchantments: &[Value],
    owner: Option<Owner>,
    now_minutes: f64,
    ladder_on: bool,
) -> Result<Laid, &'static str> {
    if enchantments.is_empty() {
        return Err(NO_ROWS);
    }
    let mut applied: Vec<Value> = enchantments.iter().take(MAX_ENCHANTMENTS + 1).cloned().collect();
    let rows = item.get("enchantments").and_then(Value::as_array).cloned().unwrap_or_default();
    let item_v = item.to_value();
    let kept =
        if !rows.is_empty() && dfo_magic::enchant::kept_cost(&item_v, ladder_on).is_some() { rows } else { Vec::new() };
    applied.truncate((MAX_ENCHANTMENTS + 1).saturating_sub(kept.len()));
    let (pack, at, worn) = match owner {
        Some(o) => (Some(o.items), o.at, o.worn),
        None => (None, None, &[][..]),
    };
    let at = do_enchanted_payloads(rules, item, &applied, pack, now_minutes, at);
    let cleared = unequip_item(worn, item);
    let laid = applied.into_iter().map(|mut e| {
        if let Some(o) = e.as_object_mut() {
            match classic_enchantment_type(o.get("type")) {
                Some(t) => o.insert("type".into(), t),
                None => o.remove("type"),
            };
        }
        e
    });
    item.set("enchantments", Value::Array(kept.into_iter().chain(laid).collect()));
    item.set("isIdentified", json!(true));
    Ok(Laid { cleared, at })
}
