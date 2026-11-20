//! THE ELITE BREACH'S RECEIPT as the client reads it, ported from `src/net/eliteGates/egReceipt.js` (`readEgReceipt`,
//! `egReceiptValid`, the company's tag), and the bytes the hub signs over an arch's call (`egCallSig.js egCallBytes`).
//!
//! The relay mints a receipt and the account service verifies its Ed25519 signature; the client only reads the claims
//! to show them and never gives a verdict. The signature checks (`verifyEgReceipt`, `verifyEgCall`) need an Ed25519
//! verifier no crate here carries, and are not ported.

use serde_json::{Map, Value};

use crate::js::{is_safe_integer, number_to_string};

/// `EG_RECEIPT_V`: the only version read.
pub const EG_RECEIPT_V: &str = "e1";
/// `EG_RECEIPT_TTL_S`: how long a receipt may be carried (s).
pub const EG_RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
/// `EG_RECEIPT_MAX`: a receipt's length on the wire, most.
pub const EG_RECEIPT_MAX: usize = 640;
/// `EG_RECEIPT_KINDS`: a Redoubt taken, the member's end, a void.
pub const EG_RECEIPT_KINDS: [&str; 3] = ["w", "x", "v"];
/// `EG_END_WHYS`: how a member's breach may end.
pub const EG_END_WHYS: [&str; 11] =
    ["fall", "home", "tear", "wipe", "last", "empty", "void", "gone", "rehearsal", "forsake", "seal"];
/// `EG_RECEIPT_TRIMS`: the lists the mint may trim, in order.
pub const EG_RECEIPT_TRIMS: [&str; 2] = ["vs", "rl"];
/// `EG_RECEIPT_LIST_MAX`: the most Vestiges a Redoubt's receipt carries.
pub const EG_RECEIPT_LIST_MAX: usize = 32;
/// `EG_RECEIPT_RELS_MAX`: the most Reliquaries an end's carries.
pub const EG_RECEIPT_RELS_MAX: usize = 64;
/// `EG_ANNALS_BITS_MAX`: the bound on an end's `an`.
pub const EG_ANNALS_BITS_MAX: f64 = 1_073_741_823.0;
/// `EG_SHARE_WHOLE`: a share's whole (thousandths).
pub const EG_SHARE_WHOLE: f64 = 1000.0;
/// `EG_MEASURES`: a breach's measures.
pub const EG_MEASURES: usize = 6;
/// `EG_MEASURE_MAX`: a measure's bound.
pub const EG_MEASURE_MAX: f64 = 999_999.0;
/// `EG_CO_TAG_HEX`: the company tag's hex digits.
pub const EG_CO_TAG_HEX: usize = 12;
/// `EG_CALL_SIG_V`: the version leading the call's signed bytes.
pub const EG_CALL_SIG_V: &str = "ec1";

/// `egCompanyTag(subs)`: how many accounts, and the first 12 hex of a 64-bit FNV-1a over them sorted and joined.
pub fn eg_company_tag(subs: &[&str]) -> (usize, String) {
    let mut s: Vec<&str> = subs.to_vec();
    s.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.join(",").bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    (subs.len(), format!("{h:016x}")[..EG_CO_TAG_HEX].to_string())
}

fn int(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    v.and_then(Value::as_f64).is_some_and(|x| is_safe_integer(x) && x >= lo && x <= hi)
}
fn all_of(s: &str, n: std::ops::RangeInclusive<usize>, ok: impl Fn(char) -> bool) -> bool {
    n.contains(&s.chars().count()) && s.chars().all(ok)
}
fn str_of<'a>(c: &'a Map<String, Value>, k: &str) -> Option<&'a str> {
    c.get(k).and_then(Value::as_str)
}

/// `egCompanyValid(co)`: one to eight accounts and a tag.
pub fn eg_company_valid(co: &Value) -> bool {
    let Some(a) = co.as_array().filter(|a| a.len() == 2) else { return false };
    int(a.first(), 1.0, 8.0)
        && a[1]
            .as_str()
            .is_some_and(|t| all_of(t, EG_CO_TAG_HEX..=EG_CO_TAG_HEX, |c| matches!(c, '0'..='9' | 'a'..='f')))
}

/// `egMeasuresValid(m)`: EG_MEASURES whole numbers, each 0..EG_MEASURE_MAX.
pub fn eg_measures_valid(m: &Value) -> bool {
    m.as_array().is_some_and(|a| a.len() == EG_MEASURES && a.iter().all(|n| int(Some(n), 0.0, EG_MEASURE_MAX)))
}

/// `egReceiptValid(c)`: everything a well-formed breach receipt's claims must be.
pub fn eg_receipt_valid(c: &Value) -> bool {
    let Some(c) = c.as_object() else { return false };
    if ["n0", "k", "o", "d", "x", "r", "y"].iter().any(|k| c.contains_key(*k)) {
        return false;
    }
    let Some(q) = str_of(c, "q").filter(|q| EG_RECEIPT_KINDS.contains(q)) else { return false };
    let hex = |ch: char| matches!(ch, '0'..='9' | 'a'..='f');
    if !str_of(c, "b").is_some_and(|b| all_of(b, 16..=16, hex)) {
        return false;
    }
    if !str_of(c, "s").is_some_and(|s| all_of(s, 4..=40, |ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')) {
        return false;
    }
    if !str_of(c, "z").is_some_and(|z| all_of(z, 16..=32, |ch| ch.is_ascii_lowercase() || ch.is_ascii_digit())) {
        return false;
    }
    let (i, e) = (c.get("i").and_then(Value::as_f64), c.get("e").and_then(Value::as_f64));
    match (i, e) {
        (Some(i), Some(e)) if is_safe_integer(i) && is_safe_integer(e) && e > i && e - i <= EG_RECEIPT_TTL_S => {}
        _ => return false,
    }
    if q == "v" {
        return c.keys().all(|f| ["q", "b", "s", "z", "i", "e"].contains(&f.as_str()));
    }
    let g = |k: &str| c.get(k);
    let has = |k: &str| c.contains_key(k);
    if !(int(g("c"), 0.0, 4_294_967_295.0)
        && int(g("h"), 0.0, 99_999.0)
        && int(g("t"), 0.0, 7.0 * 24.0 * 3600.0)
        && int(g("n"), 0.0, 8.0)
        && int(g("ew"), 0.0, 999.0)
        && int(g("l"), 1.0, 999.0))
    {
        return false;
    }
    let one = |k: &str| g(k).and_then(Value::as_f64) == Some(1.0);
    if has("rh") && !one("rh") {
        return false;
    }
    if has("lk") && !str_of(c, "lk").is_some_and(|s| all_of(s, 1..=16, |ch| ch.is_ascii_lowercase())) {
        return false;
    }
    if has("ft") && !int(g("ft"), 0.0, 7.0) {
        return false;
    }
    if has("an") && (q != "x" || !int(g("an"), 0.0, EG_ANNALS_BITS_MAX)) {
        return false;
    }
    if has("co") && !g("co").is_some_and(eg_company_valid) {
        return false;
    }
    if has("td") && (q != "x" || !int(g("td"), 0.0, 7.0 * 24.0 * 3600.0)) {
        return false;
    }
    if has("sh") && (q != "w" || !int(g("sh"), 0.0, EG_SHARE_WHOLE)) {
        return false;
    }
    if has("m") && (q != "w" || !g("m").is_some_and(eg_measures_valid)) {
        return false;
    }
    if has("nr") && (q != "x" || !one("nr")) {
        return false;
    }
    if has("fl") && !int(g("fl"), 0.0, 2.0) {
        return false;
    }
    if has("lb") && (q != "w" || !one("lb")) {
        return false;
    }
    let arr = |k: &str| g(k).and_then(Value::as_array);
    if has("vs")
        && (q != "w"
            || !arr("vs").is_some_and(|a| {
                a.len() <= EG_RECEIPT_LIST_MAX
                    && a.iter().all(|p| {
                        p.as_array()
                            .is_some_and(|p| p.len() == 2 && int(p.first(), 0.0, 99.0) && int(p.get(1), 1.0, 3.0))
                    })
            }))
    {
        return false;
    }
    if has("rl")
        && (q != "x"
            || !arr("rl")
                .is_some_and(|a| a.len() <= EG_RECEIPT_RELS_MAX && a.iter().all(|w| int(Some(w), 1.0, 19_999.0))))
    {
        return false;
    }
    if has("wg") && !arr("wg").is_some_and(|a| a.len() <= 3 && a.iter().all(|d| int(Some(d), 0.0, 31.0))) {
        return false;
    }
    if (has("lk") || has("ft")) && q != "w" {
        return false;
    }
    if q == "w" {
        return int(g("w"), 1.0, 19_999.0) && !has("why");
    }
    str_of(c, "why").is_some_and(|w| EG_END_WHYS.contains(&w)) && !has("w")
}

/// `bytesFromB64url` (`identityToken.js`): unpadded base64url to bytes, None for an empty string, a character
/// outside the alphabet, or a length of 4k+1.
fn b64url_decode(s: &str) -> Option<Vec<u8>> {
    if s.is_empty() || s.len() % 4 == 1 {
        return None;
    }
    let (mut out, mut acc, mut bits) = (Vec::with_capacity(s.len() * 3 / 4), 0u32, 0u32);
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

/// `readEgReceipt(r)`: the claims of a receipt the relay handed this socket, signed or not (`signed` added), never a
/// verdict on it; None for anything that is not a well-formed breach receipt.
pub fn read_eg_receipt(r: &str) -> Option<Value> {
    if r.encode_utf16().count() > EG_RECEIPT_MAX {
        return None;
    }
    let parts: Vec<&str> = r.split('.').collect();
    if parts.len() != 3 || parts[0] != EG_RECEIPT_V {
        return None;
    }
    let raw = b64url_decode(parts[1])?;
    // TextDecoder drops a leading byte-order mark before JSON.parse sees the text.
    let text = String::from_utf8_lossy(&raw);
    let mut c: Value = serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(&text)).ok()?;
    if !eg_receipt_valid(&c) {
        return None;
    }
    c.as_object_mut()?.insert("signed".into(), Value::Bool(!parts[2].is_empty()));
    Some(c)
}

/// The arch's site a call names (`site`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CallSite {
    /// World pixel x.
    pub px: f64,
    /// World pixel y.
    pub py: f64,
    /// x.
    pub x: f64,
    /// y.
    pub y: f64,
    /// z.
    pub z: f64,
    /// Bearing.
    pub yaw: f64,
}

/// `egCallBytes(c)`: THE SIGNED BYTES of a call's arch fields, in their fixed order. `ew` None writes 0.
pub fn eg_call_bytes(b: &str, os: &str, o: &str, op: f64, ew: Option<f64>, s: &CallSite) -> String {
    let n = number_to_string;
    format!(
        "{EG_CALL_SIG_V}|{b}|{os}|{o}|{}|{}|{}|{}|{}|{}|{}|{}",
        n(op),
        n(ew.unwrap_or(0.0)),
        n(s.px),
        n(s.py),
        n(s.x),
        n(s.y),
        n(s.z),
        n(s.yaw)
    )
}
