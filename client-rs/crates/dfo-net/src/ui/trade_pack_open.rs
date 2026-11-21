//! The pack a player trade reads and moves (src/systems/tradePack.js createTradePack), over the entity's save JSON
//! (`items`, `goldPieces`). A piece is named by its row key: its `id`, else its place in `items` (dfo-app's pack line).
//!
//! shortcut: wire() does not stamp item ids (stampItemIds) and give() merges stacks by the item law's addItem but
//! does not light or clear a light source; upgrade when the realm's id stamp is ported.

use std::sync::OnceLock;

use dfo_economy::trade_modes::{pack_fits, pack_trade_refusal, unwire_lot, whole_lot};
use dfo_items::law::NoArena;
use dfo_items::{Item, ItemRules, Rri};
use serde_json::{json, Value};

fn rules() -> &'static ItemRules {
    static RULES: OnceLock<ItemRules> = OnceLock::new();
    RULES.get_or_init(|| ItemRules::new(Rri::default()))
}

/// The goods taken out of the pack (tradePack.js take's handle): each piece with the key of the stack it was split
/// from, and the gold.
#[derive(Debug, Clone, PartialEq)]
pub struct PackHandle {
    pub taken: Vec<(Value, Option<u64>)>,
    pub gold: i64,
}

/// tradePack.js's pack as TradeSession takes it. Entries are `(key, count)`.
pub trait TradePack {
    fn offerable(&self, key: u64) -> Option<String>;
    /// The piece's stack count (at least 1), or None when it is not in the pack.
    fn have(&self, key: u64) -> Option<i64>;
    fn wire(&self, entries: &[(u64, i64)]) -> Option<Vec<Value>>;
    fn unwire(&self, records: &[Value]) -> Option<Vec<Value>>;
    fn picks(&self, entries: &[(u64, i64)]) -> Vec<i64>;
    fn take(&mut self, entries: &[(u64, i64)], gold: i64) -> Option<PackHandle>;
    fn restore(&mut self, h: PackHandle);
    fn give(&mut self, items: &[Value], gold: i64);
    fn fits(&self, their: &[Value], their_gold: i64, mine: &[(u64, i64)], mine_gold: i64) -> bool;
    fn gold(&self) -> i64;
}

/// The pack over one entity's JSON.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EntityPack {
    pub entity: Value,
}

/// A pack row's key (dfo-app online/sheet.rs line_of): the item's `id`, else its place.
pub fn key_of(i: usize, it: &Value) -> u64 {
    it.get("id").and_then(Value::as_f64).map_or(i as u64, |n| n as u64)
}

fn stack_of(it: &Value) -> i64 {
    it.get("stackCount").and_then(Value::as_f64).map_or(1, |n| n as i64).max(1)
}

impl EntityPack {
    pub fn new(entity: Value) -> Self {
        EntityPack { entity }
    }
    fn list(&self) -> Vec<Value> {
        self.entity.get("items").and_then(Value::as_array).cloned().unwrap_or_default()
    }
    fn list_mut(&mut self) -> &mut Vec<Value> {
        if !self.entity["items"].is_array() {
            self.entity["items"] = json!([]);
        }
        self.entity["items"].as_array_mut().expect("items is an array")
    }
    fn at(&self, key: u64) -> Option<usize> {
        self.list().iter().enumerate().position(|(i, it)| key_of(i, it) == key)
    }
    fn items(&self) -> Vec<Item> {
        self.list().iter().filter_map(Item::from_value).collect()
    }
    fn set_gold(&mut self, g: i64) {
        self.entity["goldPieces"] = json!(g);
    }
    /// The live strength the encumbrance reads.
    // shortcut: no IncreasedWeightAllowance multiplier; upgrade when the entity's effects are read here.
    fn max_kg(&self) -> f64 {
        let s = self.entity.pointer("/stats/strength").and_then(Value::as_f64).unwrap_or(f64::NAN);
        dfo_combat::damage::stock::entity_max_encumbrance(s, 0.0)
    }
}

impl TradePack for EntityPack {
    /// packTradeRefusal(item, entity).
    // shortcut: the realm's locked keys are not read (an empty list); the realm refuses a locked piece itself.
    fn offerable(&self, key: u64) -> Option<String> {
        let Some(at) = self.at(key) else { return Some("That is not an item.".into()) };
        let wagon = self.entity.get("wagonItems").and_then(Value::as_array).map_or(0, Vec::len);
        pack_trade_refusal(rules(), &self.items(), at, wagon, &[]).map(str::to_string)
    }
    fn have(&self, key: u64) -> Option<i64> {
        self.at(key).map(|i| stack_of(&self.list()[i]))
    }
    /// wire(entries): a plain copy of each piece, a part of a stack at its count, through wholeLot.
    fn wire(&self, entries: &[(u64, i64)]) -> Option<Vec<Value>> {
        let list = self.list();
        let mut recs = Vec::new();
        for &(key, count) in entries {
            let mut copy = list.get(self.at(key)?)?.clone();
            if stack_of(&copy) > 1 || count > 1 {
                copy["stackCount"] = json!(count);
            }
            recs.push(copy);
        }
        whole_lot(rules(), &Value::Array(recs), &NoArena).map(|v| v.iter().map(Item::to_value).collect())
    }
    /// unwire(records): the wire's clamp, whole or not at all, and no bound piece.
    fn unwire(&self, records: &[Value]) -> Option<Vec<Value>> {
        unwire_lot(rules(), &Value::Array(records.to_vec()), &NoArena, &[])
            .map(|v| v.iter().map(Item::to_value).collect())
    }
    /// picks(entries): each piece's place in `items`, -1 for one not here.
    fn picks(&self, entries: &[(u64, i64)]) -> Vec<i64> {
        entries.iter().map(|&(k, _)| self.at(k).map_or(-1, |i| i as i64)).collect()
    }
    /// take(entries, gold): all or nothing. A part of a stack is lifted off its origin.
    fn take(&mut self, entries: &[(u64, i64)], gold: i64) -> Option<PackHandle> {
        let purse = self.gold();
        if gold < 0 || gold > purse {
            return None;
        }
        for &(key, count) in entries {
            let have = self.have(key)?;
            if count < 1 || count > have || self.offerable(key).is_some() {
                return None;
            }
        }
        let mut taken = Vec::new();
        for &(key, count) in entries {
            let i = self.at(key)?;
            let have = stack_of(&self.list()[i]);
            if count >= have {
                let it = self.list_mut().remove(i);
                taken.push((it, None));
            } else {
                let list = self.list_mut();
                let mut picked = list[i].clone();
                picked["stackCount"] = json!(count);
                list[i]["stackCount"] = json!(have - count);
                taken.push((picked, Some(key)));
            }
        }
        self.set_gold(purse - gold);
        Some(PackHandle { taken, gold })
    }
    /// restore(handle): a split part rejoins its origin, a whole piece goes back in.
    fn restore(&mut self, h: PackHandle) {
        for (it, origin) in h.taken {
            match origin.and_then(|k| self.at(k)) {
                Some(i) => {
                    let n = stack_of(&self.list()[i]) + stack_of(&it);
                    self.list_mut()[i]["stackCount"] = json!(n);
                }
                None => self.give(&[it], 0),
            }
        }
        if h.gold != 0 {
            let g = self.gold();
            self.set_gold(g + h.gold);
        }
    }
    /// give(items, gold): a gold pile goes to the purse, a piece joins the pack as addItem puts it.
    fn give(&mut self, items: &[Value], gold: i64) {
        let mut list: Vec<Item> = self.items();
        let mut purse = self.gold();
        for v in items {
            let Some(it) = Item::from_value(v) else { continue };
            if dfo_items::inventory::is_gold_pieces(&it) {
                purse += stack_of(v);
            } else {
                rules().add_item(&mut list, it, false);
            }
        }
        self.entity["items"] = Value::Array(list.iter().map(Item::to_value).collect());
        self.set_gold(purse + gold);
    }
    fn fits(&self, their: &[Value], their_gold: i64, mine: &[(u64, i64)], mine_gold: i64) -> bool {
        let items = self.items();
        let theirs: Vec<Item> = their.iter().filter_map(Item::from_value).collect();
        let list = self.list();
        let mine: Vec<(Item, f64)> =
            mine.iter().filter_map(|&(k, n)| Some((Item::from_value(list.get(self.at(k)?)?)?, n as f64))).collect();
        let mine_ref: Vec<(&Item, f64)> = mine.iter().map(|(i, n)| (i, *n)).collect();
        let carried = rules().carried_weight(&items, self.gold() as f64);
        let max = self.max_kg();
        // an entity that states no strength is not refused here (its realm judges the load)
        !max.is_finite() || pack_fits(rules(), &theirs, their_gold as f64, &mine_ref, mine_gold as f64, carried, max)
    }
    fn gold(&self) -> i64 {
        self.entity.get("goldPieces").and_then(Value::as_f64).map_or(0, |g| g as i64)
    }
}
