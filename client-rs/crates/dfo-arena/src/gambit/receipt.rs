//! A rated game's receipt as the client reads it (`src/net/gambit/gambitReceipt.js`): `g1.<body>.<signature>`. The
//! client reads the claims and never judges the signature; minting and verifying are the relay's and the service's.

use super::js::{get, js_len, safe_int, string};
use serde_json::Value;

/// `GAMBIT_HOW`: how a rated game ended.
pub const GAMBIT_HOW: [&str; 4] = ["king", "forfeit", "idle", "left"];
/// `GAMBIT_RECEIPT_V`.
pub const GAMBIT_RECEIPT_V: &str = "g1";
/// `GAMBIT_RECEIPT_TTL_S`: a week.
pub const GAMBIT_RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
/// `GAMBIT_RECEIPT_MAX`: a receipt's length bound on the wire.
pub const GAMBIT_RECEIPT_MAX: usize = 640;
const NOT_A_GAMES: [&str; 17] = ["a", "s", "q", "u", "z", "w", "n", "k", "t", "g", "o", "d", "b", "c", "x", "y", "l"];

/// `GAMBIT_GAME_ID_RE`: `^[0-9a-f]{16}$`.
pub fn game_id_ok(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
// shortcut: private copy of net/identityToken.js ID_RE (owned by no arena module), dedupe at merge.
/// `ID_RE`: `^[A-Za-z0-9_-]{4,40}$`.
pub fn id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `gambitReceiptValid(c)`: everything a well-formed game receipt's claims must be.
pub fn gambit_receipt_valid(c: &Value) -> bool {
    if !c.is_object() || NOT_A_GAMES.iter().any(|k| get(c, k).is_some()) {
        return false;
    }
    if !string(get(c, "j")).is_some_and(game_id_ok) || !string(get(c, "h")).is_some_and(|h| GAMBIT_HOW.contains(&h)) {
        return false;
    }
    let f = get(c, "f").and_then(Value::as_array);
    let f_ok = f
        .is_some_and(|f| f.len() == 2 && f.iter().all(|s| string(Some(s)).is_some_and(id_ok)) && f.first() != f.get(1));
    if !f_ok || super::js::seat(get(c, "r")).is_none() {
        return false;
    }
    match (safe_int(get(c, "i")), safe_int(get(c, "e"))) {
        (Some(i), Some(e)) => e > i && e - i <= GAMBIT_RECEIPT_TTL_S,
        _ => false,
    }
}

// shortcut: private copy of net/identityToken.js bytesFromB64url (owned by no arena module), dedupe at merge.
/// `bytesFromB64url(s)`: base64url to bytes as `atob` decodes it (trailing bits ignored), or None.
pub fn bytes_from_b64url(s: &str) -> Option<Vec<u8>> {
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

/// `readGambitReceipt(r)`: the claims of a receipt, signed or not, with `signed`; None for anything that is not a
/// well-formed game receipt.
// shortcut: serde_json refuses a number past f64's range and a lone surrogate escape, which JSON.parse takes; such a
// body reads None here. Upgrade if the relay ever writes either.
pub fn read_gambit_receipt(r: &Value) -> Option<Value> {
    let r = string(Some(r)).filter(|r| js_len(r) <= GAMBIT_RECEIPT_MAX)?;
    let parts: Vec<&str> = r.split('.').collect();
    let [v, body, sig] = parts.as_slice() else { return None };
    if *v != GAMBIT_RECEIPT_V {
        return None;
    }
    let raw = bytes_from_b64url(body)?;
    let text = String::from_utf8_lossy(&raw);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let mut c: Value = serde_json::from_str(text).ok()?;
    if !gambit_receipt_valid(&c) {
        return None;
    }
    c.as_object_mut()?.insert("signed".into(), Value::Bool(!sig.is_empty()));
    Some(c)
}
