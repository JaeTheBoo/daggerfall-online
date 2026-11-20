//! The asks a page makes of a stock's lists (`src/net/realm/stockBook.js`, the ask's half): which list a piece came off
//! (`at`), the town of a yard's piece (`tn`), and the piece by its print (`p`) or `n` of a stack kind (`s`). The lists
//! themselves are rolled and kept by the stock on the server.

use serde_json::Value;

use crate::net::v::{rec, s, whole};

/// `STOCK_ASKS_MAX`: the most sources or asks one frame names.
pub const STOCK_ASKS_MAX: usize = 24;

/// `STOCK_KINDS`: each kind of stock and how many of it one place may hold.
pub const STOCK_KINDS: [(&str, f64); 8] = [
    ("shelf", 24.0),
    ("house", 96.0),
    ("guild", 4.0),
    ("yard", 2.0),
    ("search", 1000.0),
    ("treasure", 32.0),
    ("camp", 4096.0),
    ("rite", 1.0),
];

/// `stockKindOf(k).most`.
pub fn stock_kind_most(k: &str) -> Option<f64> {
    STOCK_KINDS.iter().find(|(n, _)| *n == k).map(|(_, m)| *m)
}

/// `stockAtOk`: whether `at` names a list a page could have taken from (`kind:place`, place within the kind's most).
pub fn stock_at_ok(at: Option<&Value>) -> bool {
    let Some(at) = s(at) else { return false };
    let Some((k, i)) = at.split_once(':') else { return false };
    let digits =
        i.len() <= 4 && !i.is_empty() && i.bytes().all(|c| c.is_ascii_digit()) && (i == "0" || !i.starts_with('0'));
    match (stock_kind_most(k), digits) {
        (Some(most), true) => i.parse::<f64>().is_ok_and(|n| n < most),
        _ => false,
    }
}

/// `stockTownOk`: a town's map id.
pub fn stock_town_ok(tn: Option<&Value>) -> bool {
    whole(tn, 0.0, 4_294_967_295.0)
}

/// `stockAskOk`: a single piece by its print, or `n` of a stack kind.
pub fn stock_ask_ok(a: Option<&Value>) -> bool {
    let Some(m) = rec(a) else { return false };
    (m.get("at").is_none() || stock_at_ok(m.get("at")))
        && (m.get("tn").is_none() || stock_town_ok(m.get("tn")))
        && (m.get("pay").is_none() || whole(m.get("pay"), 1.0, 1_000_000_000.0))
        && if m.get("p").is_some_and(Value::is_string) {
            m.get("s").is_none() && m.get("n").is_none()
        } else {
            m.get("s").is_some_and(Value::is_string) && whole(m.get("n"), 1.0, 1_000_000.0)
        }
}
