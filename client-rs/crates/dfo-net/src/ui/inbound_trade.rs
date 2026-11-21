//! The trade panels' rows from what the net thread already hears (pkg-panels-trade): the market's read answer (the
//! account service's `/v1/market/read`, src/net/marketBook.js `read`) and the breach's room word (`onEg`, the relay's
//! validEgOut projection, src/net/eliteGates/egLink.js). The panels' own states are built from these in dfo-app
//! (panels/netfeed_trade.rs); nothing here decides a price or an outcome.

use serde_json::Value;

use super::Ask;

/// The market read's path (account_routes `account_market_read`).
pub const MARKET_READ_PATH: &str = "/v1/market/read";

/// What the trade panels have heard.
#[derive(Debug, Default, Clone)]
pub struct TradeInbound {
    /// The last market read's answer (`data`), and the body it answered.
    pub market: Option<(Value, Value)>,
    /// The last market read's refusal words (`accountRefusalText`'s), when it failed.
    pub market_fail: Option<String>,
    /// A market read is under way (src/ui/marketTab.js `st.loading`).
    pub market_busy: bool,
    /// The breach room's last projection (`onEg`'s first argument), None outside a breach.
    pub eg: Option<Value>,
}

impl TradeInbound {
    /// A route sent: a market read marks the tab busy. Whether it was one.
    pub fn sent(&mut self, ask: &Ask) -> bool {
        let read = ask.path == MARKET_READ_PATH;
        if read {
            self.market_busy = true;
        }
        read
    }

    /// The service's answer (`{ ok, data }`) to an ask; whether it was one the trade panels read.
    // src/ui/marketTab.js load: `r.ok` keeps the data, else its words (and Retry)
    pub fn heard_account(&mut self, ask: &Ask, answer: &Value) -> bool {
        if ask.path != MARKET_READ_PATH {
            return false;
        }
        self.market_busy = false;
        if answer.get("ok") == Some(&Value::Bool(true)) {
            let data = answer.get("data").cloned().unwrap_or(Value::Null);
            self.market = Some((data, ask.body.clone().unwrap_or(Value::Null)));
            self.market_fail = None;
        } else {
            let why = answer.get("error").and_then(Value::as_str).unwrap_or("server");
            // src/net/accountClient.js accountRefusalText: the reason's words, else the server's
            let text = |k: &str| crate::account::refusals::REFUSALS.iter().find(|(r, _)| *r == k).map(|(_, t)| *t);
            self.market_fail =
                Some(text(why).or_else(|| text("server")).unwrap_or("The market cannot be read now.").to_string());
        }
        true
    }

    /// A relay word; whether it was the breach's. src/scenes/world.js online.onEg: the breach's room alone (the relay
    /// already holds it to the room this page stands in, relay/frames.rs).
    pub fn heard_relay(&mut self, on: &str, args: &[Value]) -> bool {
        if on != "onEg" {
            return false;
        }
        match args.first() {
            Some(v) if v.is_object() => self.eg = Some(v.clone()),
            _ => self.eg = None,
        }
        true
    }
}

/// One market row as the service sends it (src/ui/marketTab.js materialRow, pieceRow, goodRow).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MarketRowIn {
    pub id: String,
    /// The material key, a piece's name or a good's name.
    pub name: String,
    pub units: i64,
    pub price: i64,
    pub gold: bool,
    pub region: i64,
    pub mine: bool,
    pub reports: Option<u64>,
    /// An auction's next bid (`a.next`).
    pub next: Option<i64>,
}

/// The rows of a market read's answer (`data.rows`, an auction view's `data.auctions`).
pub fn market_rows(data: &Value) -> Vec<MarketRowIn> {
    let list = data.get("rows").or_else(|| data.get("auctions")).and_then(Value::as_array);
    list.into_iter().flatten().filter_map(market_row).collect()
}

fn market_row(r: &Value) -> Option<MarketRowIn> {
    let id = r.get("id").and_then(Value::as_str)?.to_string();
    let s = |k: &str| r.get(k).and_then(Value::as_str);
    let n = |k: &str| r.get(k).and_then(Value::as_i64);
    let name = s("material")
        .or_else(|| r.get("piece").and_then(|p| p.get("name")).and_then(Value::as_str))
        .or_else(|| r.get("item").and_then(|p| p.get("name")).and_then(Value::as_str))
        .or_else(|| s("name"))
        .unwrap_or("?")
        .to_string();
    Some(MarketRowIn {
        id,
        name,
        units: n("units").unwrap_or(1).max(1),
        price: n("price").or_else(|| n("bid")).unwrap_or(0),
        gold: s("currency") == Some("gold"),
        region: n("region").unwrap_or(-1),
        mine: r.get("mine") == Some(&Value::Bool(true)),
        reports: r.get("reports").and_then(Value::as_u64),
        next: n("next"),
    })
}

/// A paged view's total (`data.total`).
pub fn market_total(data: &Value) -> Option<u64> {
    data.get("total").and_then(Value::as_u64)
}

/// The breach's projection as the tracker card reads it: (the hall, the halls' count, the state word, the members'
/// names, the seconds the breach still stands). src/ui/eliteGates/egHud.js egHudModel's head.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EgRun {
    pub hall: i64,
    pub halls: i64,
    pub state: String,
    pub company: Vec<String>,
    pub left_s: Option<f64>,
    pub ended: bool,
}

/// The projection's head. // shortcut: the head of egLink.js's fold only (hall, state, company, clock); the stage
/// lines, objective and decrees wait on the fold's port (egLink.js fold, egHud.js stageLines).
pub fn eg_run(v: &Value) -> EgRun {
    let n = |k: &str| v.get(k).and_then(Value::as_i64);
    let state = v.get("state").or_else(|| v.get("phase")).and_then(Value::as_str).unwrap_or("").to_string();
    let company = v
        .get("company")
        .or_else(|| v.get("members"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|m| m.get("name").and_then(Value::as_str).or_else(|| m.as_str()).map(str::to_string))
        .collect();
    EgRun {
        hall: n("hall").unwrap_or(0),
        halls: n("halls").unwrap_or(0),
        ended: v.get("end").is_some_and(|e| !e.is_null()) || state == "ended",
        state,
        company,
        left_s: v.get("left").and_then(Value::as_f64),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ask(path: &str) -> Ask {
        let mut a = crate::account_routes::account_market_read(&json!({"view": "materials"})).unwrap();
        a.path = path.into();
        a
    }

    #[test]
    fn a_market_read_answer_is_kept_and_read() {
        let mut t = TradeInbound::default();
        assert!(t.sent(&ask(MARKET_READ_PATH)) && t.market_busy);
        let ans = json!({"ok": true, "data": {"total": 3, "rows": [
            {"id": "l1", "material": "ingot:iron", "units": 20, "price": 3, "region": 17, "mine": true},
            {"id": "l2", "piece": {"name": "Steel Sword"}, "price": 90, "currency": "gold"},
            {"price": 1}
        ]}});
        assert!(t.heard_account(&ask(MARKET_READ_PATH), &ans));
        assert!(!t.market_busy);
        let rows = market_rows(&t.market.as_ref().unwrap().0);
        assert_eq!(rows.len(), 2);
        assert_eq!((rows[0].name.as_str(), rows[0].units, rows[0].mine), ("ingot:iron", 20, true));
        assert!(rows[1].gold && rows[1].units == 1);
        assert_eq!(market_total(&t.market.as_ref().unwrap().0), Some(3));
        assert!(!t.heard_account(&ask("/v1/other"), &ans));
    }

    #[test]
    fn the_breach_word_is_kept_until_it_ends() {
        let mut t = TradeInbound::default();
        assert!(t.heard_relay("onEg", &[json!({"hall": 2, "halls": 5, "state": "fight", "company": [{"name": "A"}]})]));
        let r = eg_run(t.eg.as_ref().unwrap());
        assert_eq!((r.hall, r.halls, r.company.len(), r.ended), (2, 5, 1, false));
        assert!(t.heard_relay("onEg", &[Value::Null]) && t.eg.is_none());
        assert!(!t.heard_relay("onChat", &[]));
    }
}
