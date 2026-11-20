//! The Hour's receipt as the client reads it, ported from `src/net/superDungeon/sdReceipt.js`, and the claims'
//! words and verdicts from `src/net/superDungeon/sdClaims.js`.
//!
//! Minting and verifying (`mintSdReceipt`, `verifySdReceipt`) are the relay's and the account service's halves, and
//! the carrier (`createSdClaims`: its store, retries and calls) is the host's wiring; they are not here.

use serde_json::{Map, Value};

/// The only version this file reads.
pub const SD_RECEIPT_V: &str = "h1";
/// How long a receipt may be carried to the account service: a week.
pub const SD_RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
/// The bound on a receipt's length on the wire.
pub const SD_RECEIPT_MAX: usize = 512;
/// How a receipt was earned.
pub const SD_EARNED: [&str; 2] = ["dealt", "stood"];
/// The Hour's one boss.
pub const SD_RECEIPT_BOSS: &str = "remnant";
/// A slot's bound, a level's.
pub const SD_RECEIPT_SLOT_MAX: f64 = 999_999_999.0;
pub const SD_RECEIPT_LV_MAX: f64 = 999.0;
/// net/bossBody.js `BODY_MEASURE_MAX`.
const BODY_MEASURE_MAX: f64 = 999_999.0;

/// net/identityToken.js's base64url, as `atob` reads it: None for anything that is not one.
pub fn b64url_decode(s: &str) -> Option<Vec<u8>> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') || s.len() % 4 == 1 {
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
        let n = chunk.iter().fold(0u32, |acc, &b| (acc << 6) | val(b)) << (6 * (4 - chunk.len()));
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..chunk.len() - 1]);
    }
    Some(out)
}
/// net/identityToken.js `ID_RE`: an account's id.
pub fn id_ok(v: &Value) -> bool {
    v.as_str().is_some_and(|s| {
        (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    })
}
/// A whole number JSON carries safely.
pub fn safe_int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|&x| crate::js::is_safe_integer(x))
}
/// A JSON number equal to `n`.
pub fn is_num(v: Option<&Value>, n: f64) -> bool {
    v.and_then(Value::as_f64) == Some(n)
}

/// A receipt's claims, signed or not, never a verdict on it: `<version>.<body>.<signature>`, its body's JSON. None
/// for anything that is not one of `version`'s shape within `max`.
pub fn read_receipt_body(r: &str, version: &str, max: usize) -> Option<(Map<String, Value>, bool)> {
    if r.encode_utf16().count() > max {
        return None;
    }
    let parts: Vec<&str> = r.split('.').collect();
    if parts.len() != 3 || parts[0] != version {
        return None;
    }
    let raw = b64url_decode(parts[1])?;
    let text = String::from_utf8_lossy(&raw);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    match serde_json::from_str::<Value>(text).ok()? {
        Value::Object(c) => Some((c, !parts[2].is_empty())),
        _ => None,
    }
}
/// The claims with `signed` added.
pub fn with_signed(mut c: Map<String, Value>, signed: bool) -> Value {
    c.insert("signed".into(), Value::Bool(signed));
    Value::Object(c)
}

fn body_measure_valid(m: &Value) -> bool {
    m.as_array().is_some_and(|a| {
        a.len() == 6
            && a.iter().all(|n| safe_int(Some(n)).is_some_and(|x| (0.0..=BODY_MEASURE_MAX).contains(&x)))
            && a[4].as_f64().is_some_and(|x| x <= 1.0)
    })
}
/// Everything a well-formed Hour receipt's claims must be.
pub fn sd_receipt_valid(c: &Value) -> bool {
    let Some(o) = c.as_object() else { return false };
    if ["n", "k", "t", "o", "w", "y", "r", "h"].iter().any(|k| o.contains_key(*k)) {
        return false;
    }
    let int_in = |k: &str, lo: f64, hi: f64| safe_int(o.get(k)).is_some_and(|x| x >= lo && x <= hi);
    int_in("d", 1.0, SD_RECEIPT_SLOT_MAX)
        && o.get("b").and_then(Value::as_str) == Some(SD_RECEIPT_BOSS)
        && o.get("s").is_some_and(id_ok)
        && int_in("c", 0.0, 4_294_967_295.0)
        && o.get("x").and_then(Value::as_str).is_some_and(|x| SD_EARNED.contains(&x))
        && int_in("l", 1.0, SD_RECEIPT_LV_MAX)
        && o.get("m").is_none_or(body_measure_valid)
        && match (safe_int(o.get("i")), safe_int(o.get("e"))) {
            (Some(i), Some(e)) => e > i && e - i <= SD_RECEIPT_TTL_S,
            _ => false,
        }
}
/// The claims of an Hour receipt the relay handed this socket, with `signed`; None for anything else.
pub fn read_sd_receipt(r: &str) -> Option<Value> {
    let (c, signed) = read_receipt_body(r, SD_RECEIPT_V, SD_RECEIPT_MAX)?;
    sd_receipt_valid(&Value::Object(c.clone())).then(|| with_signed(c, signed))
}

/// The device's Hour receipts not yet settled with the account service.
pub const SD_CLAIMS_KEY: &str = "sd9.sdClaims";
/// The most it keeps for one account, and for every account the device holds.
pub const SD_CLAIMS_MAX: f64 = 96.0;
pub const SD_CLAIMS_ALL_MAX: f64 = 256.0;
/// The least time between two offers of what is kept, ms.
pub const SD_CLAIM_RETRY_MS: f64 = 10.0 * 60.0 * 1000.0;
/// How often a frame asks who is signed in.
pub const SD_ME_POLL_MS: f64 = 1000.0;
/// The words.
pub fn sd_claim_recorded(n: f64) -> String {
    format!("The Hour is broken. Hours broken: {}.", crate::js::num_str(n))
}
pub const SD_CLAIM_TITLE: &str = "The Hour names you Hourbreaker.";
pub const SD_CLAIM_AURA: &str = "You earn the Turning Hour aura.";
pub const SD_CLAIM_GUEST: &str = "Hour not recorded. Add a username within a week to keep it.";
/// The title and aura the Hour grants, in the vocabulary's spelling.
pub const SD_HONOUR_TITLE: &str = "hourbreaker";
pub const SD_HONOUR_AURA: &str = "turninghour";
/// The refusals of a receipt the service can mend.
pub const SD_CLAIM_MENDABLE: [&str; 4] = ["signature", "verify-threw", "future", "clock"];

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}
/// What the account service's answer does to a kept receipt: `done` (let it go) or `keep`.
pub fn sd_claim_verdict(answer: &Value) -> &'static str {
    if truthy(answer.get("ok")) {
        let guest = answer.get("data").and_then(|d| d.get("why")).and_then(Value::as_str) == Some("guest");
        return if guest { "keep" } else { "done" };
    }
    let why = answer.get("why").and_then(Value::as_str);
    let mendable = why.is_some_and(|w| SD_CLAIM_MENDABLE.contains(&w));
    if answer.get("error").and_then(Value::as_str) == Some("receipt") && !mendable {
        "done"
    } else {
        "keep"
    }
}
/// The Hours broken as the account card says them, or None for no record.
pub fn sd_record_text(rec: &Value) -> Option<String> {
    let n = safe_int(rec.as_object()?.get("broken")).filter(|&n| n >= 0.0)?;
    Some(if n > 0.0 { crate::js::num_str(n) } else { "None yet".into() })
}
