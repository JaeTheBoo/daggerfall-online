//! The siege's and the Royal Tourney's receipts as the client reads them, ported from `src/net/siege/siegeReceipt.js`.
//!
//! Minting and verifying (`mintSiegeReceipt`, `verifySiegeReceipt`, `mintRoyalReceipt`, `verifyRoyalReceipt`) are the
//! relay's and the account service's halves; they are not here.

use serde_json::{Map, Value};

use crate::super_dungeon::receipt::{id_ok, read_receipt_body, safe_int, with_signed};

/// The siege receipt's version.
pub const SIEGE_RECEIPT_V: &str = "s1";
/// How long a receipt may be carried to the account service: a week.
pub const SIEGE_RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
/// The bound on a receipt's length on the wire.
pub const SIEGE_RECEIPT_MAX: usize = 400;
/// A battle's results.
pub const SIEGE_RESULTS: [&str; 5] = ["attack", "defend", "tie", "forfeit", "absent"];
/// The bout receipt's version.
pub const ROYAL_RECEIPT_V: &str = "t1";

const FOREIGN: [&str; 11] = ["n", "k", "t", "o", "d", "b", "w", "x", "y", "c", "l"];
const ROYAL_FOREIGN: [&str; 14] = ["sd", "r", "a", "h", "th", "k", "t", "o", "d", "b", "w", "x", "y", "c"];

fn int_in(o: &Map<String, Value>, k: &str, lo: f64, hi: f64) -> bool {
    safe_int(o.get(k)).is_some_and(|x| x >= lo && x <= hi)
}
fn bit(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64).is_some_and(|x| x == 0.0 || x == 1.0)
}
fn str_of<'a>(o: &'a Map<String, Value>, k: &str) -> Option<&'a str> {
    o.get(k).and_then(Value::as_str)
}
fn seat_and_dates(o: &Map<String, Value>) -> bool {
    int_in(o, "sk", 0.0, 4_294_967_295.0)
        && int_in(o, "sw", 0.0, f64::INFINITY)
        && match (safe_int(o.get("i")), safe_int(o.get("e"))) {
            (Some(i), Some(e)) => e > i && e - i <= SIEGE_RECEIPT_TTL_S,
            _ => false,
        }
}
/// Everything a well-formed siege receipt's claims must be.
pub fn siege_receipt_valid(c: &Value) -> bool {
    let Some(o) = c.as_object() else { return false };
    !FOREIGN.iter().any(|k| o.contains_key(*k))
        && o.get("s").is_some_and(id_ok)
        && seat_and_dates(o)
        && matches!(str_of(o, "sd"), Some("attack" | "defend"))
        && str_of(o, "r").is_some_and(|r| SIEGE_RESULTS.contains(&r))
        && bit(o.get("a"))
        && bit(o.get("h"))
        && o.get("th").is_none_or(|t| bit(Some(t)))
}
/// The claims of a siege receipt the relay handed this socket, `th` read as 0 where it is not 1, with `signed`.
pub fn read_siege_receipt(r: &str) -> Option<Value> {
    let (mut c, signed) = read_receipt_body(r, SIEGE_RECEIPT_V, SIEGE_RECEIPT_MAX)?;
    if !siege_receipt_valid(&Value::Object(c.clone())) {
        return None;
    }
    let th = if c.get("th").and_then(Value::as_f64) == Some(1.0) { 1 } else { 0 };
    c.insert("th".into(), Value::from(th));
    Some(with_signed(c, signed))
}
/// Everything a well-formed bout receipt's claims must be.
pub fn royal_receipt_valid(c: &Value) -> bool {
    let Some(o) = c.as_object() else { return false };
    !ROYAL_FOREIGN.iter().any(|k| o.contains_key(*k))
        && o.get("s").is_some_and(id_ok)
        && o.get("l").is_some_and(id_ok)
        && o.get("s") != o.get("l")
        && seat_and_dates(o)
        && int_in(o, "n", 1.0, 1e9)
}
/// The claims of a bout receipt, with `signed`; None for anything else.
pub fn read_royal_receipt(r: &str) -> Option<Value> {
    let (c, signed) = read_receipt_body(r, ROYAL_RECEIPT_V, SIEGE_RECEIPT_MAX)?;
    royal_receipt_valid(&Value::Object(c.clone())).then(|| with_signed(c, signed))
}
