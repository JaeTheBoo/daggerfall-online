//! What the raid, dragon and staff modules share beyond `crate::js`: the text's `{name}` fill, a receipt's base64url
//! body read as `JSON.parse` reads it, mulberry32 (`systems/wind/wind.js seededRng`), `Math.imul`, and JS's string
//! trims and UTF-16 lengths.

use serde_json::Value;

use crate::js::num_str;

/// A value a text's `{name}` is filled with: `String(value)` of a string or a number.
#[derive(Clone, Debug)]
pub enum Arg {
    S(String),
    N(f64),
}
impl From<&str> for Arg {
    fn from(s: &str) -> Self {
        Arg::S(s.to_string())
    }
}
impl From<String> for Arg {
    fn from(s: String) -> Self {
        Arg::S(s)
    }
}
impl From<f64> for Arg {
    fn from(n: f64) -> Self {
        Arg::N(n)
    }
}
impl Arg {
    fn text(&self) -> String {
        match self {
            Arg::S(s) => s.clone(),
            Arg::N(n) => num_str(*n),
        }
    }
}

/// `textManager.js t(key, en, args)` in English: each `{name}` with an argument filled, any other left as it stands.
pub fn fill(pattern: &str, args: &[(&str, Arg)]) -> String {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        match after.find('}') {
            Some(j) => {
                let name = &after[..j];
                match args.iter().find(|(k, _)| *k == name) {
                    Some((_, v)) => out.push_str(&v.text()),
                    None => out.push_str(&rest[i..i + j + 2]),
                }
                rest = &after[j + 1..];
            }
            None => {
                out.push_str(&rest[i..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// `Math.imul`.
pub fn imul(a: f64, b: f64) -> i32 {
    crate::js::to_int32(a).wrapping_mul(crate::js::to_int32(b))
}

/// mulberry32 from its advanced state: `wind.js mulberryDraw`.
pub fn mulberry_draw(a: u32) -> f64 {
    let mut t = a;
    t = (t ^ (t >> 15)).wrapping_mul(t | 1);
    t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
    f64::from(t ^ (t >> 14)) / 4_294_967_296.0
}

/// `wind.js seededRng(seed)`: mulberry32 off a seed (`seed >>> 0`).
#[derive(Clone, Debug)]
pub struct Mulberry(pub u32);
impl Mulberry {
    pub fn new(seed: f64) -> Self {
        Mulberry(crate::js::to_uint32(seed))
    }
    /// The next draw in [0, 1).
    pub fn draw(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        mulberry_draw(self.0)
    }
}

/// JS `String.prototype.trim`: white space and line ends, the byte-order mark among them.
pub fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

/// A string's `.length`: its UTF-16 units.
pub fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `.slice(0, max)` by UTF-16 units (a pair cut in half reads as U+FFFD, where JS keeps the lone half).
pub fn utf16_cut(s: &str, max: usize) -> String {
    if utf16_len(s) <= max {
        return s.to_string();
    }
    let units: Vec<u16> = s.encode_utf16().take(max).collect();
    String::from_utf16_lossy(&units)
}

/// `identityToken.js bytesFromB64url`: base64url text to bytes, null for anything `atob` refuses.
pub fn b64url_decode(s: &str) -> Option<Vec<u8>> {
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
        for (i, &b) in chunk.iter().enumerate() {
            n |= val(b) << (18 - 6 * i);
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

/// A signed receipt's three parts read as every reader reads them (`raidReceipt.js readRaidReceipt`'s steps): the
/// version, the body base64url-decoded, UTF-8 read lossily, `JSON.parse`d. Answers the claims and whether it is signed.
pub fn receipt_claims(r: &Value, version: &str, max: usize) -> Option<(Value, bool)> {
    let r = r.as_str()?;
    if utf16_len(r) > max {
        return None;
    }
    let parts: Vec<&str> = r.split('.').collect();
    if parts.len() != 3 || parts[0] != version {
        return None;
    }
    let raw = b64url_decode(parts[1])?;
    let text = String::from_utf8_lossy(&raw);
    // TextDecoder drops one leading byte-order mark.
    let c: Value = serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(&text)).ok()?;
    Some((c, !parts[2].is_empty()))
}

/// `{ ...c, signed }`.
pub fn with_signed(mut c: Value, signed: bool) -> Value {
    if let Value::Object(m) = &mut c {
        m.insert("signed".into(), Value::Bool(signed));
    }
    c
}

/// A field as a number when it is one (never coerced).
pub fn num(v: &Value, k: &str) -> Option<f64> {
    v.get(k)?.as_f64()
}

/// `Number.isSafeInteger(v[k])`.
pub fn safe_int(v: &Value, k: &str) -> Option<f64> {
    num(v, k).filter(|x| crate::js::is_safe_integer(*x))
}

/// `Number.isSafeInteger(v) && lo <= v <= hi`.
pub fn int_in(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    v.and_then(Value::as_f64).is_some_and(|x| crate::js::is_safe_integer(x) && x >= lo && x <= hi)
}

/// Is a field absent (`undefined`)? JSON's `null` is a value.
pub fn absent(v: &Value, k: &str) -> bool {
    v.get(k).is_none()
}

/// `JSON.stringify` of a value: numbers as `String(n)` writes them (a non-finite one `null`), keys in their order.
pub fn js_stringify(v: &Value) -> String {
    match v {
        Value::Number(n) => {
            let x = n.as_f64().unwrap_or(f64::NAN);
            if x.is_finite() {
                num_str(x)
            } else {
                "null".into()
            }
        }
        Value::Array(a) => format!("[{}]", a.iter().map(js_stringify).collect::<Vec<_>>().join(",")),
        Value::Object(m) => format!(
            "{{{}}}",
            m.iter()
                .map(|(k, v)| format!("{}:{}", Value::from(k.as_str()), js_stringify(v)))
                .collect::<Vec<_>>()
                .join(",")
        ),
        other => other.to_string(),
    }
}

/// A hex SHA-256 of a text's UTF-8 (`raidLaw.js raidTownsHash`'s digest).
pub fn sha256_hex(text: &str) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
        0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
        0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
        0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
        0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
        0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] =
        [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = text.as_bytes().to_vec();
    let bits = (msg.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers() {
        assert_eq!(
            fill("Wave {n} of {of} on {town}{x}", &[("n", 1.0.into()), ("of", 3.0.into()), ("town", "A".into())]),
            "Wave 1 of 3 on A{x}"
        );
        assert_eq!(b64url_decode("eyJhIjoxfQ").unwrap(), br#"{"a":1}"#);
        assert!(b64url_decode("a").is_none());
        assert_eq!(sha256_hex("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(js_trim("\u{feff} a \n"), "a");
    }
}
