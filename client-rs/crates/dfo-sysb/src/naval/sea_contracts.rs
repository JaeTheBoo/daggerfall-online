//! A captain's open harbour contracts of every kind (src/systems/naval/seaContracts.js): a delivery's term, a task's,
//! and how many a record holds against the board's three.

use dfo_society::guild_words::{t, Arg, Words};
use serde_json::Value;

use crate::js::{from_units, string_to_number, to_number, units};

/// A task's kind as the record keeps it (`TASK_KINDS`).
pub const TASK_KINDS: [&str; 4] = ["bounty", "hunt", "salvage", "survey"];
/// How long past its term a deed still counts, in the realm's minutes (`TERM_SLACK_MIN`).
pub const TERM_SLACK_MIN: f64 = 60.0;
/// The days about the judge's own a board's offer is taken on (`OFFER_DAY_SLACK`).
pub const OFFER_DAY_SLACK: f64 = 1.0;
/// The most contracts a captain holds (src/systems/naval/harbourBoard.js `CONTRACTS_MAX`).
pub const CONTRACTS_MAX: f64 = 3.0;
/// A delivery's term: DELIVERY_DAYS_BASE and a day for every DELIVERY_PX_DAY map pixels (src/systems/naval/harbourBoard.js).
pub const DELIVERY_DAYS_BASE: f64 = 2.0;
pub const DELIVERY_PX_DAY: f64 = 6.0;

/// Each task kind's term in days (src/systems/naval/harbourBoard.js `TERM_DAYS`), by its index in [`TASK_KINDS`].
pub fn term_days(kind: &str) -> Option<f64> {
    match kind {
        "bounty" => Some(4.0),
        "hunt" | "salvage" => Some(3.0),
        "survey" => Some(2.0),
        _ => None,
    }
}

/// The refusal of a contract past the most a captain holds (`contractsFull`'s text).
pub fn contracts_full_text(w: &dyn Words) -> String {
    t(w, "sea.contracts.full", "You hold {n} contracts already.", &[("n", Arg::Num(CONTRACTS_MAX))])
}

/// A port key's map pixel, `/^(-?\d{1,5}),(-?\d{1,5})$/`.
fn pixel_of(k: &str) -> Option<(f64, f64)> {
    let num = |s: &str| {
        let d = s.strip_prefix('-').unwrap_or(s);
        (1..=5).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit())
    };
    let (a, b) = k.split_once(',')?;
    (num(a) && num(b)).then(|| (string_to_number(a), string_to_number(b)))
}

/// `s.lastIndexOf(":", from)` over UTF-16 units: a negative `from` searches from 0.
fn last_colon(u: &[u16], from: i64) -> i64 {
    let top = from.min(u.len() as i64 - 1).max(0);
    (0..=top).rev().find(|&i| u.get(i as usize) == Some(&(b':' as u16))).unwrap_or(-1)
}

/// `s.slice(a, b)` over UTF-16 units, JS's negative indexes counted from the end.
fn slice(u: &[u16], a: i64, b: i64) -> String {
    let n = u.len() as i64;
    let at = |i: i64| if i < 0 { (n + i).max(0) } else { i.min(n) } as usize;
    let (a, b) = (at(a), at(b));
    if a >= b {
        String::new()
    } else {
        from_units(&u[a..b])
    }
}

/// The realm's day a delivery's term has run out on (`jobDueDay`), of its row's id `row0` and the port it is for
/// `row1`; -Infinity where either port's key is none.
pub fn job_due_day(row0: &str, row1: &str) -> f64 {
    let u = units(row0);
    let i = last_colon(&u, u.len() as i64);
    let j = last_colon(&u, i - 1);
    let (Some(from), Some(to)) = (pixel_of(&slice(&u, 0, j)), pixel_of(row1)) else { return f64::NEG_INFINITY };
    let px = (from.0 - to.0).abs().max((from.1 - to.1).abs());
    string_to_number(&slice(&u, j + 1, i)) + OFFER_DAY_SLACK + 1.0 + DELIVERY_DAYS_BASE + (px / DELIVERY_PX_DAY).ceil()
}

/// A JSON row's field as a string the way the JS reads one (a row's ids are strings).
fn str_of(v: Option<&Value>) -> String {
    v.map_or_else(|| "undefined".into(), crate::js::value_to_string)
}

/// Whether task row `r` is within its term at the realm's minute `now` (`taskInTerm`). `r[7]` is read as a number.
pub fn task_in_term(r: &[Value], now: f64) -> bool {
    let kind = r
        .get(1)
        .and_then(Value::as_f64)
        .and_then(|k| (k >= 0.0 && k.fract() == 0.0).then(|| TASK_KINDS.get(k as usize)).flatten());
    let days = kind.and_then(|k| term_days(k)).unwrap_or(f64::NAN);
    now <= to_number(r.get(7)) + days * 1440.0 + TERM_SLACK_MIN
}

/// How many contracts a record holds (`contractsOpen`) at real time `now_ms`: its deliveries `jobs` not yet paid
/// and within their term, and its other contracts `tasks` open within theirs.
pub fn contracts_open(jobs: &[Vec<Value>], tasks: &[Vec<Value>], now_ms: f64) -> usize {
    let now = dfo_travel::clock::shared_classic_minutes(now_ms).floor();
    let day = (now / 1440.0).floor();
    let paid = |v: Option<&Value>| v.and_then(Value::as_f64) == Some(2.0);
    jobs.iter().filter(|c| !paid(c.get(3)) && day < job_due_day(&str_of(c.first()), &str_of(c.get(1)))).count()
        + tasks.iter().filter(|r| r.get(5).and_then(Value::as_f64) == Some(0.0) && task_in_term(r, now)).count()
}
