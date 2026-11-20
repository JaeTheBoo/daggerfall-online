//! Small JS helpers the sea-and-sky events share (the Sky-Ketch, starfall, delves and the sea serpent): the seeded
//! draw (`systems/wind/wind.js seededRng`), the text core's `{name}` fill, and the receipt reader every event's
//! `read*Receipt` keeps (`net/identityToken.js` base64url, `ID_RE`; `net/bossBody.js bodyMeasureValid`).

use serde_json::{Map, Value};

/// `seededRng(seed)`: mulberry32, one draw in [0, 1) a call.
#[derive(Debug, Clone)]
pub struct SeededRng(u32);

impl SeededRng {
    /// A generator from `seed >>> 0`.
    pub fn new(seed: u32) -> Self {
        SeededRng(seed)
    }
    /// The next draw.
    pub fn next_f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// The text core's English with its `{name}` holes filled (`t(key, en, args)` with no translation loaded).
pub fn fill(en: &str, args: &[(&str, String)]) -> String {
    let mut out = en.to_string();
    for (k, v) in args {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

/// `bytesFromB64url`: the bytes of a base64url string (no padding), or None for any other string.
pub fn b64url_decode(s: &str) -> Option<Vec<u8>> {
    let val = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        } as u32)
    };
    if s.is_empty() || s.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for &c in s.as_bytes() {
        acc = (acc << 6) | val(c)?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// `ID_RE`: `/^[A-Za-z0-9_-]{4,40}$/`.
pub fn id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `/^[0-9a-f]{n}$/`.
pub fn hex_of(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `Number.isSafeInteger(v)` for a JSON value: its number, or None.
pub fn safe_int(v: Option<&Value>) -> Option<f64> {
    let x = v?.as_f64()?;
    crate::js::is_safe_integer(x).then_some(x)
}

/// `bodyMeasureValid`: six whole numbers in 0..=999,999, the fifth at most 1.
pub fn body_measure_valid(m: &Value) -> bool {
    let Some(a) = m.as_array() else { return false };
    a.len() == 6
        && a.iter().all(|n| safe_int(Some(n)).is_some_and(|x| (0.0..=999_999.0).contains(&x)))
        && a[4].as_f64().is_some_and(|x| x <= 1.0)
}

/// What every event's `read*Receipt` does before its own claims check: a string of at most `max` characters in three
/// dot-parts, the first `ver`, the second base64url JSON of an object. Answers the claims and whether it is signed.
pub fn receipt_claims(r: &str, ver: &str, max: usize) -> Option<(Map<String, Value>, bool)> {
    if r.encode_utf16().count() > max {
        return None;
    }
    let parts: Vec<&str> = r.split('.').collect();
    if parts.len() != 3 || parts[0] != ver {
        return None;
    }
    let raw = b64url_decode(parts[1])?;
    let text = String::from_utf8_lossy(&raw);
    match serde_json::from_str::<Value>(&text).ok()? {
        Value::Object(c) => Some((c, !parts[2].is_empty())),
        _ => None,
    }
}

/// A read receipt as the page holds it: its claims and `signed`.
pub fn signed_claims(mut c: Map<String, Value>, signed: bool) -> Value {
    c.insert("signed".into(), Value::Bool(signed));
    Value::Object(c)
}

/// `Math.hypot(a, b)`, V8's.
pub fn hypot(a: f64, b: f64) -> f64 {
    dfo_motor::jsmath::hypot2(a, b)
}

/// `n | 0` read as a number.
pub fn int32(x: f64) -> f64 {
    f64::from(crate::js::to_int32(x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mulberry_and_b64() {
        let mut r = SeededRng::new(1);
        assert!((r.next_f64() - 0.627_073_940_588_161_5).abs() < 1e-15);
        assert_eq!(b64url_decode("eyJhIjoxfQ").unwrap(), br#"{"a":1}"#);
        assert!(b64url_decode("a").is_none());
    }
}
