//! The receipts this device carries to the account service: their numbers, their words and the verdict on an
//! answer. Ports the pure parts of `src/net/gate/gateClaims.js`; the keeping machine (`createGateClaims`, async, over
//! the device's store) is the account client's to port.

use serde_json::Value;

/// The device's store key for receipts not yet settled.
pub const GATE_CLAIMS_KEY: &str = "wb5.gateClaims";
pub const GATE_CLAIMS_MAX: usize = 14;
pub const GATE_CLAIM_RETRY_MS: f64 = 10.0 * 60.0 * 1000.0;
pub const GATE_ME_POLL_MS: f64 = 1000.0;

/// `GATE_CLAIM_TEXT.recorded(n)`.
pub fn claim_recorded_text(n: f64) -> String {
    format!("Breach recorded. Breaches closed: {}.", crate::js::num_str(n))
}
pub const CLAIM_RITE_TEXT: &str = "Rite recorded.";
pub const CLAIM_GUEST_TEXT: &str = "Breach not recorded. Add a username within a week to keep it.";
pub const CLAIM_GUEST_RITE_TEXT: &str = "Rite not recorded. Add a username within a week to keep it.";
/// The refusals the service can mend, kept for the receipt's week.
pub const GATE_CLAIM_MENDABLE: [&str; 4] = ["signature", "verify-threw", "future", "clock"];

/// `gateClaimVerdict`: what the service's answer does to a kept receipt - "done" or "keep".
pub fn gate_claim_verdict(answer: &Value, claims: Option<&Value>) -> &'static str {
    let get = |v: &Value, k: &str| v.get(k).cloned().unwrap_or(Value::Null);
    let truthy = |v: &Value| match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    };
    if truthy(&get(answer, "ok")) {
        let data = get(answer, "data");
        if data.get("why").and_then(Value::as_str) == Some("guest") {
            return "keep";
        }
        let r1 = claims.and_then(|c| c.get("r")).and_then(Value::as_f64) == Some(1.0);
        let stones = data.get("stones").and_then(Value::as_f64).is_some_and(crate::js::is_safe_integer);
        if r1 && !stones {
            return "keep";
        }
        return "done";
    }
    let err = answer.get("error").and_then(Value::as_str);
    let why = answer.get("why").and_then(Value::as_str);
    if claims.and_then(|c| c.get("x")).and_then(Value::as_str) == Some("rite")
        && err == Some("receipt")
        && why == Some("claims")
    {
        return "keep";
    }
    if err == Some("receipt") && !why.is_some_and(|w| GATE_CLAIM_MENDABLE.contains(&w)) {
        "done"
    } else {
        "keep"
    }
}

/// `gateRecordText`: "3", "None yet", or `None` for no record.
pub fn gate_record_text(rec: &Value) -> Option<String> {
    let closed = rec.as_object()?.get("closed")?.as_f64().filter(|c| crate::js::is_safe_integer(*c) && *c >= 0.0)?;
    Some(if closed > 0.0 { crate::js::num_str(closed) } else { "None yet".into() })
}
