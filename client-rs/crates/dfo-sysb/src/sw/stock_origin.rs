//! Which of the server's lists a piece the page holds came off (src/systems/stockOrigin.js), and the yard counter
//! open now. A piece is named by the host's own id for it (the JS keys a WeakMap by the object).

use std::collections::HashMap;

use serde_json::{json, Value};

/// The claim kind of coin taken off one of the server's lists (`STOCK_COIN_KIND`).
pub const STOCK_COIN_KIND: &str = "stock";

/// The origins of the server's pieces and the yard counter open on the page.
#[derive(Clone, Debug, Default)]
pub struct StockOrigins {
    origins: HashMap<u64, String>,
    yard_open: Option<(u8, f64)>,
}

impl StockOrigins {
    /// `stockOriginSet(it, name)`.
    pub fn set(&mut self, it: u64, name: &str) {
        self.origins.insert(it, name.to_string());
    }
    /// `stockOriginOf(it)`: the list a piece came off, or None.
    pub fn of(&self, it: u64) -> Option<&str> {
        self.origins.get(&it).map(String::as_str)
    }
    /// A piece the page no longer holds (the WeakMap's entry dies with its object).
    pub fn forget(&mut self, it: u64) {
        self.origins.remove(&it);
    }
    /// `yardCounterSet(i, town)`: `i` 0 the Stable, 1 the Wagon Yard; `town` a safe integer map id 0..2^32-1.
    /// Anything else is no yard; None stands for a value that is no JS number.
    pub fn yard_counter_set(&mut self, i: Option<f64>, town: Option<f64>) {
        let i = i.filter(|i| *i == 0.0 || *i == 1.0);
        let t = town.filter(|t| t.fract() == 0.0 && *t >= 0.0 && *t <= 4_294_967_295.0);
        self.yard_open = match (i, t) {
            (Some(i), Some(t)) => Some((i as u8, t)),
            _ => None,
        };
    }
    /// `yardCounterNow()`: `{ at: 'yard:<i>', tn: <town> }`, or None.
    pub fn yard_counter_now(&self) -> Option<Value> {
        self.yard_open.map(|(i, t)| json!({ "at": format!("yard:{i}"), "tn": t }))
    }
    /// `stockCoinOf(from)`: `{ kind: 'stock', key: <list> }` for a coin off one of the server's lists, or None.
    pub fn stock_coin_of(&self, from: u64) -> Option<Value> {
        self.of(from).map(|at| json!({ "kind": STOCK_COIN_KIND, "key": at }))
    }
}
