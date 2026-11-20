//! The few JavaScript semantics the item rules lean on, so a port reads the same numbers and strings the JS does:
//! truthiness, strict equality, `Math.round`, `ToInt32`, `Number.prototype.toString`, `toFixed`, `JSON.stringify`
//! and the claim book's `keyOf` hash (`src/net/realm/claimBook.js`).

use serde_json::{Map, Value};

/// JS truthiness of a value, `undefined` (absent) being false.
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
    }
}

/// JS `===` between two read fields, `None` being `undefined`. Arrays and objects are distinct references, so never
/// equal: two items read off the wire never share one.
pub fn strict_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Null), Some(Value::Null)) => true,
        (Some(Value::Bool(x)), Some(Value::Bool(y))) => x == y,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(Value::String(x)), Some(Value::String(y))) => x == y,
        _ => false,
    }
}

/// JS `v ?? d`: the value unless it is `undefined` or `null`.
pub fn nullish_or<'a>(v: Option<&'a Value>, d: &'a Value) -> &'a Value {
    match v {
        None | Some(Value::Null) => d,
        Some(x) => x,
    }
}

/// `Math.round`: the nearest integer, a half rounded up (toward +Infinity).
pub fn round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// `ToInt32`: what `|`, `&`, `>>` and `<<` read a number as.
pub fn to_int32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    let m = x.trunc().rem_euclid(4_294_967_296.0);
    m as u32 as i32
}

/// `ToUint32`, what `>>>` reads.
pub fn to_uint32(x: f64) -> u32 {
    to_int32(x) as u32
}

/// A number as a whole array index, if it is one (`-0` reads as `0`, as a property key does).
pub fn index_of(x: f64) -> Option<i64> {
    (x.is_finite() && x.fract() == 0.0 && x.abs() < 9_007_199_254_740_992.0).then_some(x as i64)
}

/// The shortest digits that read back as `x` (positive, finite, non-zero) and the power of ten of the first.
fn digits(x: f64) -> (String, i32) {
    let s = format!("{:e}", x);
    let (mant, exp) = s.split_once('e').unwrap_or((s.as_str(), "0"));
    (mant.replace('.', ""), exp.parse().unwrap_or(0))
}

/// `Number.prototype.toString()` / `String(x)`.
pub fn number_to_string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x == 0.0 {
        return "0".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let (d, e) = digits(x.abs());
    let k = d.len() as i32;
    let n = e + 1;
    let body = if k <= n && n <= 21 {
        format!("{d}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &d[..n as usize], &d[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{d}", "0".repeat((-n) as usize))
    } else {
        let exp = n - 1;
        let mant = if k == 1 {
            d.clone()
        } else {
            format!("{}.{}", &d[..1], &d[1..])
        };
        format!("{mant}e{}{}", if exp >= 0 { "+" } else { "-" }, exp.abs())
    };
    format!("{sign}{body}")
}

/// `Number.prototype.toFixed(f)`: an exact half rounds away from zero, where Rust's formatter rounds it to even.
pub fn to_fixed(x: f64, f: usize) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.abs() >= 1e21 {
        return number_to_string(x);
    }
    let x = if x == 0.0 { 0.0 } else { x };
    let exact = format!("{:.*}", f + 40, x.abs());
    let tail = &exact[exact.len() - 40..];
    let tie = tail.starts_with('5') && tail[1..].bytes().all(|b| b == b'0');
    let s = if tie {
        let cut = &exact[..exact.len() - 40];
        bump_last_digit(cut.trim_end_matches('.'))
    } else {
        format!("{:.*}", f, x.abs())
    };
    if x < 0.0 {
        format!("-{s}")
    } else {
        s
    }
}

/// A decimal string plus one in its last digit, carrying ("0.99" gives "1.00").
fn bump_last_digit(s: &str) -> String {
    let mut b: Vec<u8> = s.bytes().collect();
    let mut i = b.len();
    loop {
        if i == 0 {
            b.insert(0, b'1');
            break;
        }
        i -= 1;
        match b[i] {
            b'.' => continue,
            b'9' => b[i] = b'0',
            d => {
                b[i] = d + 1;
                break;
            }
        }
    }
    String::from_utf8(b).unwrap_or_default()
}

/// `String(v)` for a read field, `undefined` written as JS writes it (a template literal's `${v}`).
pub fn template_string(v: Option<&Value>) -> String {
    v.map_or_else(|| "undefined".into(), value_to_string)
}

/// `Number(s)` of a string: JS's numeric literal grammar, whitespace trimmed, empty as 0.
pub fn string_to_number(s: &str) -> f64 {
    let t = trim(s);
    if t.is_empty() {
        return 0.0;
    }
    let radix = |p: &str, r: u32| {
        let d = &t[p.len()..];
        if d.is_empty() || !d.chars().all(|c| c.is_digit(r)) {
            return f64::NAN;
        }
        d.chars()
            .fold(0.0, |n, c| n * r as f64 + c.to_digit(r).unwrap_or(0) as f64)
    };
    let lower = t.to_ascii_lowercase();
    for (p, r) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if lower.starts_with(p) {
            return radix(p, r);
        }
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    if !t
        .bytes()
        .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-'))
    {
        return f64::NAN;
    }
    t.parse().unwrap_or(f64::NAN)
}

/// A value as a relational comparison reads it (`ToPrimitive`, hint number): a number, or a string where both sides
/// may compare as strings.
enum Prim {
    Num(f64),
    Str(String),
}

fn prim(v: Option<&Value>) -> Prim {
    match v {
        None => Prim::Num(f64::NAN),
        Some(Value::Null) => Prim::Num(0.0),
        Some(Value::Bool(b)) => Prim::Num(if *b { 1.0 } else { 0.0 }),
        Some(Value::Number(n)) => Prim::Num(n.as_f64().unwrap_or(f64::NAN)),
        Some(v) => Prim::Str(value_to_string(v)),
    }
}

/// `ToNumber(v)`, `undefined` read as `NaN`.
pub fn to_number(v: Option<&Value>) -> f64 {
    match prim(v) {
        Prim::Num(x) => x,
        Prim::Str(s) => string_to_number(&s),
    }
}

/// The abstract relational comparison `a < b`: `None` where either side reads as `NaN`.
fn less(a: Option<&Value>, b: Option<&Value>) -> Option<bool> {
    match (prim(a), prim(b)) {
        (Prim::Str(x), Prim::Str(y)) => Some(units(&x) < units(&y)),
        (x, y) => {
            let n = |p: Prim| match p {
                Prim::Num(x) => x,
                Prim::Str(s) => string_to_number(&s),
            };
            let (x, y) = (n(x), n(y));
            (!x.is_nan() && !y.is_nan()).then_some(x < y)
        }
    }
}

/// JS `a < b`.
pub fn lt(a: Option<&Value>, b: Option<&Value>) -> bool {
    less(a, b) == Some(true)
}
/// JS `a > b`.
pub fn gt(a: Option<&Value>, b: Option<&Value>) -> bool {
    less(b, a) == Some(true)
}
/// JS `a <= b`.
pub fn le(a: Option<&Value>, b: Option<&Value>) -> bool {
    less(b, a) == Some(false)
}
/// JS `a >= b`.
pub fn ge(a: Option<&Value>, b: Option<&Value>) -> bool {
    less(a, b) == Some(false)
}

/// `Math.max(a, b)`: `NaN` if either is.
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}
/// `Math.min(a, b)`: `NaN` if either is.
pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// `/^[0-9a-f]{16}$/.test(v)`: the value as a string, sixteen lower hex digits.
pub fn is_hex16(v: Option<&Value>) -> bool {
    let s = template_string(v);
    s.len() == 16 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Where a lone high surrogate stands in a Rust string: U+10FC00 plus its distance from U+D800. A JS string cut by code
/// units (`slice`) keeps the half of a pair it splits; a Rust `String` cannot hold that half, so it holds this char
/// instead. The wire's own chars from U+10FBFF up (`ESC` and the stand-ins' range) are written after `ESC` once
/// `law_form` has read them, so a stand-in and a real char never meet: the law's strings are in this form, and every
/// read of one as JS code units (`units`, `utf16_len`, `stringify`, `key_of`) gives the half or the real pair back.
const LONE_HIGH: u32 = 0x10_fc00;
const ESC: char = '\u{10fbff}';

fn reserved(c: char) -> bool {
    c >= ESC
}

/// A wire string as the law holds it: each char from U+10FBFF up written after `ESC`.
pub fn law_form(s: &str) -> std::borrow::Cow<'_, str> {
    if !s.chars().any(reserved) {
        return s.into();
    }
    let mut out = String::with_capacity(s.len() * 2);
    for c in s.chars() {
        if reserved(c) {
            out.push(ESC);
        }
        out.push(c);
    }
    out.into()
}

/// A wire value as the law holds it: every string and key in `law_form`.
pub fn law_value(v: &Value) -> Value {
    match v {
        Value::String(s) => Value::String(law_form(s).into_owned()),
        Value::Array(a) => Value::Array(a.iter().map(law_value).collect()),
        Value::Object(m) => Value::Object(
            m.iter()
                .map(|(k, x)| (law_form(k).into_owned(), law_value(x)))
                .collect(),
        ),
        _ => v.clone(),
    }
}

/// A law-form string's JS code units: UTF-16, an escaped char its pair, a bare stand-in its lone high surrogate.
pub fn units(s: &str) -> Vec<u16> {
    let mut out = Vec::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        let c = match chars.peek() {
            Some(&r) if c == ESC && reserved(r) => {
                chars.next();
                r
            }
            _ if c as u32 >= LONE_HIGH => {
                out.push(0xd800 + (c as u32 - LONE_HIGH) as u16);
                continue;
            }
            _ => c,
        };
        out.extend_from_slice(c.encode_utf16(&mut [0; 2]));
    }
    out
}

/// JS code units as a law-form string: a lone high surrogate becomes its stand-in. A lone low surrogate cannot come
/// from cutting a well-formed string, and reads as U+FFFD.
pub fn from_units(u: &[u16]) -> String {
    let mut out = String::with_capacity(u.len());
    for r in char::decode_utf16(u.iter().copied()) {
        match r {
            Ok(c) => {
                if reserved(c) {
                    out.push(ESC);
                }
                out.push(c);
            }
            Err(e) => out.push(match e.unpaired_surrogate() {
                h @ 0xd800..=0xdbff => {
                    char::from_u32(LONE_HIGH + u32::from(h - 0xd800)).unwrap_or('\u{fffd}')
                }
                _ => '\u{fffd}',
            }),
        }
    }
    out
}

/// `s.slice(0, n)`: the first `n` code units, a split pair's half kept.
pub fn slice_units(s: &str, n: usize) -> String {
    let u = units(s);
    from_units(&u[..n.min(u.len())])
}

/// A law-form string's JS `length`: its UTF-16 code units.
pub fn utf16_len(s: &str) -> usize {
    units(s).len()
}

/// `String(v)` for a JSON value.
pub fn value_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|e| {
                if e.is_null() {
                    String::new()
                } else {
                    value_to_string(e)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

fn quote(s: &str, out: &mut String) {
    out.push('"');
    for r in char::decode_utf16(units(s)) {
        match r {
            Ok('"') => out.push_str("\\\""),
            Ok('\\') => out.push_str("\\\\"),
            Ok('\u{8}') => out.push_str("\\b"),
            Ok('\u{c}') => out.push_str("\\f"),
            Ok('\n') => out.push_str("\\n"),
            Ok('\r') => out.push_str("\\r"),
            Ok('\t') => out.push_str("\\t"),
            Ok(c) if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            Ok(c) => {
                if reserved(c) {
                    out.push(ESC);
                }
                out.push(c);
            }
            Err(e) => out.push_str(&format!("\\u{:04x}", e.unpaired_surrogate())),
        }
    }
    out.push('"');
}

/// Whether a key is an array index, which a JS object lists first, ascending.
fn array_index(k: &str) -> Option<u32> {
    if k == "0" {
        return Some(0);
    }
    if k.starts_with('0') || k.is_empty() || !k.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    k.parse::<u32>().ok().filter(|&i| i != u32::MAX)
}

/// The keys of an object in the order a JS object holds them: array indices ascending, then the rest as written.
pub fn js_key_order(m: &Map<String, Value>) -> Vec<&String> {
    let mut idx: Vec<(&String, u32)> = m
        .keys()
        .filter_map(|k| array_index(k).map(|i| (k, i)))
        .collect();
    idx.sort_by_key(|&(_, i)| i);
    let mut keys: Vec<&String> = idx.into_iter().map(|(k, _)| k).collect();
    keys.extend(m.keys().filter(|k| array_index(k).is_none()));
    keys
}

fn write(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            let x = n.as_f64().unwrap_or(f64::NAN);
            out.push_str(&if x.is_finite() {
                number_to_string(x)
            } else {
                "null".into()
            });
        }
        Value::String(s) => quote(s, out),
        Value::Array(a) => {
            out.push('[');
            for (i, e) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(e, out);
            }
            out.push(']');
        }
        Value::Object(m) => {
            out.push('{');
            for (i, k) in js_key_order(m).into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                quote(k, out);
                out.push(':');
                write(&m[k], out);
            }
            out.push('}');
        }
    }
}

/// `JSON.stringify(v)`, in law form (a value off the wire reads back through `law_value`).
pub fn stringify(v: &Value) -> String {
    let mut out = String::new();
    write(v, &mut out);
    out
}

/// A number as a JSON value, a whole one written whole.
pub fn number(x: f64) -> Value {
    match index_of(x) {
        Some(i) if !(x == 0.0 && x.is_sign_negative()) => Value::from(i),
        _ => serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number),
    }
}

fn base36(mut n: u64) -> String {
    if n == 0 {
        return "0".into();
    }
    let mut d = Vec::new();
    while n > 0 {
        d.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize]);
        n /= 36;
    }
    d.reverse();
    String::from_utf8(d).unwrap_or_default()
}

/// `keyOf(kind, key)` (`src/net/realm/claimBook.js`): a 53-bit hash of the two, in base 36, over UTF-16 code units.
pub fn key_of(kind: &str, key: &str) -> String {
    let text = format!("{kind}\n{key}");
    let mut a: i32 = 0xdeadbeef_u32 as i32;
    let mut b: i32 = 0x41c6ce57;
    for ch in units(&text) {
        a = (a ^ ch as i32).wrapping_mul(2654435761_u32 as i32);
        b = (b ^ ch as i32).wrapping_mul(1597334677);
    }
    let ua = |x: i32| x as u32;
    a = (a ^ (ua(a) >> 16) as i32).wrapping_mul(2246822507_u32 as i32)
        ^ (b ^ (ua(b) >> 13) as i32).wrapping_mul(3266489909_u32 as i32);
    b = (b ^ (ua(b) >> 16) as i32).wrapping_mul(2246822507_u32 as i32)
        ^ (a ^ (ua(a) >> 13) as i32).wrapping_mul(3266489909_u32 as i32);
    base36(4_294_967_296 * (2_097_151 & b as i64) as u64 + ua(a) as u64)
}

/// Whether a char is one `String.prototype.trim` strips: JS WhiteSpace and LineTerminator.
pub fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// `s.trim()`.
pub fn trim(s: &str) -> &str {
    s.trim_matches(is_js_space)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_print_as_js() {
        assert_eq!(number_to_string(1e21), "1e+21");
        assert_eq!(number_to_string(1.5e-7), "1.5e-7");
        assert_eq!(number_to_string(123.456), "123.456");
        assert_eq!(number_to_string(-0.0), "0");
        assert_eq!(to_fixed(0.125, 2), "0.13");
        assert_eq!(to_fixed(-0.125, 2), "-0.13");
        assert_eq!(to_fixed(1.005, 2), "1.00");
        assert_eq!(to_fixed(9.875, 2), "9.88");
        assert_eq!(to_fixed(99.875, 2), "99.88");
        assert_eq!(to_fixed(0.5, 0), "1");
        assert_eq!(to_fixed(2f64.powi(50) + 0.25, 1), "1125899906842624.3");
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(0.49999999999999994), 0.0);
        assert_eq!(to_int32(4_294_967_297.0), 1);
    }
}
