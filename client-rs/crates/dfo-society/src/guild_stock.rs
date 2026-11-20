//! What the guild shop says the character's guild owns and holds (`src/net/guild/guildStock.js`): the decor tool
//! reads how many of a ware are left to place, and the sail panel whether a cloth is held. The guild book fills it
//! from each shop read. Unknown (no read yet) answers `None`, and the caller then asks the book to read the shop
//! ([`crate::guild_book::GuildBook::stock_wanted`]).

use dfo_sheet::jsval::{value_to_js_string, JsNum};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// The last shop read's wares: each guild-paid ware's count owned, and each account-paid ware held.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuildStock {
    owned: Option<BTreeMap<String, f64>>,
    held: Option<BTreeSet<String>>,
}

fn key_of(v: Option<&Value>) -> String {
    v.map_or_else(|| "undefined".to_string(), value_to_js_string)
}

impl GuildStock {
    /// `noteGuildShop(shop, none)`: a shop read's wares, or nothing known; `none` is a guild with no shop.
    pub fn note_shop(&mut self, shop: Option<&Value>, none: bool) {
        let wares: Option<Vec<Value>> = match shop.and_then(|s| s.get("wares")) {
            Some(Value::Array(a)) => Some(a.clone()),
            _ if none => Some(Vec::new()),
            _ => None,
        };
        let Some(wares) = wares else {
            self.owned = None;
            self.held = None;
            return;
        };
        let payer = |w: &Value, p: &str| w.get("payer").and_then(Value::as_str) == Some(p);
        let mut owned = BTreeMap::new();
        for w in wares.iter().filter(|w| payer(w, "guild")) {
            let n = w.get("owned").map_or(f64::NAN, |v| JsNum::from_value(v).num());
            owned.insert(key_of(w.get("key")), if n.is_nan() || n == 0.0 { 0.0 } else { n });
        }
        let truthy = |v: Option<&Value>| v.is_some_and(|v| JsNum::from_value(v).truthy());
        let held = wares
            .iter()
            .filter(|w| payer(w, "account") && truthy(w.get("held")))
            .map(|w| key_of(w.get("key")))
            .collect();
        self.owned = Some(owned);
        self.held = Some(held);
    }

    /// `guildStockOwned(ware)`: how many the guild owns; `None` before a read.
    pub fn owned(&self, ware: &str) -> Option<f64> {
        Some(self.owned.as_ref()?.get(ware).copied().unwrap_or(0.0))
    }

    /// `guildPieceLeft(e, pieces)`: a guild ware's pieces left to place, the placed `pieces` of its model taken off;
    /// infinite before a read. `ware` is the piece's `guild` ware, `model` its model.
    pub fn piece_left(&self, ware: &str, model: Option<&Value>, pieces: &[Value]) -> f64 {
        let Some(owned) = self.owned(ware) else { return f64::INFINITY };
        let same = |q: &Value| match (q.get("model"), model) {
            (Some(Value::Number(a)), Some(Value::Number(b))) => a.as_f64() == b.as_f64(),
            (a, b) => a == b,
        };
        owned - pieces.iter().filter(|q| same(q)).count() as f64
    }

    /// `guildWareHeld(ware)`: whether the account holds it; `None` before a read.
    pub fn held(&self, ware: &str) -> Option<bool> {
        Some(self.held.as_ref()?.contains(ware))
    }

    /// Whether a read is known (`_owned` set).
    pub fn known(&self) -> bool {
        self.owned.is_some()
    }
}
