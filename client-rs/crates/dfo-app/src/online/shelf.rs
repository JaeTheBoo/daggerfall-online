//! A shop's shelf online (src/systems/stockLists.js over net/realm/stockBook.js, worldModes.js openShelf and
//! commitTrade's Buy arm): the shelf's list is the home's roll, the trade window buys off it at the counter's terms the
//! server named, and a purchase lands in the save and is told to the home as arrivals (packWatch.js `as`, each with the
//! list it came off and what the counter was paid), whose refusal gives the gold back.

use dfo_economy::trade_modes::{calculate_trade_price, CostOptions, Counter as Shop, Skills};
use dfo_intent::{Item, Player, Trade, TradeAsk, TradeKind};
use serde_json::{json, Value};

/// The ids the shelf's pieces show under, apart from the pack's own.
const SHELF_ID_BASE: u64 = 9_000_000;

/// The open shelf: the list it rolled, the pieces staged to buy, and the counter's terms.
#[derive(Debug, Clone)]
pub struct Shelf {
    /// The list's name (`shelf:<i>`), which a bought piece's arrival names.
    pub at: String,
    pub list: Vec<Value>,
    /// The shelf pieces staged (their places in `list`).
    pub staged: Vec<usize>,
    /// The counter's quality and price index (stockRolls.js counterTerms `qy`, `pa`); the room's quality when unsaid.
    pub quality: f64,
    pub adjust: Option<f64>,
}

/// A purchase told to the home: each arrival's id, the save id it landed under, and what it cost.
pub type Told = Vec<(String, u64, i64)>;

impl Shelf {
    /// The home's roll answered (realmHome.js rollAnswer): the first list, and the terms when named.
    pub fn from_roll(at: String, f: &Value, room_quality: f64) -> Result<Shelf, String> {
        if f["ok"] != json!(true) {
            return Err(f["why"].as_str().unwrap_or("refused").to_string());
        }
        let list = f["ls"].get(0).and_then(Value::as_array).cloned().unwrap_or_default();
        let terms = f["qy"].as_i64().zip(f["pa"].as_i64());
        Ok(Shelf {
            at,
            list,
            staged: Vec::new(),
            quality: terms.map_or(room_quality, |(q, _)| q as f64),
            adjust: terms.map(|(_, a)| a as f64),
        })
    }

    fn line(&self, k: usize, p: &Player) -> Option<Item> {
        let it = dfo_items::Item::from_value(self.list.get(k)?)?;
        Some(Item { id: SHELF_ID_BASE + k as u64, ..super::sheet::line_of(k, &it, p) })
    }

    /// What one shelf piece costs at this counter (tradeCost "Buy", then calculateTradePrice buying, online).
    fn price_of(&self, k: usize, skills: Skills) -> i64 {
        let Some(it) = self.list.get(k).and_then(dfo_items::Item::from_value) else { return 0 };
        let shop =
            Shop { rules: crate::itemart::rules(), online: true, condition_prices: false, wagon_wear_prices: false };
        let o = CostOptions {
            quality: self.quality,
            price_adjustment: self.adjust,
            holiday: 0.0,
            guild: None,
            reduced_repair_cost: None,
            reduced_identify_cost: None,
            using_identify_spell: false,
            is_being_repaired: None,
        };
        let cost = shop.trade_cost("Buy", std::slice::from_ref(&it), &o).cost;
        calculate_trade_price(cost, self.quality, skills, false, true) as i64
    }

    /// The trade window over the shelf: its wares not staged on the right, the staged ones in the pack, the bill.
    pub fn show(&self, p: &mut Player, skills: Skills) {
        let staged_ids: Vec<u64> = self.staged.iter().map(|k| SHELF_ID_BASE + *k as u64).collect();
        p.items.retain(|i| i.id < SHELF_ID_BASE || staged_ids.contains(&i.id));
        for k in &self.staged {
            if !p.items.iter().any(|i| i.id == SHELF_ID_BASE + *k as u64) {
                p.items.extend(self.line(*k, p));
            }
        }
        let remote =
            (0..self.list.len()).filter(|k| !self.staged.contains(k)).filter_map(|k| self.line(k, p)).collect();
        let cost = self.staged.iter().map(|k| self.price_of(*k, skills)).sum();
        let title = p.trade.as_ref().and_then(|t| t.title.clone());
        p.trade = Some(Trade { mode: TradeKind::Buy, remote, cost, title, ..Trade::default() });
    }

    /// A trade press on the shelf's window; whether it was one, and the purchase to tell the home on a Confirm.
    pub fn press(
        &mut self,
        a: &TradeAsk,
        p: &mut Player,
        save: &mut Value,
        skills: Skills,
    ) -> (bool, Option<(Told, Value)>) {
        let k_of = |id: u64| id.checked_sub(SHELF_ID_BASE).map(|k| k as usize);
        let mut bought = None;
        match a {
            TradeAsk::Pick { item, remote: true } => match k_of(*item).filter(|k| *k < self.list.len()) {
                Some(k) if !self.staged.contains(&k) => self.staged.push(k),
                _ => return (false, None),
            },
            TradeAsk::Pick { item, remote: false } => {
                match k_of(*item).and_then(|k| self.staged.iter().position(|s| *s == k)) {
                    Some(at) => {
                        self.staged.remove(at);
                    }
                    None => return (true, None),
                }
            }
            TradeAsk::Clear => self.staged.clear(),
            TradeAsk::Confirm => bought = self.buy(p, save, skills),
            _ => return (false, None),
        }
        self.show(p, skills);
        (true, bought)
    }

    /// commitTrade's Buy arm: the gold off the purse, each piece into the save marked as the counter's
    /// (markCounterBought: `counterBought`, `counterPaid`) and named with its list, and the arrivals told.
    fn buy(&mut self, p: &mut Player, save: &mut Value, skills: Skills) -> Option<(Told, Value)> {
        if self.staged.is_empty() {
            return None;
        }
        let prices: Vec<i64> = self.staged.iter().map(|k| self.price_of(*k, skills)).collect();
        let bill: i64 = prices.iter().sum();
        let gold = save["goldPieces"].as_f64().unwrap_or(0.0);
        if bill as f64 > gold {
            if let Some(t) = p.trade.as_mut() {
                t.offer = vec!["You do not have enough gold.".into()];
            }
            return None;
        }
        let mut next =
            save["items"].as_array().map_or(0, |a| a.iter().filter_map(|i| i["id"].as_u64()).max().unwrap_or(0)) + 1;
        let (mut told, mut arrivals) = (Told::new(), Vec::new());
        let mut staged = std::mem::take(&mut self.staged);
        staged.sort_unstable();
        for (n, k) in staged.iter().enumerate().rev() {
            let mut it = self.list.remove(*k);
            let pay = prices[n];
            it["id"] = json!(next);
            it["counterBought"] = json!(true);
            it["counterPaid"] = json!(pay);
            let i = format!("b{next}");
            arrivals.push(json!({ "i": i, "k": "find", "it": it, "at": self.at, "pay": pay }));
            told.push((i, next, pay));
            if let Some(items) = save["items"].as_array_mut() {
                items.push(it);
            }
            next += 1;
        }
        save["goldPieces"] = json!(gold - bill as f64);
        p.gold = (gold as i64) - bill;
        p.items.retain(|i| i.id < SHELF_ID_BASE);
        let fresh: Vec<Item> = told
            .iter()
            .filter_map(|(_, id, _)| {
                let v = save["items"].as_array()?.iter().find(|i| i["id"].as_u64() == Some(*id))?;
                Some(super::sheet::line_of(0, &dfo_items::Item::from_value(v)?, p))
            })
            .collect();
        p.items.extend(fresh);
        Some((told, Value::Array(arrivals)))
    }

    /// The shelf closed: the staged pieces go back on it, the window shuts.
    pub fn close(&mut self, p: &mut Player) {
        self.staged.clear();
        p.items.retain(|i| i.id < SHELF_ID_BASE);
        p.trade = None;
    }
}

/// The home's word on the arrivals (packed `rs`): each refused piece leaves the save and its price goes back
/// (packWatch.js settled). The words to say, if any.
pub fn settle(told: &Told, f: Option<&Value>, save: &mut Value, p: &mut Player) -> Option<String> {
    let rs = f.filter(|f| f["ok"] == json!(true)).and_then(|f| f["rs"].as_array());
    let refused: Vec<&(String, u64, i64)> = match rs {
        Some(rs) => told
            .iter()
            .filter(|(i, ..)| rs.iter().any(|r| r["i"] == json!(i) && r["no"].as_bool() == Some(true)))
            .collect(),
        // no answer: the pieces stay, as the page keeps them until the next look (packWatch's waits)
        None => return None,
    };
    if refused.is_empty() {
        return None;
    }
    let back: i64 = refused.iter().map(|(_, _, pay)| *pay).sum();
    if let Some(items) = save["items"].as_array_mut() {
        items.retain(|it| !refused.iter().any(|(_, id, _)| it["id"].as_u64() == Some(*id)));
    }
    let gold = save["goldPieces"].as_f64().unwrap_or(0.0) + back as f64;
    save["goldPieces"] = json!(gold);
    p.gold = gold as i64;
    Some("The shop could not sell that. Your gold is returned.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shelf() -> Shelf {
        let f = json!({"ok": true, "ls": [[
            {"itemGroup": "Weapons", "templateIndex": 113, "value": 200, "currentCondition": 100, "maxCondition": 100},
            {"itemGroup": "Weapons", "templateIndex": 113, "value": 300, "currentCondition": 100, "maxCondition": 100}
        ]], "qy": 12, "pa": 1000});
        Shelf::from_roll("shelf:0".into(), &f, 5.0).unwrap()
    }

    #[test]
    fn the_roll_names_the_terms_and_the_window_shows_the_wares() {
        let s = shelf();
        assert_eq!((s.quality, s.adjust, s.list.len()), (12.0, Some(1000.0), 2));
        let mut p = Player::default();
        s.show(&mut p, Skills::default());
        assert_eq!(p.trade.as_ref().unwrap().remote.len(), 2);
        assert_eq!(p.trade.as_ref().unwrap().mode, TradeKind::Buy);
    }

    #[test]
    fn a_purchase_pays_lands_and_is_told_and_a_refusal_gives_the_gold_back() {
        let mut s = shelf();
        let mut p = Player::default();
        let mut save = json!({"goldPieces": 100000, "items": [{"id": 4}]});
        s.show(&mut p, Skills::default());
        let (took, _) =
            s.press(&TradeAsk::Pick { item: SHELF_ID_BASE, remote: true }, &mut p, &mut save, Skills::default());
        assert!(took);
        let bill = p.trade.as_ref().unwrap().cost;
        assert!(bill > 0 && p.items.len() == 1, "staged into the pack");
        let (_, bought) = s.press(&TradeAsk::Confirm, &mut p, &mut save, Skills::default());
        let (told, arrivals) = bought.expect("bought");
        assert_eq!(save["goldPieces"].as_f64(), Some(100000.0 - bill as f64));
        assert_eq!(save["items"].as_array().unwrap().len(), 2);
        assert_eq!(arrivals[0]["at"], json!("shelf:0"));
        assert_eq!(s.list.len(), 1, "off the shelf");
        let said = settle(&told, Some(&json!({"ok": true, "rs": [{"i": told[0].0, "no": true}]})), &mut save, &mut p);
        assert!(said.is_some());
        assert_eq!(save["goldPieces"].as_f64(), Some(100000.0));
        assert_eq!(save["items"].as_array().unwrap().len(), 1);
    }
}
