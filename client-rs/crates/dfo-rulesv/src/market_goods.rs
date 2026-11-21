//! The rest of `src/systems/tradePack.js` that dfo-economy's `trade_modes` leaves: the pack's `wire`, `take`,
//! `restore` and `give`, `goodItemOf`, and `createMarketGoods` (the Market tab's List form: `goods`, `good` with its
//! taking and undo, `goodName`, `receive`). The refusals, the whole-lot clamp and the weights stay in
//! `dfo_economy::trade_modes`; the market's own refusal is `dfo_economy::market::good_refusal`.
//!
//! A piece's identity is its index in the pack (`items`), so the JS `picks` is that index. What the JS does beside the
//! pack is the caller's: the realm's id stamp before a wire (`stampIds`), letting go of the lit light a taken piece was
//! (`clearLightSourceOnLeave`), and claiming received gold of the home (`gainTold`).
//!
//! shortcut: `take` lifts whole stacks only and refuses a partial count (splitStack's fresh mint is not ported); the
//! market always takes whole stacks. Port inventory.js splitStack when the trade window offers part of a stack.

use dfo_economy::market::{good_refusal, good_refusal_words, StoresForms};
use dfo_economy::market_book::{market_arrived_text, market_back_text};
use dfo_economy::trade_modes::{
    pack_trade_refusal, unwire_lot, whole_lot, WAGON_LOADED_MARKET_WORDS, WAGON_LOADED_TRADE_TEXT,
};
use dfo_items::inventory::is_gold_pieces;
use dfo_items::law::ArenaData;
use dfo_items::naming::NameOpts;
use dfo_items::{Item, ItemRules};
use serde_json::Value;

/// The player's pack as tradePack.js reads its entity: the pieces, the gold, the wagon's load and the realm's locks.
pub struct Pack<'a> {
    pub items: &'a mut Vec<Item>,
    pub gold: &'a mut f64,
    /// `entity.wagonItems.length`.
    pub wagon_items: usize,
    /// The realm's locked ledger keys (`setRealmLocked`).
    pub locked: &'a [String],
}

/// `Math.max(1, item.stackCount ?? 1)`.
fn have(item: &Item) -> f64 {
    let n = match item.get("stackCount") {
        None | Some(Value::Null) => 1.0,
        Some(_) => item.num_or_nan("stackCount"),
    };
    if n.is_nan() {
        n
    } else {
        n.max(1.0)
    }
}

/// The pack's `wire(entries)`: each `(index, count)` piece copied at the count offered (a stack's count written when
/// either side is over one), the lot through the wire's clamp whole, or `None`.
pub fn wire(rules: &ItemRules, arena: &dyn ArenaData, items: &[Item], entries: &[(usize, f64)]) -> Option<Vec<Item>> {
    let recs: Vec<Value> = entries
        .iter()
        .map(|&(at, count)| {
            let mut copy = items[at].clone();
            if have(&items[at]) > 1.0 || count > 1.0 {
                copy.set_num("stackCount", count);
            }
            copy.to_value()
        })
        .collect();
    whole_lot(rules, &Value::Array(recs), arena)
}

/// A lot taken out of the pack: the pieces lifted, and the gold.
#[derive(Clone, Debug)]
pub struct Taken {
    pub taken: Vec<Item>,
    pub gold: f64,
}

/// The pack's `take(entries, gold)`: the lot out of the pack, all or nothing. Every entry must be a piece the pack
/// holds, at a count from one to its stack, that may leave; then each whole stack is lifted (in entry order, each
/// index read before any is lifted) and the gold leaves the purse.
pub fn take(rules: &ItemRules, pack: &mut Pack, entries: &[(usize, f64)], gold: f64) -> Option<Taken> {
    if gold.is_nan() || gold < 0.0 || gold > *pack.gold {
        return None;
    }
    for &(at, count) in entries {
        let item = pack.items.get(at)?;
        if count < 1.0
            || count > have(item)
            || pack_trade_refusal(rules, pack.items, at, pack.wagon_items, pack.locked).is_some()
        {
            return None;
        }
        // shortcut: a partial stack needs splitStack's mint (see the module doc)
        if count < have(item) {
            return None;
        }
    }
    let mut order: Vec<usize> = entries.iter().map(|e| e.0).collect();
    let picked: Vec<Item> = order.iter().map(|&at| pack.items[at].clone()).collect();
    order.sort_unstable_by(|a, b| b.cmp(a));
    order.dedup();
    for at in order {
        pack.items.remove(at);
    }
    *pack.gold -= gold;
    Some(Taken { taken: picked, gold })
}

/// The pack's `restore(handle)`: each whole piece back into the pack (`addItem`), and the gold.
pub fn restore(rules: &ItemRules, pack: &mut Pack, handle: Taken) {
    for it in handle.taken {
        rules.add_item(pack.items, it, false);
    }
    if handle.gold != 0.0 && !handle.gold.is_nan() {
        *pack.gold += handle.gold;
    }
}

/// The pack's `give(received, gold)`: pieces merge into the pack as a pickup does; a gold pile and the gold go to the
/// purse.
pub fn give(rules: &ItemRules, pack: &mut Pack, received: Vec<Item>, gold: f64) {
    for it in received {
        if is_gold_pieces(&it) {
            *pack.gold += match it.get("stackCount") {
                None | Some(Value::Null) => 1.0,
                Some(_) => it.num_or_nan("stackCount"),
            };
        } else {
            rules.add_item(pack.items, it, false);
        }
    }
    if gold != 0.0 && !gold.is_nan() {
        *pack.gold += gold;
    }
}

/// `goodItemOf(rec)`: another player's record as this game holds it, through the wire's clamp, or `None`.
pub fn good_item_of(rules: &ItemRules, arena: &dyn ArenaData, rec: &Value) -> Option<Item> {
    if !dfo_items::js::truthy(Some(rec)) {
        return None;
    }
    rules.valid_loot_list(&Value::Array(vec![rec.clone()]), arena)?.into_iter().next()
}

/// One row of the List form: the piece's index, its name, and why it may not list (the form's words), or `None`.
#[derive(Clone, Debug, PartialEq)]
pub struct GoodRow {
    pub at: usize,
    pub name: String,
    pub why: Option<String>,
}

/// `createMarketGoods(...).goods()`: the pack's pieces as the List form offers them, each with why it may not go.
/// `kept(provenance)` leaves out a crafted piece another act of the counting-house holds.
pub fn goods(
    rules: &ItemRules,
    arena: &dyn ArenaData,
    forms: &StoresForms,
    pack: &Pack,
    kept: &dyn Fn(&str) -> bool,
) -> Vec<GoodRow> {
    let items: &[Item] = pack.items;
    items
        .iter()
        .enumerate()
        .filter(|(_, it)| !it.str("provenance").is_some_and(kept))
        .map(|(at, item)| {
            let why = good_refusal(forms, &item.to_value()).map(str::to_string).or_else(|| {
                wire(rules, arena, items, &[(at, have(item))])
                    .filter(|l| !l.is_empty())
                    .map_or(Some("shape".into()), |_| None)
            });
            let loaded = why.is_none()
                && pack_trade_refusal(rules, items, at, pack.wagon_items, pack.locked) == Some(WAGON_LOADED_TRADE_TEXT);
            let why = match why {
                Some(w) => Some(good_refusal_words(&w).map_or(w, str::to_string)),
                None => loaded.then(|| WAGON_LOADED_MARKET_WORDS.to_string()),
            };
            GoodRow { at, name: rules.item_long_name(item, NameOpts::default()), why }
        })
        .collect()
}

/// `createMarketGoods(...).good(item)`'s `offered`: the piece's record as the wire projects it, or `None`. Its `pick`
/// is `at`.
pub fn good_offered(rules: &ItemRules, arena: &dyn ArenaData, items: &[Item], at: usize) -> Option<Item> {
    wire(rules, arena, items, &[(at, have(&items[at]))])?.into_iter().next()
}

/// `createMarketGoods(...).good(item).take()`: the whole stack at `at` out of the pack, when `item` still stands there
/// and may list and leave; the handle's `restore` is its undo.
pub fn good_take(rules: &ItemRules, forms: &StoresForms, pack: &mut Pack, at: usize, item: &Item) -> Option<Taken> {
    if pack.items.get(at) != Some(item) || good_refusal(forms, &item.to_value()).is_some() {
        return None;
    }
    take(rules, pack, &[(at, have(item))], 0.0)
}

/// `createMarketGoods(...).goodName(rec)`: a record named as the pack names it, or "a piece".
pub fn good_name(rules: &ItemRules, arena: &dyn ArenaData, rec: &Value) -> String {
    good_item_of(rules, arena, rec)
        .map_or_else(|| "a piece".into(), |it| rules.item_long_name(&it, NameOpts::default()))
}

/// `createMarketGoods(...).receive(rec, why)`: a collected record into the pack (the wire's clamp, a bound piece
/// refused, then `give`). Answers the line said (a purchase arrived, a piece come back, or in the pack), or `None`
/// when this game will not hold it.
pub fn receive(
    rules: &ItemRules,
    arena: &dyn ArenaData,
    pack: &mut Pack,
    rec: &Value,
    why: Option<&str>,
) -> Option<String> {
    if !dfo_items::js::truthy(Some(rec)) {
        return None;
    }
    let items = unwire_lot(rules, &Value::Array(vec![rec.clone()]), arena, pack.locked)?;
    let first = items.first()?.clone();
    give(rules, pack, items, 0.0);
    let name = rules.item_long_name(&first, NameOpts::default());
    Some(match why {
        Some("bought") => market_arrived_text(&name),
        Some("returned") => market_back_text(&name),
        _ => format!("{name} is in your pack."),
    })
}
