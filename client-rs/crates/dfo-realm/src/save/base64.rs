//! Base64 to bytes and back (`src/systems/save/base64Bytes.js`), as lenient as the JS: any character outside the
//! alphabet is dropped before decoding.

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `src/systems/save/base64Bytes.js base64ToBytes`.
pub fn base64_to_bytes(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let (mut buf, mut bits) = (0u32, 0u32);
    for c in s.bytes() {
        let Some(v) = B64.iter().position(|b| *b == c) else { continue };
        buf = (buf << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 255) as u8);
        }
    }
    out
}

/// `src/systems/save/base64Bytes.js bytesToBase64`, padded with `=`.
pub fn bytes_to_base64(bytes: &[u8]) -> String {
    let mut s = String::new();
    for ch in bytes.chunks(3) {
        let (a, b, c) = (ch[0], ch.get(1).copied(), ch.get(2).copied());
        let n = (u32::from(a) << 16) | (u32::from(b.unwrap_or(0)) << 8) | u32::from(c.unwrap_or(0));
        let at = |sh: u32| B64[((n >> sh) & 63) as usize] as char;
        s.push(at(18));
        s.push(at(12));
        s.push(if b.is_none() { '=' } else { at(6) });
        s.push(if c.is_none() { '=' } else { at(0) });
    }
    s
}
