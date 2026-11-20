//! A town's receipts carried to the account service (`src/net/raid/raidClaims.js`): the keys and bounds the device
//! keeps them under, the words, what the service's answer does to a kept receipt, and the account card's count. The
//! carrier itself (its storage, its timers and its calls) is the host's.

use serde_json::Value;

pub const RAID_CLAIMS_KEY: &str = "raid4.raidClaims";
pub const RAID_SETTLED_KEY: &str = "raid4.raidSettled";
pub const RAID_SETTLED_MAX: f64 = 64.0;
pub const RAID_CLAIMS_MAX: f64 = 24.0;
pub const RAID_CLAIM_RETRY_MS: f64 = 600_000.0;
pub const RAID_ME_POLL_MS: f64 = 1000.0;
/// The refusals the service can mend: such a receipt is kept for the week it carries.
pub const RAID_CLAIM_MENDABLE: [&str; 4] = ["signature", "verify-threw", "future", "clock"];
pub const RAID_CLAIM_GUEST: &str =
    "This town is not on your record yet: only registered accounts keep one. Add a username this week and it counts.";
pub const RAID_CLAIM_DAY_FULL: &str = "You have been counted for every raid one day allows.";

/// `RAID_CID_RE`: a claim id, sixteen hex digits.
pub fn cid_ok(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `RAID_CLAIM_TEXT.recorded(n, xp)`.
pub fn raid_claim_recorded(n: f64, xp: f64) -> String {
    use crate::js::num_str;
    let more = if xp > 0.0 { format!(" +{} toward your Renown.", num_str(xp)) } else { String::new() };
    format!("The town will remember you. Towns defended: {}.{more}", num_str(n))
}

/// `raidClaimVerdict` (and `dragonClaimVerdict`, the same law): "done" lets a kept receipt go, "keep" keeps it.
pub fn claim_verdict(answer: &Value, mendable: &[&str]) -> &'static str {
    if answer.get("ok").is_some_and(truthy) {
        let guest = answer.get("data").and_then(|d| d.get("why")).and_then(Value::as_str) == Some("guest");
        return if guest { "keep" } else { "done" };
    }
    let error = answer.get("error").and_then(Value::as_str);
    if error == Some("renown-character") {
        return "done";
    }
    let why = answer.get("why").and_then(Value::as_str);
    if error == Some("receipt") && !why.is_some_and(|w| mendable.contains(&w)) {
        "done"
    } else {
        "keep"
    }
}

/// `raidClaimVerdict`.
pub fn raid_claim_verdict(answer: &Value) -> &'static str {
    claim_verdict(answer, &RAID_CLAIM_MENDABLE)
}

/// JS truthiness of a JSON value.
pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `raidRecordText`: the towns defended as the account card says them, None for no record.
pub fn raid_record_text(rec: &Value) -> Option<String> {
    let d = rec.get("defended")?.as_f64().filter(|d| crate::js::is_safe_integer(*d) && *d >= 0.0)?;
    Some(if d > 0.0 { crate::js::num_str(d) } else { "None yet".into() })
}
