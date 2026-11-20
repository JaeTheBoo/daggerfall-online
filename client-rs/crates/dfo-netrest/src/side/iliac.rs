//! src/net/iliac/iliacReceipt.js's page half (a ranked game's receipt read, never verified) and src/net/iliac/iliacClaims.js's verdict.
//! The relay's mint and the account service's Ed25519 verify are not here: the page never holds a key.

use serde_json::Value;

use super::util::{b64url_decode, text_decode};
use crate::js::is_safe_integer;
use crate::peer::util::{get, truthy};

/// src/net/iliac/iliacReceipt.js `ILIAC_HOW`: how a ranked game ended.
pub const ILIAC_HOW: [&str; 4] = ["holdings", "power", "draw", "left"];
/// src/net/iliac/iliacReceipt.js `ILIAC_RECEIPT_V`: the only version read.
pub const ILIAC_RECEIPT_V: &str = "i1";
/// src/net/iliac/iliacReceipt.js `ILIAC_RECEIPT_TTL_S`: a week.
pub const ILIAC_RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
/// src/net/iliac/iliacReceipt.js `ILIAC_RECEIPT_MAX`: the bound on a receipt's length.
pub const ILIAC_RECEIPT_MAX: usize = 640;
/// src/net/iliac/iliacReceipt.js `FOREIGN`: another signed shape's fields, never admitted.
const FOREIGN: [&str; 17] = ["a", "s", "q", "u", "z", "w", "n", "k", "t", "g", "o", "d", "b", "c", "x", "y", "l"];
/// src/net/arena/arenaClaims.js `ARENA_CLAIM_MENDABLE`: refusals the service can mend, so the receipt is kept.
pub const ARENA_CLAIM_MENDABLE: [&str; 4] = ["signature", "verify-threw", "future", "clock"];
/// src/net/iliac/iliacClaims.js `ILIAC_CLAIMS_MAX`: the most receipts kept.
pub const ILIAC_CLAIMS_MAX: usize = 32;
/// src/net/iliac/iliacClaims.js `ILIAC_CLAIM_RETRY_MS`: the least time between two offers.
pub const ILIAC_CLAIM_RETRY_MS: f64 = 5.0 * 60.0 * 1000.0;

/// src/net/identityToken.js `ID_RE`: an account id.
fn id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// src/net/iliac/iliacReceipt.js `iliacReceiptValid`: everything a game receipt's claims must be.
pub fn iliac_receipt_valid(c: &Value) -> bool {
    let Some(m) = c.as_object() else { return false };
    // a parsed key is never undefined, even when null
    if FOREIGN.iter().any(|k| m.contains_key(*k)) {
        return false;
    }
    let j_ok = m
        .get("j")
        .and_then(Value::as_str)
        .is_some_and(|j| j.len() == 16 && j.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    if !j_ok {
        return false;
    }
    let Some(h) = m.get("h").and_then(Value::as_str).filter(|h| ILIAC_HOW.contains(h)) else { return false };
    let f_ok = m
        .get("f")
        .and_then(Value::as_array)
        .is_some_and(|f| f.len() == 2 && f.iter().all(|s| s.as_str().is_some_and(id_ok)) && f[0] != f[1]);
    if !f_ok {
        return false;
    }
    let Some(r) = m.get("r").and_then(Value::as_f64).filter(|r| [0.0, 1.0, 2.0].contains(r)) else { return false };
    if (r == 2.0) != (h == "draw") {
        return false;
    }
    let n = |k: &str| m.get(k).and_then(Value::as_f64).filter(|x| is_safe_integer(*x));
    let (Some(i), Some(e)) = (n("i"), n("e")) else { return false };
    e > i && e - i <= ILIAC_RECEIPT_TTL_S
}

/// src/net/iliac/iliacReceipt.js `readIliacReceipt`: the claims of a receipt the relay handed this socket, with `signed`, or None.
pub fn read_iliac_receipt(r: Option<&Value>) -> Option<Value> {
    let r = r?.as_str()?;
    if r.encode_utf16().count() > ILIAC_RECEIPT_MAX {
        return None;
    }
    let parts: Vec<&str> = r.split('.').collect();
    if parts.len() != 3 || parts[0] != ILIAC_RECEIPT_V {
        return None;
    }
    let raw = b64url_decode(parts[1])?;
    let mut c: Value = serde_json::from_str(&text_decode(&raw)).ok()?;
    if !iliac_receipt_valid(&c) {
        return None;
    }
    c.as_object_mut()?.insert("signed".into(), Value::Bool(!parts[2].is_empty()));
    Some(c)
}

/// src/net/iliac/iliacClaims.js `iliacClaimVerdict`: "done" lets a kept receipt go, "keep" holds it.
pub fn iliac_claim_verdict(answer: Option<&Value>) -> &'static str {
    if truthy(get(answer, "ok")) {
        let guest = get(get(answer, "data"), "why").and_then(Value::as_str) == Some("guest");
        return if guest { "keep" } else { "done" };
    }
    let receipt = get(answer, "error").and_then(Value::as_str) == Some("receipt");
    let mendable = get(answer, "why").and_then(Value::as_str).is_some_and(|w| ARENA_CLAIM_MENDABLE.contains(&w));
    if receipt && !mendable {
        "done"
    } else {
        "keep"
    }
}
