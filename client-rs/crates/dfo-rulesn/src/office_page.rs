//! The Captain page's contracts and charts as the harbour office writes them (src/scenes/harbourOffice.js
//! `pageContracts`, `pageCharts`), with the held contract's line they read (src/systems/naval/harbourBoard.js
//! `contractLine`). The contracts and charts are the ledger's (`ledger::CaptainLedger::{contracts, charts}`); `now` is
//! the captain's clock (minutes).

use dfo_js::max;
use dfo_sheet::js::intl_number;
use dfo_sysb::naval::cache_gold::CHART_SITE;
use serde_json::Value;

use crate::ledger::{int32, js_string, to_number};

/// A day of the captain's clock, in minutes (src/gameDate.js `MINUTES_PER_DAY`).
pub const MINUTES_PER_DAY: f64 = 1440.0;

/// A template literal's `${v}`: undefined writes "undefined".
fn tpl(v: Option<&Value>) -> String {
    v.map_or("undefined".into(), js_string)
}
/// `a ?? b` in a template.
fn or(v: Option<&Value>, b: &str) -> String {
    v.filter(|v| !v.is_null()).map_or(b.into(), js_string)
}
/// harbourBoard.js `gold`: "1,250 gold".
fn gold(n: f64) -> String {
    format!("{} gold", intl_number(dfo_js::round(n)))
}
fn plural(n: f64, one: &str, many: &str) -> String {
    format!("{} {}", dfo_js::num_str(n), if n == 1.0 { one } else { many })
}

/// A held contract in the board's words (harbourBoard.js `contractLine`): `{ title, words, progress, left, pay }`.
#[derive(Debug, Clone, PartialEq)]
pub struct ContractLine {
    pub title: Value,
    pub words: Value,
    pub progress: String,
    pub left: String,
    pub pay: String,
}

/// harbourBoard.js `contractLine(c, now)`.
pub fn contract_line(c: &Value, now: f64) -> ContractLine {
    let left = max(0.0, to_number(c.get("until")) - now);
    let days = (left / MINUTES_PER_DAY).floor();
    let hours = ((left % MINUTES_PER_DAY) / 60.0).floor();
    let last = max(1.0, hours);
    let term = if left <= 0.0 {
        "Time is up".to_string()
    } else if days > 0.0 {
        let h = if hours != 0.0 && !hours.is_nan() {
            format!(", {}", plural(hours, "hour", "hours"))
        } else {
            String::new()
        };
        format!("{}{h} left", plural(days, "day", "days"))
    } else {
        format!("{} left", plural(last, "hour", "hours"))
    };
    let done = dfo_js::num_str(int32(c.get("done")));
    let need = tpl(c.get("need"));
    let progress = match c.get("kind").and_then(Value::as_str) {
        Some("hunt") => format!("{done} of {need} ended"),
        Some("survey") => format!("{done} of {need} studied"),
        Some("salvage") => format!("{done} of {need} casks raised"),
        Some("delivery") => format!("In your hold, for {}", or(c.get("to").and_then(|t| t.get("name")), "delivery")),
        Some("bounty") => format!("Last seen {}", or(c.get("where"), "off the coast")),
        _ => String::new(),
    };
    ContractLine {
        title: c.get("title").cloned().unwrap_or(Value::Null),
        words: c.get("words").cloned().unwrap_or(Value::Null),
        progress,
        left: term,
        pay: gold(to_number(c.get("pay"))),
    }
}

/// A row of the Captain page's contracts: `{ title, state, done: false, line }`.
#[derive(Debug, Clone, PartialEq)]
pub struct PageContract {
    pub title: Value,
    pub state: String,
    pub line: String,
}

/// harbourOffice.js `pageContracts`: each held contract's title, term left, and progress and purse. `clock` is the
/// office's `deps.now()`, read as the office reads it (whole minutes, none for no number).
pub fn page_contracts(contracts: &[Value], clock: f64) -> Vec<PageContract> {
    let now = if clock.is_nan() { 0.0 } else { clock.floor() };
    contracts
        .iter()
        .map(|c| {
            let l = contract_line(c, now);
            let line = [l.progress, l.pay].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" - ");
            PageContract { title: l.title, state: l.left, line }
        })
        .collect()
}

/// harbourOffice.js `pageCharts`: each marked chart's `(title, line)`.
pub fn page_charts(charts: &[Value]) -> Vec<(String, String)> {
    charts
        .iter()
        .map(|c| {
            let id = c.get("id").and_then(Value::as_str).unwrap_or_default();
            let line = if id.starts_with(CHART_SITE) { "Marked from a pirate's chart" } else { "" };
            (format!("A cache {}", tpl(c.get("words"))), line.into())
        })
        .collect()
}
