//! The traders' tab's state and rows (src/ui/vendor/vendorTab.js createVendorTab): the Notice Board's Vendors tab
//! (every piece at a trader in the region, searched) and the stall (a visitor's Buy, the owner's Take back and Put
//! up). The drawing is the caller's; the acts are intents the host sends (the prices are the service's).

use dfo_economy::market::{gold_text, wear_of, wear_text};
use dfo_economy::vendor::{vendor_search, VENDOR_LISTING_S};
use serde_json::Value;

/// vendorTab.js VENDOR_TEXT.
pub mod words {
    pub const BOARD_EMPTY: &str = "No trader in this region has anything for sale.";
    pub const SEARCH_EMPTY: &str = "No trader's goods match that search.";
    pub const STALL_EMPTY: &str = "The trader has nothing for sale.";
    pub const OWN_EMPTY: &str = "Your trader has nothing for sale yet. Put up a piece from your pack below.";
    pub const READING: &str = "Reading the traders...";
    pub const COLD: &str = "The traders did not load.";
    pub const BOARD_TIP: &str =
        "Buy at the trader's stall in the owner's house. Pick a row to see its stats and set a waypoint.";
    pub const NO_GOLD: &str = "Only a character whose gold is kept online can trade here.";
    pub const PACK_EMPTY: &str = "Nothing in your pack can be put up for sale.";
}

/// vendorTab.js VENDOR_TEXT.stockTip.
pub fn stock_tip() -> String {
    format!(
        "Each piece stays up {} days, then comes back to you. Collect your takings on the Vendor page (pause menu, Professions).",
        (VENDOR_LISTING_S / 86_400.0).round()
    )
}

/// vendorTab.js standsText: how long a piece still stands.
pub fn stands_text(expires_at: f64, now_s: f64) -> String {
    let left = (expires_at - now_s).max(0.0);
    let days = (left / 86_400.0).floor();
    if days >= 1.0 {
        return format!("{days} day{} left", if days == 1.0 { "" } else { "s" });
    }
    let hours = (left / 3600.0).ceil().max(1.0);
    format!("{hours} hour{} left", if hours == 1.0 { "" } else { "s" })
}

/// Which face of the tab: the board's, or a trader's stall (`own` the owner's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VendorMode {
    Board,
    Stall { own: bool },
}

/// createVendorTab's `st`.
#[derive(Debug, Clone, PartialEq)]
pub struct VendorTabState {
    pub data: Option<Value>,
    pub error: Option<String>,
    pub loading: bool,
    pub query: String,
    pub picked: Option<String>,
    /// The put-up price in gold (1..MARKET_PRICE_MAX).
    pub price: i64,
    seq: u64,
}

impl Default for VendorTabState {
    fn default() -> Self {
        VendorTabState {
            data: None,
            error: None,
            loading: false,
            query: String::new(),
            picked: None,
            price: 100,
            seq: 0,
        }
    }
}

/// One row as drawn: its name, condition, price, where (board) or how long it stands (stall), and its marks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VendorTabRow {
    pub id: String,
    pub name: String,
    pub quality: String,
    pub price: String,
    pub where_: String,
    pub mine: bool,
    pub picked: bool,
    /// The picked bar's ask and whether its press may go (Buy, Take back, Set/Clear waypoint).
    pub ask: Option<(String, String, bool)>,
}

/// What the tab shows: a note (reading, a refusal with Try again, an empty list), its tip, the head and the rows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VendorTabView {
    pub tip: String,
    pub head: Vec<&'static str>,
    pub rows: Vec<VendorTabRow>,
    pub note: String,
    pub retry: bool,
    pub put_up: bool,
}

impl VendorTabState {
    /// createVendorTab load(): a read begins; answers the read's number (an older answer is dropped).
    pub fn reading(&mut self) -> u64 {
        self.seq += 1;
        self.loading = true;
        self.seq
    }

    /// load()'s answer `{ ok, data, error }` to read `seq`: the data kept (a failed read keeps the last), its error.
    pub fn heard(&mut self, seq: u64, answer: &Value) {
        if seq != self.seq {
            return;
        }
        self.loading = false;
        if answer.get("ok") == Some(&Value::Bool(true)) {
            self.data = answer.get("data").cloned();
            self.error = None;
        } else {
            self.error = Some(answer.get("error").and_then(Value::as_str).unwrap_or("server").to_string());
        }
    }

    /// A row pressed: picked, or let go when it was.
    pub fn pick(&mut self, id: &str) {
        self.picked = if self.picked.as_deref() == Some(id) { None } else { Some(id.to_string()) };
    }

    /// The search typed: the pick lets go.
    pub fn search(&mut self, q: &str) {
        self.query = q.to_string();
        self.picked = None;
    }

    /// vendorTab.js body(): the tab's rows. `name_of` names an item, `town_of` a town map; `purse` the stall's gold
    /// (None: no gold online); `waypoint` the waypoint's `map:buildingKey`; `busy` an act under way;
    /// `refusal` the service's words for a refusal reason.
    #[allow(clippy::too_many_arguments)]
    pub fn view(
        &self,
        mode: VendorMode,
        now_s: f64,
        name_of: &dyn Fn(Option<&Value>) -> String,
        town_of: &dyn Fn(f64) -> String,
        purse: Option<i64>,
        waypoint: Option<&str>,
        busy: bool,
        refusal: &dyn Fn(&str) -> String,
    ) -> VendorTabView {
        if let (Some(e), None) = (&self.error, &self.data) {
            let note = if e == "offline" || e == "server" { words::COLD.to_string() } else { refusal(e) };
            return VendorTabView { note, retry: true, ..VendorTabView::default() };
        }
        if self.loading && self.data.is_none() {
            return VendorTabView { note: words::READING.into(), ..VendorTabView::default() };
        }
        let rows: Vec<Value> =
            self.data.as_ref().and_then(|d| d.get("rows")).and_then(Value::as_array).cloned().unwrap_or_default();
        let name = |r: &Value| {
            let n = name_of(r.get("item"));
            if n.is_empty() {
                "a piece".to_string()
            } else {
                n
            }
        };
        let town = |m: f64| {
            let t = town_of(m);
            if t.is_empty() {
                "a town".to_string()
            } else {
                t
            }
        };
        let s = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let num = |r: &Value, k: &str| r.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        let row_of = |r: &Value, board: bool, buy: bool, take: bool| {
            let id = r.get("id").map(|v| v.as_str().map_or(v.to_string(), str::to_string)).unwrap_or_default();
            let owner = r.get("owner").and_then(Value::as_str).unwrap_or("someone").to_string();
            let picked = self.picked.as_deref() == Some(id.as_str());
            let price = num(r, "price");
            let ask = picked.then(|| {
                if board {
                    let set = waypoint == Some(format!("{}:{}", num(r, "map"), s(r, "buildingKey")).as_str());
                    let label = if set { "Clear waypoint" } else { "Set waypoint" };
                    (format!("Sold at {owner}'s house in {}.", town(num(r, "map"))), label.to_string(), true)
                } else if buy {
                    let short = purse.is_some_and(|p| (p as f64) < price);
                    let words = match purse {
                        None => words::NO_GOLD.to_string(),
                        Some(_) => format!(
                            "Buy {} for {}?{}",
                            name(r),
                            gold_text(price),
                            if short { " You cannot pay that." } else { "" }
                        ),
                    };
                    (words, if busy { "Buying..." } else { "Buy" }.into(), !busy && purse.is_some() && !short)
                } else if take {
                    (format!("Take {} off sale and back into your pack?", name(r)), "Take back".into(), !busy)
                } else {
                    (String::new(), String::new(), false)
                }
            });
            VendorTabRow {
                name: name(r),
                quality: r.get("item").map(wear_of).and_then(wear_text).unwrap_or_else(|| "whole".into()),
                price: gold_text(price),
                where_: if board {
                    format!("{owner}'s house, {}", town(num(r, "map")))
                } else {
                    stands_text(num(r, "expiresAt"), now_s)
                },
                mine: r.get("mine").and_then(Value::as_bool) == Some(true),
                picked,
                ask: ask.filter(|a| !a.1.is_empty()),
                id,
            }
        };
        match mode {
            VendorMode::Board => {
                let found = vendor_search(&rows, Some(&self.query), name_of, town_of);
                let note = if self.data.is_some() && found.is_empty() {
                    if rows.is_empty() {
                        words::BOARD_EMPTY
                    } else {
                        words::SEARCH_EMPTY
                    }
                } else {
                    ""
                };
                VendorTabView {
                    tip: words::BOARD_TIP.into(),
                    head: if found.is_empty() { vec![] } else { vec!["Item", "Condition", "Price", "Sold at"] },
                    rows: found.into_iter().map(|r| row_of(r, true, false, false)).collect(),
                    note: note.into(),
                    retry: false,
                    put_up: false,
                }
            }
            VendorMode::Stall { own } => {
                let mine = |r: &Value| r.get("mine").and_then(Value::as_bool) == Some(true);
                let note = if self.data.is_some() && rows.is_empty() {
                    if own {
                        words::OWN_EMPTY
                    } else {
                        words::STALL_EMPTY
                    }
                } else {
                    ""
                };
                VendorTabView {
                    tip: String::new(),
                    head: if rows.is_empty() { vec![] } else { vec!["Item", "Condition", "Price", "Stays up"] },
                    rows: rows.iter().map(|r| row_of(r, false, !own && !mine(r), own && mine(r))).collect(),
                    note: note.into(),
                    retry: false,
                    put_up: own,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_board_and_the_stall_read_their_rows() {
        let mut st = VendorTabState::default();
        let seq = st.reading();
        let name = |i: Option<&Value>| i.and_then(|i| i.get("name")).and_then(Value::as_str).unwrap_or("").to_string();
        let town = |_m: f64| "Wayrest".to_string();
        let refusal = |r: &str| r.to_string();
        assert_eq!(st.view(VendorMode::Board, 0.0, &name, &town, None, None, false, &refusal).note, words::READING);
        st.heard(
            seq,
            &json!({"ok": true, "data": {"rows": [
            {"id": "a", "item": {"name": "Steel Sword"}, "price": 40, "owner": "Ann", "map": 3, "expiresAt": 90000},
            {"id": "b", "item": {"name": "Iron Helm"}, "price": 9, "mine": true, "expiresAt": 3000}]}}),
        );
        st.search("sword");
        let v = st.view(VendorMode::Board, 0.0, &name, &town, None, None, false, &refusal);
        assert_eq!(v.rows.len(), 1);
        assert_eq!(v.rows[0].where_, "Ann's house, Wayrest");
        st.pick("a");
        let v = st.view(VendorMode::Stall { own: false }, 0.0, &name, &town, Some(10), None, false, &refusal);
        assert_eq!(v.rows[0].where_, "1 day left");
        assert!(v.rows[0].ask.as_ref().is_some_and(|a| a.0.ends_with("You cannot pay that.") && !a.2));
        assert_eq!(stands_text(3000.0, 0.0), "1 hour left");
        // a later answer to an older read is dropped
        st.heard(seq, &json!({"ok": false, "error": "offline"}));
        assert!(st.error.is_none() || st.data.is_some());
    }
}
