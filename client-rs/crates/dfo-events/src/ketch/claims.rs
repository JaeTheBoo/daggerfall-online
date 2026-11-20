//! The Ketch's claims as the page settles them, ported from `src/net/ketch/ketchClaims.js`: the device's keys and
//! bounds, the words, what an account-service answer does to a kept receipt, and the account card's voyage count.
//! The store-and-offer loop (`createKetchClaims`) is the page's I/O and stays with the client shell.

use serde_json::Value;

use super::kit::{fill, hex_of, safe_int};
use crate::js::num_str;

pub const KT_CLAIMS_KEY: &str = "kt.ketchClaims";
pub const KT_CLAIMS_MAX: f64 = 8.0;
pub const KT_CLAIMS_ALL_MAX: f64 = 64.0;
pub const KT_CLAIM_RETRY_MS: f64 = 10.0 * 60.0 * 1000.0;
pub const KT_ME_POLL_MS: f64 = 1000.0;
/// The refusals the service can mend: kept for the receipt's week.
pub const KT_CLAIM_MENDABLE: [&str; 4] = ["signature", "verify-threw", "future", "clock"];

/// `KT_CID_RE`: a claim id, sixteen hex digits.
pub fn kt_cid_ok(s: &str) -> bool {
    hex_of(s, 16)
}

/// The share paid, with the voyages sailed.
pub fn kt_claim_recorded(n: f64) -> String {
    fill("The Ketchmaster's hold pays your share. Voyages sailed: {n}.", &[("n", num_str(n))])
}
pub const KT_CLAIM_TAKEN: &str = "You already took a share this voyage with another crew. Each voyage pays one share.";

/// What the account service's answer does to a kept receipt: 'done' (let it go) or 'keep'. Every event's claims share
/// this shape; `mendable` is its own list.
pub fn claim_verdict(answer: &Value, mendable: &[&str], taken_words: &[&str]) -> &'static str {
    let truthy = |v: Option<&Value>| match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    };
    if truthy(answer.get("ok")) {
        let d = answer.get("data");
        let at = |k: &str| d.and_then(|d| d.get(k));
        let why = at("why").and_then(Value::as_str);
        let keep = at("guest") == Some(&Value::Bool(true))
            && at("recorded") != Some(&Value::Bool(true))
            && !why.is_some_and(|w| taken_words.contains(&w));
        return if keep { "keep" } else { "done" };
    }
    let error = answer.get("error").and_then(Value::as_str);
    let why = answer.get("why").and_then(Value::as_str);
    if error == Some("receipt") && !why.is_some_and(|w| mendable.contains(&w)) {
        "done"
    } else if error == Some("not-yours") {
        "done"
    } else {
        "keep"
    }
}

/// `ketchClaimVerdict`.
pub fn ketch_claim_verdict(answer: &Value) -> &'static str {
    claim_verdict(answer, &KT_CLAIM_MENDABLE, &["taken", "claimed"])
}

/// A count on the account card: "3", "None yet", or None for no record (`rec[field]` a whole number, at least 0).
pub fn record_count_text(rec: &Value, field: &str) -> Option<String> {
    let n = safe_int(rec.as_object()?.get(field)).filter(|n| *n >= 0.0)?;
    Some(if n > 0.0 { num_str(n) } else { "None yet".into() })
}

/// `ketchRecordText`: the voyages sailed.
pub fn ketch_record_text(rec: &Value) -> Option<String> {
    record_count_text(rec, "sailed")
}
