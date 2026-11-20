//! A ranked game's receipt, the client's half (`src/net/iliac/iliacReceipt.js`): the claims' law and the reader.
//! `i1.<base64url(JSON claims)>.<base64url(signature)>`. Minting (the relay's, `mintIliacReceipt`) and verifying (the
//! account service's, `verifyIliacReceipt`) sign and check Ed25519 and are not ported: the client only reads the claims
//! of a receipt it was handed, never a verdict on it.

use serde_json::Value;

use crate::js::{is_safe_integer, utf16_len};

/// `src/net/iliac/iliacReceipt.js ILIAC_HOW`.
pub const ILIAC_HOW: [&str; 4] = ["holdings", "power", "draw", "left"];
/// `src/net/iliac/iliacReceipt.js ILIAC_RECEIPT_V`.
pub const ILIAC_RECEIPT_V: &str = "i1";
/// `src/net/iliac/iliacReceipt.js ILIAC_RECEIPT_TTL_S`: a week.
pub const ILIAC_RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
/// `src/net/iliac/iliacReceipt.js ILIAC_RECEIPT_MAX`.
pub const ILIAC_RECEIPT_MAX: usize = 640;
const FOREIGN: [&str; 17] = ["a", "s", "q", "u", "z", "w", "n", "k", "t", "g", "o", "d", "b", "c", "x", "y", "l"];

/// `src/net/iliac/iliacReceipt.js ILIAC_GAME_ID_RE`: sixteen lower-case hex digits.
pub fn iliac_game_id_ok(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `src/net/identityToken.js ID_RE`: `^[A-Za-z0-9_-]{4,40}$`.
pub fn account_id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `src/net/identityToken.js bytesFromB64url`: unpadded base64url to bytes as `atob` reads it, or `None`.
// shortcut: private copy of src/net/identityToken.js:bytesFromB64url (dfo-arena common.rs holds another), dedupe at merge.
pub fn b64url_decode(s: &str) -> Option<Vec<u8>> {
    if s.is_empty() || s.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for b in s.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// `src/net/iliac/iliacReceipt.js iliacReceiptValid`: everything a well-formed game receipt's claims must be.
pub fn iliac_receipt_valid(c: &Value) -> bool {
    let Some(o) = c.as_object() else { return false };
    if FOREIGN.iter().any(|k| o.contains_key(*k)) {
        return false;
    }
    if !o.get("j").and_then(Value::as_str).is_some_and(iliac_game_id_ok) {
        return false;
    }
    let Some(h) = o.get("h").and_then(Value::as_str).filter(|h| ILIAC_HOW.contains(h)) else { return false };
    let f_ok = o
        .get("f")
        .and_then(Value::as_array)
        .is_some_and(|f| f.len() == 2 && f.iter().all(|s| s.as_str().is_some_and(account_id_ok)) && f[0] != f[1]);
    if !f_ok {
        return false;
    }
    let Some(r) = o.get("r").and_then(Value::as_f64).filter(|r| [0.0, 1.0, 2.0].contains(r)) else { return false };
    if (r == 2.0) != (h == "draw") {
        return false;
    }
    let int = |k: &str| o.get(k).and_then(Value::as_f64).filter(|x| is_safe_integer(*x));
    let (Some(i), Some(e)) = (int("i"), int("e")) else { return false };
    e > i && e - i <= ILIAC_RECEIPT_TTL_S
}

/// `src/net/iliac/iliacReceipt.js readIliacReceipt`: the claims of a receipt, signed or not (`signed` added), or `None`.
pub fn read_iliac_receipt(r: &Value) -> Option<Value> {
    let r = r.as_str().filter(|s| utf16_len(s) <= ILIAC_RECEIPT_MAX)?;
    let parts: Vec<&str> = r.split('.').collect();
    if parts.len() != 3 || parts[0] != ILIAC_RECEIPT_V {
        return None;
    }
    let raw = b64url_decode(parts[1])?;
    let text = String::from_utf8_lossy(&raw);
    // TextDecoder drops a leading byte-order mark.
    let c: Value = serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(&text)).ok()?;
    if !iliac_receipt_valid(&c) {
        return None;
    }
    let mut m = c.as_object().cloned()?;
    m.insert("signed".into(), Value::Bool(!parts[2].is_empty()));
    Some(Value::Object(m))
}
