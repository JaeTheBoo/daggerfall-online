//! A held star's receipt as the page reads it, ported from `src/net/starfall/starReceipt.js` (`starReceiptValid`,
//! `readStarReceipt`), and the page's claims' pure parts from `src/net/starfall/starClaims.js` (keys, words, the
//! answer's verdict, the account card's count). Minting, verifying and the claims' store-and-offer loop are not here.

use serde_json::{Map, Value};

use super::law::{star_ok, STAR_LEVEL_MAX};
use crate::js::num_str;
use crate::ketch::claims::record_count_text;
use crate::ketch::kit::{id_ok, receipt_claims, safe_int, signed_claims};
use crate::ketch::receipt::times_ok;

pub const STAR_RECEIPT_V: &str = "j1";
pub const STAR_RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
pub const STAR_RECEIPT_MAX: usize = 400;
pub const STAR_RECEIPT_FIELDS: [&str; 6] = ["sf", "s", "c", "l", "i", "e"];

/// Everything a well-formed star receipt's claims must be; another shape's fields are refused.
pub fn star_receipt_valid(c: &Map<String, Value>) -> bool {
    if c.keys().any(|k| !STAR_RECEIPT_FIELDS.contains(&k.as_str())) {
        return false;
    }
    let sf_ok = c.get("sf").and_then(Value::as_array).is_some_and(|sf| {
        sf.len() == 2 && star_ok(sf[0].as_f64().unwrap_or(f64::NAN), sf[1].as_f64().unwrap_or(f64::NAN))
    });
    let in_range = |k: &str, lo: f64, hi: f64| safe_int(c.get(k)).is_some_and(|x| x >= lo && x <= hi);
    sf_ok
        && c.get("s").and_then(Value::as_str).is_some_and(id_ok)
        && in_range("c", 0.0, 4_294_967_295.0)
        && in_range("l", 1.0, STAR_LEVEL_MAX)
        && times_ok(c, STAR_RECEIPT_TTL_S)
}

/// The claims of a star receipt, with its `night`, `star` and `signed`, or None.
pub fn read_star_receipt(r: &Value) -> Option<Value> {
    let (mut c, signed) = receipt_claims(r.as_str()?, STAR_RECEIPT_V, STAR_RECEIPT_MAX)?;
    if !star_receipt_valid(&c) {
        return None;
    }
    let sf = c["sf"].clone();
    c.insert("night".into(), sf[0].clone());
    c.insert("star".into(), sf[1].clone());
    Some(signed_claims(c, signed))
}

pub const STAR_CLAIMS_KEY: &str = "star7.claims";
pub const STAR_ACTS_KEY: &str = "star7.acts";
pub const STAR_ACTS_MAX: f64 = 64.0;
pub const STAR_SETTLED_KEY: &str = "star7.settled";
pub const STAR_SETTLED_MAX: f64 = 64.0;
pub const STAR_CLAIMS_MAX: f64 = 24.0;
pub const STAR_CLAIM_RETRY_MS: f64 = 10.0 * 60.0 * 1000.0;
pub const STAR_ME_POLL_MS: f64 = 1000.0;
pub const STAR_CLAIM_MENDABLE: [&str; 4] = ["signature", "verify-threw", "future", "clock"];

/// A star recorded, with the Renown it gave.
pub fn star_claim_recorded(n: f64, xp: f64) -> String {
    if xp > 0.0 {
        format!("Star recorded. Stars held: {}. +{} toward your Renown.", num_str(n), num_str(xp))
    } else {
        format!("Star recorded. Stars held: {}.", num_str(n))
    }
}
pub const STAR_CLAIM_GUEST: &str = "Star not recorded. Add a username within a week to keep it.";
pub const STAR_CLAIM_DAY_FULL: &str = "You have held enough stars for today.";

/// What the account service's answer does to a kept star receipt: 'done' or 'keep'.
pub fn star_claim_verdict(answer: &Value) -> &'static str {
    let ok = crate::ketch::link::truthy(answer.get("ok"));
    if ok {
        let why = answer.get("data").and_then(|d| d.get("why")).and_then(Value::as_str);
        return if why == Some("guest") { "keep" } else { "done" };
    }
    let error = answer.get("error").and_then(Value::as_str);
    let why = answer.get("why").and_then(Value::as_str);
    if error == Some("renown-character")
        || (error == Some("receipt") && !why.is_some_and(|w| STAR_CLAIM_MENDABLE.contains(&w)))
    {
        "done"
    } else {
        "keep"
    }
}
/// The stars held as the account card says them.
pub fn star_record_text(rec: &Value) -> Option<String> {
    record_count_text(rec, "held")
}
