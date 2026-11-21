//! A serpent's receipt as the page reads it, ported from `src/net/serpent/serpentReceipt.js` (`serpentReceiptValid`,
//! `readSerpentReceipt`), and the claims' pure parts from `src/net/serpent/serpentClaims.js`. Minting, verifying
//! and the claims' store-and-offer loop are not here.

use serde_json::{Map, Value};

use super::law::Boss;
use crate::js::{is_integer, num_str};
use crate::ketch::claims::record_count_text;
use crate::ketch::kit::{body_measure_valid, id_ok, receipt_claims, safe_int, signed_claims};
use crate::ketch::receipt::{str_in, times_ok};

pub const SERPENT_RECEIPT_V: &str = "l1";
pub const SERPENT_RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
pub const SERPENT_RECEIPT_MAX: usize = 512;
pub const SERPENT_EARNED: [&str; 2] = ["dealt", "stood"];
pub const SERPENT_RECEIPT_LV_MAX: f64 = 999.0;

fn boss_ok(s: &str) -> bool {
    (1..=16).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase())
}
/// Everything a well-formed serpent receipt's claims must be.
pub fn serpent_receipt_valid(c: &Map<String, Value>) -> bool {
    if ["n", "k", "t", "o", "w", "y", "r"].iter().any(|k| c.contains_key(*k)) {
        return false;
    }
    let in_range = |k: &str, lo: f64, hi: f64| safe_int(c.get(k)).is_some_and(|x| x >= lo && x <= hi);
    in_range("d", 0.0, f64::INFINITY)
        && c.get("b").and_then(Value::as_str).is_some_and(boss_ok)
        && c.get("s").and_then(Value::as_str).is_some_and(id_ok)
        && in_range("c", 0.0, 4_294_967_295.0)
        && str_in(c.get("x"), &SERPENT_EARNED)
        && c.get("h").and_then(Value::as_f64).is_some_and(|h| is_integer(h) && (-1.0..=4.0).contains(&h))
        && in_range("l", 1.0, SERPENT_RECEIPT_LV_MAX)
        && c.get("m").is_none_or(body_measure_valid)
        && times_ok(c, SERPENT_RECEIPT_TTL_S)
}
/// The claims of a serpent receipt, with `signed`, or None.
pub fn read_serpent_receipt(r: &Value) -> Option<Value> {
    let (c, signed) = receipt_claims(r.as_str()?, SERPENT_RECEIPT_V, SERPENT_RECEIPT_MAX)?;
    serpent_receipt_valid(&c).then(|| signed_claims(c, signed))
}

pub const SERPENT_CLAIMS_KEY: &str = "serpent1.claims";
pub const SERPENT_SETTLED_KEY: &str = "serpent1.settled";
pub const SERPENT_SETTLED_MAX: f64 = 32.0;
pub const SERPENT_CLAIMS_MAX: f64 = 24.0;
pub const SERPENT_CLAIM_RETRY_MS: f64 = 10.0 * 60.0 * 1000.0;
pub const SERPENT_ME_POLL_MS: f64 = 1000.0;
pub const SERPENT_CLAIM_MENDABLE: [&str; 4] = ["signature", "verify-threw", "future", "clock"];
/// The words the Old Coil grants, in the vocabulary's spelling: its title and aura.
pub const SERPENT_HONOUR_KEYS: [(&str, &str); 2] = [("title", "coilbreaker"), ("aura", "maelstrom")];

/// A serpent recorded, with the Renown it gave.
pub fn serpent_claim_recorded(n: f64, xp: f64, boss: &Boss) -> String {
    let renown = if xp > 0.0 { format!(" +{} toward your Renown.", num_str(xp)) } else { String::new() };
    format!("The sea will remember {}'s fall. Serpents slain: {}.{renown}", boss.name, num_str(n))
}
pub const SERPENT_CLAIM_GUEST: &str =
    "This serpent is not on your record yet: only registered accounts keep one. Add a username this week and it counts.";
/// English for the text keys `serpent.honour.title` and `serpent.honour.aura`.
pub const SERPENT_CLAIM_TITLE: &str = "The sea names you Coilbreaker.";
pub const SERPENT_CLAIM_AURA: &str = "The Maelstrom turns about you.";
/// What the account service's answer does to a kept receipt: the star's law, word for word.
pub fn serpent_claim_verdict(answer: &Value) -> &'static str {
    crate::starfall::receipt::star_claim_verdict(answer)
}
/// The serpents slain as the account card says them.
pub fn serpent_record_text(rec: &Value) -> Option<String> {
    record_count_text(rec, "slain")
}
