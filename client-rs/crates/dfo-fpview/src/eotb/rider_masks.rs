//! The mounted pictures' riders (src/player/eyeOfTheBeholder/eotbRiderMasks.js), read from that generated file so the
//! masks live in one place. Each entry is `<width>x<height>:<base64 runs>`.

use std::collections::HashMap;
use std::sync::OnceLock;

const SOURCE: &str = include_str!("../../../../../src/player/eyeOfTheBeholder/eotbRiderMasks.js");

/// Every mask by sprite key (`<archive>_<record>-<frame>`), parsed on first use.
pub fn rider_masks() -> &'static HashMap<&'static str, &'static str> {
    static MASKS: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MASKS.get_or_init(|| {
        SOURCE
            .lines()
            .filter_map(|l| {
                let l = l.trim().strip_prefix('\'')?;
                let (k, rest) = l.split_once("': '")?;
                Some((k, rest.strip_suffix("',")?))
            })
            .collect()
    })
}

/// Standard base64 (with `=` padding) to bytes; `None` on a character outside the alphabet.
pub fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let val = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let s = s.trim_end_matches('=').as_bytes();
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for &c in s {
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
