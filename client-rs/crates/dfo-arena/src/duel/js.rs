//! The few JavaScript number, string and JSON rules the duel and arena ports lean on, kept exact so a port answers as
//! V8 does: `toFixed`, `toString(36)` of a fraction, `parseInt(s, 16)`, `ToInt32`/`ToUint32`, `Math.round`, base64url
//! as `atob` reads it, UTF-16 lengths and the type tests the validators make on a JSON value.
use serde_json::Value;

/// `Number.isSafeInteger(x)`.
pub(crate) fn is_safe_int(x: f64) -> bool {
    x.is_finite() && x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0
}

/// `Number.isInteger(x)`.
pub(crate) fn is_int(x: f64) -> bool {
    x.is_finite() && x.fract() == 0.0
}

/// A JSON value's number, when it is one (`typeof v === 'number'`).
pub(crate) fn num_of(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}

/// `Number.isSafeInteger(v)` on a JSON value.
pub(crate) fn safe_int_of(v: Option<&Value>) -> Option<i64> {
    num_of(v).filter(|x| is_safe_int(*x)).map(|x| x as i64)
}

/// `v === n` for a JSON value and a number.
pub(crate) fn is_num(v: Option<&Value>, n: f64) -> bool {
    num_of(v) == Some(n)
}

/// JavaScript truthiness of a JSON value (`undefined` for a missing one is falsy).
pub(crate) fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// A string's `length`: its UTF-16 code units.
pub(crate) fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `ToInt32(x)`.
pub(crate) fn to_int32(x: f64) -> i32 {
    to_uint32(x) as i32
}

/// `ToUint32(x)` (`x >>> 0`).
pub(crate) fn to_uint32(x: f64) -> u32 {
    if !x.is_finite() {
        return 0;
    }
    let t = x.trunc();
    let m = t.rem_euclid(4_294_967_296.0);
    m as u32
}

/// `Math.round(x)`: the nearest integer, a half up, with V8's signed zero (-0.5 <= x < 0 rounds to -0).
pub(crate) fn round(x: f64) -> f64 {
    if !x.is_finite() || x.fract() == 0.0 {
        return x;
    }
    if (-0.5..0.0).contains(&x) {
        return -0.0;
    }
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// A whole number as JavaScript prints it (below 1e21 every digit; past it the shortest form, as `String(x)`).
pub(crate) fn int_string(x: f64) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    if x.abs() < 1e21 {
        return format!("{x:.0}");
    }
    exp_string(x)
}

/// A number past 1e21 as `String(x)` writes it: `1.5e+21`.
fn exp_string(x: f64) -> String {
    let s = format!("{x:e}");
    match s.split_once('e') {
        Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
        _ => s,
    }
}

/// `x.toFixed(digits)`: the integer `n` nearest `x * 10^digits`, a tie to the larger, written with the point; past
/// 1e21 the shortest form. Exact: the decimal expansion is read in full, never a rounded product.
pub(crate) fn to_fixed(x: f64, digits: usize) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.abs() >= 1e21 || x.is_infinite() {
        return if x.is_infinite() {
            if x > 0.0 { "Infinity" } else { "-Infinity" }.to_string()
        } else {
            exp_string(x)
        };
    }
    let neg = x < 0.0;
    let exact = format!("{:.1100}", x.abs());
    let (int_part, frac) = exact.split_once('.').unwrap_or((exact.as_str(), ""));
    let mut digs: Vec<u8> = int_part.bytes().chain(frac.bytes().take(digits)).map(|b| b - b'0').collect();
    let up = frac.as_bytes().get(digits).is_some_and(|b| *b >= b'5');
    if up {
        let mut i = digs.len();
        loop {
            if i == 0 {
                digs.insert(0, 1);
                break;
            }
            i -= 1;
            if digs[i] == 9 {
                digs[i] = 0;
            } else {
                digs[i] += 1;
                break;
            }
        }
    }
    let ilen = digs.len() - digits;
    let mut out = String::new();
    let all_zero = digs.iter().all(|d| *d == 0);
    if neg && !all_zero {
        out.push('-');
    }
    for d in &digs[..ilen] {
        out.push((b'0' + d) as char);
    }
    if digits > 0 {
        out.push('.');
        for d in &digs[ilen..] {
            out.push((b'0' + d) as char);
        }
    }
    out
}

/// `x.toString(36)` for `0 <= x < 1` (a `Math.random()` draw), as V8's DoubleToRadixCString writes it: digits only up
/// to the input's own precision, the last one rounded to even with any carry walked back.
pub(crate) fn radix36_fraction(x: f64) -> String {
    const CHARS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if !(0.0..1.0).contains(&x) {
        return String::new();
    }
    let mut integer = x.floor();
    let mut fraction = x - integer;
    let next_up = f64::from_bits(x.to_bits() + 1);
    let mut delta = 0.5 * (next_up - x);
    delta = delta.max(f64::from_bits(1));
    let mut digits: Vec<u8> = Vec::new();
    if fraction >= delta {
        loop {
            fraction *= 36.0;
            delta *= 36.0;
            let digit = fraction as u8;
            digits.push(digit);
            fraction -= f64::from(digit);
            if (fraction > 0.5 || (fraction == 0.5 && (digit & 1) == 1)) && fraction + delta > 1.0 {
                loop {
                    match digits.pop() {
                        None => {
                            integer += 1.0;
                            break;
                        }
                        Some(d) if d + 1 < 36 => {
                            digits.push(d + 1);
                            break;
                        }
                        Some(_) => {}
                    }
                }
                break;
            }
            if fraction < delta {
                break;
            }
        }
    }
    let mut out = int_string(integer);
    if !digits.is_empty() {
        out.push('.');
        out.extend(digits.iter().map(|d| CHARS[*d as usize] as char));
    }
    out
}

/// JavaScript's white space and line terminators (what `parseInt` skips and `\s` matches).
pub(crate) fn js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

/// `parseInt(s, 16)`: leading space skipped, a sign, an optional `0x`, then the hex digits up to the first that is
/// not one. NaN when there are none.
pub(crate) fn parse_int_hex(s: &str) -> f64 {
    let t = s.trim_start_matches(js_space);
    let (neg, t) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let t = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")).unwrap_or(t);
    let mut v = 0.0f64;
    let mut any = false;
    for c in t.chars() {
        match c.to_digit(16) {
            Some(d) => {
                v = v * 16.0 + f64::from(d);
                any = true;
            }
            None => break,
        }
    }
    if !any {
        return f64::NAN;
    }
    if neg {
        -v
    } else {
        v
    }
}

/// The first `n` UTF-16 code units of `s` (`s.slice(0, n)`); a pair split in two keeps neither half's lone surrogate.
pub(crate) fn utf16_prefix(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
}

/// Bytes from base64url as identityToken.js `bytesFromB64url` reads them (`atob` after padding): only the url
/// alphabet, at least one character, and never a length that leaves one character over.
pub(crate) fn b64url_decode(s: &str) -> Option<Vec<u8>> {
    if s.is_empty() || s.len() % 4 == 1 {
        return None;
    }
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
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut acc = 0u32;
    let mut bits = 0u32;
    for c in s.bytes() {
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

/// `JSON.parse(new TextDecoder().decode(bytes))`: invalid UTF-8 replaced, a leading byte-order mark dropped.
pub(crate) fn json_of_bytes(bytes: &[u8]) -> Option<Value> {
    let text = String::from_utf8_lossy(bytes);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    serde_json::from_str(text).ok()
}

/// The claims inside a receipt `<v>.<base64url JSON>.<signature>` of version `v`, and whether it carries a signature,
/// before any check of the claims themselves - the shared first rungs of duelReceipt.js `readDuelReceipt` and
/// arenaReceipt.js `readArenaReceipt`.
pub(crate) fn receipt_body(r: &str, v: &str, max: usize) -> Option<(Value, bool)> {
    if utf16_len(r) > max {
        return None;
    }
    let parts: Vec<&str> = r.split('.').collect();
    if parts.len() != 3 || parts[0] != v {
        return None;
    }
    let raw = b64url_decode(parts[1])?;
    let c = json_of_bytes(&raw)?;
    Some((c, !parts[2].is_empty()))
}

/// identityToken.js `ID_RE`: `^[A-Za-z0-9_-]{4,40}$`.
pub(crate) fn id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Lower-case hex of exactly `n` characters.
pub(crate) fn lower_hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_and_round() {
        assert_eq!(to_fixed(0.125, 2), "0.13");
        assert_eq!(to_fixed(3.0, 2), "3.00");
        assert_eq!(to_fixed(0.995, 2), "0.99");
        assert_eq!(to_fixed(9.999, 2), "10.00");
        assert_eq!(to_fixed(1e21, 2), "1e+21");
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert!(round(-0.2).is_sign_negative());
        assert_eq!(parse_int_hex("  -0x1fz"), -31.0);
        assert!(parse_int_hex("zz").is_nan());
        assert_eq!(b64url_decode("YQ"), Some(b"a".to_vec()));
        assert_eq!(b64url_decode("Y"), None);
        assert_eq!(to_uint32(-1.0), u32::MAX);
        assert_eq!(radix36_fraction(0.5), "0.i");
    }

    /// conformance/arena-duel.fixture.mjs's `radix`: V8's `x.toString(36)` for seeded draws and edges.
    #[test]
    fn radix36_matches_v8() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/arena-duel/session-pure.json");
        let f: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let list = f["radix"].as_array().unwrap();
        assert!(list.len() > 500);
        for x in list {
            let v = match &x[0] {
                Value::String(s) => f64::from_bits(u64::from_str_radix(&s[2..], 16).unwrap()),
                v => v.as_f64().unwrap(),
            };
            assert_eq!(radix36_fraction(v), x[1].as_str().unwrap(), "{v:e}");
        }
    }
}
