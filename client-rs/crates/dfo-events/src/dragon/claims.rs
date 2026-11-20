//! A dragon's receipts carried to the account service (`src/net/dragon/dragonClaims.js`): the keys and bounds the
//! device keeps them under, what the service's answer does to a kept receipt, and the account card's count. The
//! carrier itself (its storage, its timers and its calls) is the host's.

use serde_json::Value;

use crate::raid::claims::claim_verdict;

pub const DRAGON_CLAIMS_KEY: &str = "dragon4.claims";
pub const DRAGON_SETTLED_KEY: &str = "dragon4.settled";
pub const DRAGON_SETTLED_MAX: f64 = 32.0;
pub const DRAGON_CLAIMS_MAX: f64 = 24.0;
pub const DRAGON_CLAIM_RETRY_MS: f64 = 600_000.0;
pub const DRAGON_ME_POLL_MS: f64 = 1000.0;
pub const DRAGON_CLAIM_MENDABLE: [&str; 4] = ["signature", "verify-threw", "future", "clock"];

/// `dragonClaimVerdict`: "done" lets a kept receipt go, "keep" keeps it.
pub fn dragon_claim_verdict(answer: &Value) -> &'static str {
    claim_verdict(answer, &DRAGON_CLAIM_MENDABLE)
}

/// `dragonRecordText`: the dragons slain as the account card says them, None for no record.
pub fn dragon_record_text(rec: &Value) -> Option<String> {
    let d = rec.get("slain")?.as_f64().filter(|d| crate::js::is_safe_integer(*d) && *d >= 0.0)?;
    Some(if d > 0.0 { crate::js::num_str(d) } else { "None yet".into() })
}
