//! Helpers several modules port from the same JS file: `src/net/identityToken.js` and `src/net/dice.js`.

/// `src/net/identityToken.js` `ID_RE`: `^[A-Za-z0-9_-]{4,40}$`.
pub fn id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `src/net/identityToken.js` `bytesFromB64url`: unpadded base64url to bytes as `atob` reads it (trailing bits
/// ignored), or `None` for an empty string, a character outside the url alphabet, or a length of 4k+1.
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

/// `src/net/dice.js` `drawBelow`: one unbiased draw in 0..m (m in 1..=2^32) off a source of uniform 32-bit
/// integers, redrawing above the largest multiple of m. A source that fails ends the draw with its error.
pub fn draw_below<E>(m: u64, mut next: impl FnMut() -> Result<u32, E>) -> Result<u64, E> {
    let m = m.max(1);
    let limit = (1u64 << 32) - ((1u64 << 32) % m);
    loop {
        let x = u64::from(next()?);
        if x < limit {
            return Ok(x % m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_as_atob() {
        assert_eq!(b64url_decode("YQ"), Some(b"a".to_vec()));
        assert_eq!(b64url_decode("Y"), None);
        assert_eq!(b64url_decode("Y+"), None);
        assert!(id_ok("abcd") && !id_ok("abc") && !id_ok("ab.d"));
    }

    #[test]
    fn draw_redraws_above_the_limit() {
        let mut seq = [u32::MAX, 7].into_iter();
        assert_eq!(draw_below::<()>(3, || Ok(seq.next().unwrap_or(0))), Ok(1));
    }
}
