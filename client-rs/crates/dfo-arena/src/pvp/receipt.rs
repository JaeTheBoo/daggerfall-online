//! The relay's signed fall receipts as the client reads them (src/net/wild/wildReceipt.js): a fall `f1`, a killer's
//! collect `g1` and a ship's wreck `n1`, each `<v>.<base64url(JSON claims)>.<base64url(signature)>`. The client reads the
//! claims, signed or not, never a verdict: minting and verifying are the relay's and the account service's.

use serde_json::{Map, Value};

use super::js::is_safe_int;

/// The fall receipt's version (src/net/wild/wildReceipt.js `WILD_RECEIPT_V`).
pub const WILD_RECEIPT_V: &str = "f1";
/// How long a receipt is carried, s (src/net/wild/wildReceipt.js `WILD_RECEIPT_TTL_S`).
pub const WILD_RECEIPT_TTL_S: f64 = 3600.0;
/// How long the fallen's own tab has to take its drop first, s (src/net/wild/wildReceipt.js `WILD_FALL_GRACE_S`).
pub const WILD_FALL_GRACE_S: f64 = 30.0;
/// A receipt's most length on the wire, UTF-16 units (src/net/wild/wildReceipt.js `WILD_RECEIPT_MAX`).
pub const WILD_RECEIPT_MAX: usize = 512;
/// A fall's most villain points (src/net/wild/wildReceipt.js `WILD_VILLAIN_MAX`).
pub const WILD_VILLAIN_MAX: f64 = 10_000.0;
/// The most worn pieces an offer lists (src/net/wild/wildReceipt.js `WILD_WORN_MAX`).
pub const WILD_WORN_MAX: f64 = 16.0;
/// The collect's version (src/net/wild/wildReceipt.js `WILD_COLLECT_V`).
pub const WILD_COLLECT_V: &str = "g1";
/// How long a collect is carried, s (src/net/wild/wildReceipt.js `WILD_COLLECT_TTL_S`).
pub const WILD_COLLECT_TTL_S: f64 = 300.0;
/// The wreck's version (src/net/wild/wildReceipt.js `SEA_WRECK_V`).
pub const SEA_WRECK_V: &str = "n1";
/// How long a wreck's receipt is good, s (src/net/wild/wildReceipt.js `SEA_WRECK_TTL_S`).
pub const SEA_WRECK_TTL_S: f64 = 3600.0;
/// How long the wrecked captain's own tab has first, s (src/net/wild/wildReceipt.js `SEA_WRECK_GRACE_S`).
pub const SEA_WRECK_GRACE_S: f64 = 300.0;
/// A boat's most uid (src/net/wild/wildReceipt.js `SEA_BOAT_UID_MAX`).
pub const SEA_BOAT_UID_MAX: f64 = 2_147_483_647.0;

/// Every other receipt's own fields, never in a fall's (wildReceipt.js `WILD_FOREIGN`).
const WILD_FOREIGN: [&str; 19] =
    ["s", "l", "sk", "sw", "sd", "a", "h", "th", "t", "o", "d", "b", "x", "y", "j", "q", "u", "z", "n"];
/// A collect never carries a fall's own fields either (wildReceipt.js `COLLECT_FOREIGN`).
const COLLECT_EXTRA: [&str; 7] = ["f", "w", "wt", "m", "kc", "g", "vp"];
/// A wreck's foreign fields: the fall's but `u` and `b`, and `w`, `wt` (wildReceipt.js `WRECK_FOREIGN`).
const WRECK_EXTRA: [&str; 2] = ["w", "wt"];

/// The grace a fall's killer waits before carrying its receipt, s (src/net/wild/wildReceipt.js `wildFallGraceS`): none
/// where the fallen had gone from the room (`g` 1).
pub fn wild_fall_grace_s(claims: Option<&Value>) -> f64 {
    if claims.and_then(|c| c.get("g")).and_then(Value::as_f64) == Some(1.0) {
        0.0
    } else {
        WILD_FALL_GRACE_S
    }
}

// shortcut: private copy of src/net/identityToken.js:ID_RE, REALM_CHARACTER_RE and _b64url.decode (owned by the net port), dedupe at merge.
/// `ID_RE`: /^[A-Za-z0-9_-]{4,40}$/.
fn id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
/// `REALM_CHARACTER_RE`: /^r[0-9a-f]{20}$/.
fn realm_ok(s: &str) -> bool {
    s.len() == 21 && s.starts_with('r') && s.bytes().skip(1).all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}
/// `WILD_REMAINS_RE`: /^[0-9a-f]{12}$/.
fn remains_ok(s: &str) -> bool {
    s.len() == 12 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}
/// `WILD_ROOM_RE`: /^[a-z]{1,12}:[\x21-\x7e]{1,80}$/.
fn room_ok(s: &str) -> bool {
    let head = s.bytes().take_while(u8::is_ascii_lowercase).count();
    let rest = s.get(head + 1..).unwrap_or("");
    (1..=12).contains(&head)
        && s.as_bytes().get(head) == Some(&b':')
        && (1..=80).contains(&rest.len())
        && rest.bytes().all(|b| (0x21..=0x7e).contains(&b))
}

/// `_b64url.decode`: base64url without padding to bytes, None for anything else (atob's own refusals).
fn b64url_decode(s: &str) -> Option<Vec<u8>> {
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

fn str_of<'a>(c: &'a Map<String, Value>, k: &str) -> Option<&'a str> {
    c.get(k).and_then(Value::as_str)
}
fn num_of(c: &Map<String, Value>, k: &str) -> Option<f64> {
    c.get(k).and_then(Value::as_f64)
}
fn safe(c: &Map<String, Value>, k: &str) -> Option<f64> {
    num_of(c, k).filter(|&x| is_safe_int(x))
}
fn times_ok(c: &Map<String, Value>, ttl: f64) -> bool {
    match (safe(c, "i"), safe(c, "e")) {
        (Some(i), Some(e)) => !(e <= i || e - i > ttl),
        _ => false,
    }
}

/// Everything a well-formed fall receipt's claims must be (src/net/wild/wildReceipt.js `wildReceiptValid`).
pub fn wild_receipt_valid(c: &Value) -> bool {
    let Some(c) = c.as_object() else { return false };
    if WILD_FOREIGN.iter().any(|f| c.contains_key(*f)) {
        return false;
    }
    let (Some(f), Some(k)) = (str_of(c, "f"), str_of(c, "k")) else { return false };
    if !id_ok(f) || !id_ok(k) || f == k {
        return false;
    }
    match str_of(c, "c") {
        Some(ch) if ch.is_empty() || realm_ok(ch) => {}
        _ => return false,
    }
    if !str_of(c, "r").is_some_and(remains_ok) {
        return false;
    }
    match num_of(c, "w") {
        Some(w) if super::js::is_int(w) && (-1.0..WILD_WORN_MAX).contains(&w) => {}
        _ => return false,
    }
    if let Some(wt) = c.get("wt") {
        let ok = wt.as_array().is_some_and(|a| {
            a.len() == 2 && a.iter().all(|n| n.as_f64().is_some_and(|n| is_safe_int(n) && (0.0..65536.0).contains(&n)))
        });
        if !ok {
            return false;
        }
    }
    if c.contains_key("m") && !str_of(c, "m").is_some_and(room_ok) {
        return false;
    }
    if c.contains_key("kc") && !str_of(c, "kc").is_some_and(realm_ok) {
        return false;
    }
    if c.contains_key("g") && num_of(c, "g") != Some(1.0) {
        return false;
    }
    if c.contains_key("vp") && !safe(c, "vp").is_some_and(|vp| vp > 0.0 && vp <= WILD_VILLAIN_MAX) {
        return false;
    }
    times_ok(c, WILD_RECEIPT_TTL_S)
}

/// Everything a well-formed collect's claims must be (src/net/wild/wildReceipt.js `wildCollectValid`).
pub fn wild_collect_valid(c: &Value) -> bool {
    let Some(c) = c.as_object() else { return false };
    if WILD_FOREIGN.iter().chain(COLLECT_EXTRA.iter()).any(|f| c.contains_key(*f)) {
        return false;
    }
    if !str_of(c, "r").is_some_and(remains_ok) || !str_of(c, "k").is_some_and(id_ok) {
        return false;
    }
    if !str_of(c, "c").is_some_and(realm_ok) {
        return false;
    }
    times_ok(c, WILD_COLLECT_TTL_S)
}

/// Everything a well-formed wreck's claims must be (src/net/wild/wildReceipt.js `seaWreckValid`).
pub fn sea_wreck_valid(c: &Value) -> bool {
    let Some(c) = c.as_object() else { return false };
    let foreign = WILD_FOREIGN.iter().filter(|f| **f != "u" && **f != "b").chain(WRECK_EXTRA.iter());
    if foreign.into_iter().any(|f| c.contains_key(*f)) {
        return false;
    }
    let (Some(f), Some(k)) = (str_of(c, "f"), str_of(c, "k")) else { return false };
    if !id_ok(f) || !id_ok(k) || k == f {
        return false;
    }
    if !str_of(c, "c").is_some_and(realm_ok) || !str_of(c, "kc").is_some_and(realm_ok) {
        return false;
    }
    if !str_of(c, "r").is_some_and(remains_ok) {
        return false;
    }
    if !safe(c, "u").is_some_and(|u| (1.0..=SEA_BOAT_UID_MAX).contains(&u)) {
        return false;
    }
    if !matches!(num_of(c, "b"), Some(b) if b == 0.0 || b == 1.0) {
        return false;
    }
    if !str_of(c, "m").is_some_and(room_ok) {
        return false;
    }
    times_ok(c, SEA_WRECK_TTL_S)
}

/// A receipt read: its claims, and whether it carried a signature (`{ ...claims, signed }`).
#[derive(Debug, Clone, PartialEq)]
pub struct ReadReceipt {
    /// The claims as signed.
    pub claims: Map<String, Value>,
    /// A signature rode it (never checked here).
    pub signed: bool,
}

/// A signed shape read, signed or not, never a verdict (wildReceipt.js `readAs`).
fn read_as(v: &str, valid: fn(&Value) -> bool, r: &Value) -> Option<ReadReceipt> {
    let r = r.as_str()?;
    if r.encode_utf16().count() > WILD_RECEIPT_MAX {
        return None;
    }
    let parts: Vec<&str> = r.split('.').collect();
    if parts.len() != 3 || parts[0] != v {
        return None;
    }
    let raw = b64url_decode(parts[1])?;
    // TextDecoder drops a leading UTF-8 BOM and replaces bad bytes
    let body = raw.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&raw);
    let text = String::from_utf8_lossy(body);
    let c: Value = serde_json::from_str(&text).ok()?;
    if !valid(&c) {
        return None;
    }
    let Value::Object(claims) = c else { return None };
    Some(ReadReceipt { claims, signed: !parts[2].is_empty() })
}

/// The client's read of a fall receipt (src/net/wild/wildReceipt.js `readWildReceipt`).
pub fn read_wild_receipt(r: &Value) -> Option<ReadReceipt> {
    read_as(WILD_RECEIPT_V, wild_receipt_valid, r)
}

/// The client's read of a collect (src/net/wild/wildReceipt.js `readWildCollect`).
pub fn read_wild_collect(r: &Value) -> Option<ReadReceipt> {
    read_as(WILD_COLLECT_V, wild_collect_valid, r)
}

/// The client's read of a wreck (src/net/wild/wildReceipt.js `readSeaWreck`).
pub fn read_sea_wreck(r: &Value) -> Option<ReadReceipt> {
    read_as(SEA_WRECK_V, sea_wreck_valid, r)
}
