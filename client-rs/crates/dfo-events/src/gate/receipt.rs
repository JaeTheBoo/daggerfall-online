//! A kill's receipt and a tithe's, as the client reads them: their shapes, their bounds and the claims a receipt
//! carries. Ports `readReceipt` and `receiptValid` of `src/net/gate/gateReceipt.js` and `titheReceiptValid` of
//! `src/net/gate/titheReceipt.js`; minting, verifying and the keys are the relay's and the account service's.

use serde_json::{Map, Value};

/// The only receipt version.
pub const RECEIPT_V: &str = "r1";
/// How long a receipt may be carried: a week.
pub const RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
/// How a receipt was earned.
pub const RECEIPT_EARNED: [&str; 3] = ["dealt", "stood", "rite"];
/// The bound on a receipt's length on the wire.
pub const RECEIPT_MAX: usize = 512;
pub const RECEIPT_LV_MAX: f64 = 999.0;
pub const RECEIPT_PORTENTS_MAX: f64 = 7.0;
/// src/net/bossBody.js BODY_MEASURE_MAX.
pub const BODY_MEASURE_MAX: f64 = 999_999.0;

pub const TITHE_RECEIPT_V: &str = "u1";
pub const TITHE_RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
pub const TITHE_RECEIPT_MAX: usize = 400;
pub const TITHE_RECEIPT_LV_MAX: f64 = 999.0;
pub const TITHE_RECEIPT_FIELDS: [&str; 6] = ["td", "s", "c", "l", "i", "e"];

fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}
fn safe_int(v: Option<&Value>) -> Option<f64> {
    num(v).filter(|x| crate::js::is_safe_integer(*x))
}
/// src/net/identityToken.js ID_RE: `^[A-Za-z0-9_-]{4,40}$`.
pub fn id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
fn boss_id_ok(s: &str) -> bool {
    (1..=16).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase())
}
/// src/net/bossBody.js `bodyMeasureValid`.
pub fn body_measure_valid(m: &Value) -> bool {
    let Some(a) = m.as_array() else { return false };
    a.len() == 6
        && a.iter().all(|n| safe_int(Some(n)).is_some_and(|x| (0.0..=BODY_MEASURE_MAX).contains(&x)))
        && num(a.get(4)).is_some_and(|x| x <= 1.0)
}

/// `receiptValid`: everything a well-formed receipt's claims must be.
pub fn receipt_valid(c: &Value) -> bool {
    let Some(o) = c.as_object() else { return false };
    if o.contains_key("n") || o.contains_key("k") || o.contains_key("o") {
        return false;
    }
    let s = |k: &str| o.get(k).and_then(Value::as_str);
    if !safe_int(o.get("d")).is_some_and(|d| d >= 0.0) {
        return false;
    }
    if !s("b").is_some_and(boss_id_ok) || !s("s").is_some_and(id_ok) {
        return false;
    }
    if !safe_int(o.get("c")).is_some_and(|c| (0.0..=4_294_967_295.0).contains(&c)) {
        return false;
    }
    let x = s("x");
    if !x.is_some_and(|x| RECEIPT_EARNED.contains(&x)) {
        return false;
    }
    if o.contains_key("l") && !safe_int(o.get("l")).is_some_and(|l| (1.0..=RECEIPT_LV_MAX).contains(&l)) {
        return false;
    }
    if o.contains_key("r") && (num(o.get("r")) != Some(1.0) || x == Some("rite")) {
        return false;
    }
    if o.get("m").is_some_and(|m| !body_measure_valid(m)) {
        return false;
    }
    if o.contains_key("p")
        && !(num(o.get("p")).is_some_and(|p| crate::js::is_integer(p) && (1.0..=RECEIPT_PORTENTS_MAX).contains(&p))
            && x != Some("rite"))
    {
        return false;
    }
    let (Some(i), Some(e)) = (safe_int(o.get("i")), safe_int(o.get("e"))) else { return false };
    !(e <= i || e - i > RECEIPT_TTL_S)
}

/// src/net/identityToken.js `bytesFromB64url`: `None` for anything that is not unpadded base64url `atob` reads.
pub fn b64url_decode(s: &str) -> Option<Vec<u8>> {
    if s.is_empty() || s.len() % 4 == 1 {
        return None;
    }
    let val = |b: u8| -> Option<u32> {
        Some(match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        } as u32)
    };
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    for chunk in s.as_bytes().chunks(4) {
        let mut n = 0u32;
        for (i, &b) in chunk.iter().enumerate() {
            n |= val(b)? << (18 - 6 * i);
        }
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..chunk.len() - 1]);
    }
    Some(out)
}

/// `readReceipt`: the claims of a receipt the relay handed this socket, signed or not, with `signed` beside them;
/// `None` for anything that is not a well-formed receipt.
pub fn read_receipt(r: &str) -> Option<Value> {
    if r.encode_utf16().count() > RECEIPT_MAX {
        return None;
    }
    let parts: Vec<&str> = r.split('.').collect();
    if parts.len() != 3 || parts[0] != RECEIPT_V {
        return None;
    }
    let raw = b64url_decode(parts[1])?;
    let text = String::from_utf8_lossy(&raw);
    let c: Value = serde_json::from_str(&text).ok()?;
    if !receipt_valid(&c) {
        return None;
    }
    let mut o: Map<String, Value> = c.as_object()?.clone();
    o.insert("signed".into(), Value::Bool(!parts[2].is_empty()));
    Some(Value::Object(o))
}

/// `titheReceiptValid`.
pub fn tithe_receipt_valid(c: &Value) -> bool {
    let Some(o) = c.as_object() else { return false };
    if o.keys().any(|k| !TITHE_RECEIPT_FIELDS.contains(&k.as_str())) {
        return false;
    }
    safe_int(o.get("td")).is_some_and(|d| d >= 0.0)
        && o.get("s").and_then(Value::as_str).is_some_and(id_ok)
        && safe_int(o.get("c")).is_some_and(|c| (0.0..=4_294_967_295.0).contains(&c))
        && safe_int(o.get("l")).is_some_and(|l| (1.0..=TITHE_RECEIPT_LV_MAX).contains(&l))
        && match (safe_int(o.get("i")), safe_int(o.get("e"))) {
            (Some(i), Some(e)) => !(e <= i || e - i > TITHE_RECEIPT_TTL_S),
            _ => false,
        }
}
