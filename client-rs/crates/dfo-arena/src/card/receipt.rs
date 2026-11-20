//! The card table's cash-out receipt, the client's half (`src/net/card/cardReceipt.js`): the claims' law and the reader.
//! `c1.<base64url(JSON claims)>.<base64url(signature)>`. Minting (the relay's) and verifying (the account service's)
//! are not ported: the client only reads the claims of a receipt it was handed, never a verdict on it.

use serde_json::{Map, Value};

use super::holdem::{js_len, stake_id_ok};
use super::js::safe_int_of;
use super::law::HOLDEM_SEATS_MAX;

/// `src/net/card/cardReceipt.js` `CARD_RECEIPT_V`.
pub const CARD_RECEIPT_V: &str = "c1";
/// `src/net/card/cardReceipt.js` `CARD_RECEIPT_TTL_S`: thirty days.
pub const CARD_RECEIPT_TTL_S: i64 = 30 * 24 * 3600;
/// `src/net/card/cardReceipt.js` `CARD_RECEIPT_MAX`.
pub const CARD_RECEIPT_MAX: usize = 400;
/// `src/net/card/cardReceipt.js` `CARD_RECEIPT_WHY`.
pub const CARD_RECEIPT_WHY: [&str; 5] = ["stood", "broke", "refused", "void", "joined"];
// shortcut: private copy of src/net/identityToken.js:STAKE_GOLD_MAX (owned by the wire crate), dedupe at merge.
const STAKE_GOLD_MAX: i64 = 1_000_000;
/// `src/net/card/cardReceipt.js` `CARD_CASHOUT_MAX`: the most one seat can leave with.
pub const CARD_CASHOUT_MAX: i64 = STAKE_GOLD_MAX * HOLDEM_SEATS_MAX as i64;

/// Another signed shape's fields: refused outright.
const FOREIGN: [&str; 11] = ["n", "k", "t", "o", "d", "b", "x", "y", "c", "q", "a"];

// shortcut: private copy of src/net/identityToken.js:ID_RE (owned by the wire crate), dedupe at merge.
/// `ID_RE` = /^[A-Za-z0-9_-]{4,40}$/.
fn id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `src/net/card/cardReceipt.js` `cardReceiptValid`: everything a well-formed cash-out's claims must be.
pub fn card_receipt_valid(c: &Value) -> bool {
    let Some(o) = c.as_object() else { return false };
    if FOREIGN.iter().any(|f| o.contains_key(*f)) {
        return false;
    }
    if !o.get("s").and_then(Value::as_str).is_some_and(id_ok) {
        return false;
    }
    if !o.get("j").and_then(Value::as_str).is_some_and(stake_id_ok) {
        return false;
    }
    let Some(r) = safe_int_of(o.get("r")).filter(|r| *r >= 0.0 && *r <= CARD_CASHOUT_MAX as f64) else { return false };
    let Some(w) = o.get("w").and_then(Value::as_str).filter(|w| CARD_RECEIPT_WHY.contains(w)) else { return false };
    if (w == "broke" || w == "joined") && r != 0.0 {
        return false;
    }
    let (Some(i), Some(e)) = (safe_int_of(o.get("i")), safe_int_of(o.get("e"))) else { return false };
    e > i && e - i <= CARD_RECEIPT_TTL_S as f64
}

// shortcut: private copy of src/net/identityToken.js:bytesFromB64url (owned by the wire crate), dedupe at merge.
/// `bytesFromB64url`: the bytes of an unpadded base64url string, or `None` (atob refuses a length of 4k+1).
pub fn bytes_from_b64url(s: &str) -> Option<Vec<u8>> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return None;
    }
    if s.len() % 4 == 1 {
        return None;
    }
    let val = |b: u8| -> u32 {
        match b {
            b'A'..=b'Z' => u32::from(b - b'A'),
            b'a'..=b'z' => u32::from(b - b'a') + 26,
            b'0'..=b'9' => u32::from(b - b'0') + 52,
            b'-' => 62,
            _ => 63,
        }
    };
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    for chunk in s.as_bytes().chunks(4) {
        let mut n = 0u32;
        for (k, &b) in chunk.iter().enumerate() {
            n |= val(b) << (18 - 6 * k);
        }
        out.push((n >> 16) as u8);
        if chunk.len() > 2 {
            out.push((n >> 8) as u8);
        }
        if chunk.len() > 3 {
            out.push(n as u8);
        }
    }
    Some(out)
}

/// `TextDecoder().decode`: UTF-8 with replacement, a leading byte-order mark dropped.
fn decode_utf8(raw: &[u8]) -> String {
    let raw = raw.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(raw);
    String::from_utf8_lossy(raw).into_owned()
}

/// `src/net/card/cardReceipt.js` `readCardReceipt`: the claims of a receipt, signed or not (`signed` added), or `None`.
/// Departure: serde_json refuses a lone surrogate escape and a number past f64's range where JSON.parse takes them.
pub fn read_card_receipt(r: &Value) -> Option<Value> {
    let r = r.as_str()?;
    if js_len(r) > CARD_RECEIPT_MAX {
        return None;
    }
    let parts: Vec<&str> = r.split('.').collect();
    if parts.len() != 3 || parts[0] != CARD_RECEIPT_V {
        return None;
    }
    let raw = bytes_from_b64url(parts[1])?;
    let c: Value = serde_json::from_str(&decode_utf8(&raw)).ok()?;
    if !card_receipt_valid(&c) {
        return None;
    }
    let mut o: Map<String, Value> = c.as_object()?.clone();
    o.insert("signed".into(), Value::Bool(!parts[2].is_empty()));
    Some(Value::Object(o))
}
