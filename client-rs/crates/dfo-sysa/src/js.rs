//! The crate's one shared-helpers file: JavaScript's number and string rules where Rust's differ. The math itself
//! (sin, cos, hypot, pow) comes from `dfo_motor::jsmath`, the V8 port, so results match bit for bit.

pub use dfo_motor::jsmath;

/// `Math.round`: halves go up (toward +infinity); a negative input that rounds to zero gives -0, as in the JS.
pub fn round(x: f64) -> f64 {
    let f = x.floor();
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    if r == 0.0 && x.is_sign_negative() {
        -0.0
    } else {
        r
    }
}

/// ECMAScript ToInt32: what `x | 0` reads.
pub fn to_int32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    let m = x.trunc().rem_euclid(4_294_967_296.0);
    (if m >= 2_147_483_648.0 { m - 4_294_967_296.0 } else { m }) as i32
}

/// ECMAScript ToUint32: what `x >>> 0` reads.
pub fn to_uint32(x: f64) -> u32 {
    if !x.is_finite() {
        return 0;
    }
    x.trunc().rem_euclid(4_294_967_296.0) as u32
}

/// `Number.isInteger`.
pub fn is_integer(x: f64) -> bool {
    x.is_finite() && x.trunc() == x
}

/// `Number.isSafeInteger`.
pub fn is_safe_integer(x: f64) -> bool {
    is_integer(x) && x.abs() <= 9_007_199_254_740_991.0
}

/// `String(n)`: whole numbers without a point, others in Rust's shortest digits (the same as JavaScript's), with
/// JavaScript's exponent form at 1e21 and up or below 1e-6.
pub fn num_str(x: f64) -> String {
    if x.is_nan() {
        "NaN".into()
    } else if x.is_infinite() {
        if x > 0.0 { "Infinity" } else { "-Infinity" }.into()
    } else if x != 0.0 && (x.abs() >= 1e21 || x.abs() < 1e-6) {
        format!("{x:e}").replace("e", if x.abs() >= 1.0 { "e+" } else { "e" })
    } else if x.trunc() == x {
        format!("{}", x as i128)
    } else {
        format!("{x}")
    }
}

/// `Math.max(lo, Math.min(hi, x))` with JavaScript's NaN rule: a NaN anywhere gives NaN.
pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    jsmath::max(lo, jsmath::min(hi, x))
}

/// JavaScript's `String.prototype.trim` whitespace (Rust's `trim` also takes U+0085, which JS keeps).
pub fn trim(s: &str) -> &str {
    s.trim_matches(|c: char| c != '\u{85}' && c.is_whitespace() || c == '\u{feff}')
}

/// A string's length in UTF-16 units, as `s.length` counts it.
pub fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `s.slice(0, n)` in UTF-16 units; a cut through a surrogate pair keeps the lone half as U+FFFD.
pub fn js_slice(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
}

/// `Number(s)` for a string: JS whitespace trimmed, empty is 0, decimal with sign and exponent, `Infinity`, and the
/// `0x`/`0o`/`0b` forms; anything else is NaN.
pub fn number(s: &str) -> f64 {
    let t = trim(s);
    if t.is_empty() {
        return 0.0;
    }
    for (p, radix) in [("0x", 16), ("0X", 16), ("0o", 8), ("0O", 8), ("0b", 2), ("0B", 2)] {
        if let Some(d) = t.strip_prefix(p) {
            if d.is_empty() || !d.chars().all(|c| c.is_digit(radix)) {
                return f64::NAN;
            }
            return d.chars().fold(0.0, |n, c| n * f64::from(radix) + f64::from(c.to_digit(radix).unwrap_or(0)));
        }
    }
    let body = t.strip_prefix(['+', '-']).unwrap_or(t);
    let sign = if t.starts_with('-') { -1.0 } else { 1.0 };
    if body == "Infinity" {
        return sign * f64::INFINITY;
    }
    // Rust's parser also takes "inf", "nan" and "infinity"; JS takes only digits, a point and an exponent.
    if !body.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-')) {
        return f64::NAN;
    }
    t.parse().unwrap_or(f64::NAN)
}

/// JS truthiness of a JSON value (`if (v)`).
pub fn truthy(v: &serde_json::Value) -> bool {
    use serde_json::Value;
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `String(v)` for a JSON value: a template literal's `${v}`.
pub fn js_string(v: &serde_json::Value) -> String {
    use serde_json::Value;
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => {
            a.iter().map(|x| if x.is_null() { String::new() } else { js_string(x) }).collect::<Vec<_>>().join(",")
        }
        Value::Object(_) => "[object Object]".into(),
    }
}

/// `JSON.stringify(v)` as V8 writes it: numbers as JS prints them (NaN and the infinities as `null`), keys in order.
pub fn js_stringify(v: &serde_json::Value) -> String {
    use serde_json::Value;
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
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, x)| format!("{}:{}", Value::String(k.clone()), js_stringify(x)))
                .collect::<Vec<_>>()
                .join(",")
        ),
        other => other.to_string(),
    }
}

// Part a helpers

/// A JSON value as a JS number when it is one (`typeof v === 'number'`), else None.
pub fn as_num(v: Option<&serde_json::Value>) -> Option<f64> {
    v.and_then(serde_json::Value::as_f64)
}

/// `Number.isSafeInteger(v)` for a JSON value.
pub fn safe_int(v: Option<&serde_json::Value>) -> Option<f64> {
    as_num(v).filter(|x| is_safe_integer(*x))
}

/// `Number.isInteger(v)` for a JSON value.
pub fn int_of(v: Option<&serde_json::Value>) -> Option<f64> {
    as_num(v).filter(|x| is_integer(*x))
}

/// `Number.isFinite(v)` for a JSON value.
pub fn finite(v: Option<&serde_json::Value>) -> Option<f64> {
    as_num(v).filter(|x| x.is_finite())
}

/// `v === true` for a JSON value.
pub fn is_true(v: Option<&serde_json::Value>) -> bool {
    matches!(v, Some(serde_json::Value::Bool(true)))
}

/// `Number(v)` for a JSON value (`undefined` reads NaN, `null` 0).
pub fn to_number(v: Option<&serde_json::Value>) -> f64 {
    use serde_json::Value;
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => number(s),
        Some(Value::Array(a)) if a.is_empty() => 0.0,
        Some(Value::Array(a)) if a.len() == 1 => to_number(a.first()),
        Some(_) => f64::NAN,
    }
}

/// A JS number as JSON: whole numbers as integers, -0 kept (the fixtures tag it); NaN and the infinities as null.
pub fn jnum(x: f64) -> serde_json::Value {
    if x.is_finite() {
        if is_safe_integer(x) && !(x == 0.0 && x.is_sign_negative()) {
            serde_json::Value::from(x as i64)
        } else {
            serde_json::Value::from(x)
        }
    } else {
        serde_json::Value::Null
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_number_rules() {
        assert!(round(-0.4).is_sign_negative());
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(to_int32(4_294_967_297.0), 1);
        assert_eq!(num_str(-0.0), "0");
        assert_eq!(num_str(1e21), "1e+21");
        assert_eq!(num_str(-1.5e-7), "-1.5e-7");
        assert_eq!(num_str(0.000001), "0.000001");
        assert!(clamp(f64::NAN, 0.0, 1.0).is_nan());
        assert_eq!(trim(" a\u{feff}"), "a");
        assert_eq!(js_len("a😀"), 3);
        assert_eq!(js_slice("a😀", 2), "a\u{fffd}");
        assert_eq!(number(" 0x1f "), 31.0);
        assert!(number("inf").is_nan());
        assert_eq!(number("-2e1"), -20.0);
        assert!(number("1.").eq(&1.0));
    }
}

// Part b helpers

/// mulberry32, the seeded draw the JS keeps in several homes (`bloodArt.js` `mulberry32`): numbers in [0, 1).
pub fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

// Part c helpers

pub use dfo_society::guild_words::Arg;

/// `t(key, en, args)` in English: the port's own string, formatted as the text core formats it (ICU plurals,
/// `{n, number}`). The English pattern is the answer while no locale table is loaded, as in the conformance run.
pub fn t(en: &str, args: &[(&str, Arg)]) -> String {
    dfo_society::guild_words::format_message(en, args)
}

/// The mulberry32 draw `seededRng(seed)` makes (systems/wind/wind.js): one call, one draw in [0, 1).
pub struct SeededRng(u32);

impl SeededRng {
    /// `seededRng(seed)`; the seed read as `seed >>> 0`.
    pub fn new(seed: u32) -> Self {
        SeededRng(seed)
    }

    /// The next draw.
    pub fn next_f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// `blockHash.js` `hash32`: FNV-1a over 32-bit words, each step mixed.
pub fn hash32(ns: &[u32]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &n in ns {
        h ^= n;
        h = h.wrapping_mul(0x0100_0193);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 12;
    }
    h
}

/// `n.toLocaleString('en-US')` for a finite number: thousands grouped, at most three decimals (halves away from zero).
pub fn locale_en(n: f64) -> String {
    if !n.is_finite() {
        return num_str(n);
    }
    let scaled = (n.abs() * 1000.0).round() / 1000.0;
    let whole = scaled.trunc();
    let frac = format!("{:.3}", scaled - whole);
    let frac = frac.trim_start_matches('0').trim_end_matches('0').trim_end_matches('.');
    let digits = format!("{}", whole as u128);
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    let sign = if n < 0.0 && (whole > 0.0 || !frac.is_empty()) { "-" } else { "" };
    format!("{sign}{out}{frac}")
}

/// `Math.imul(a, b)`.
pub fn imul(a: i32, b: i32) -> i32 {
    a.wrapping_mul(b)
}

/// `Math.pow` and `**` as V8 answers them (fdlibm's e_pow, dfo-motor's port).
pub fn pow(x: f64, y: f64) -> f64 {
    dfo_motor::camera::pow(x, y)
}

#[cfg(test)]
mod part_b_tests {
    use super::*;

    #[test]
    fn part_b_helpers() {
        assert_eq!(locale_en(12000.0), "12,000");
        assert_eq!(locale_en(-1234567.5), "-1,234,567.5");
        assert_eq!(locale_en(0.0), "0");
        let mut r = mulberry32(1);
        assert!((0.0..1.0).contains(&r()));
        assert_eq!(hash32(&[]), 0x811c_9dc5);
    }
}

/// `x?.[k]` as JSON: the field, or None where `x` is no object or has no `k`.
pub fn field<'a>(x: Option<&'a serde_json::Value>, k: &str) -> Option<&'a serde_json::Value> {
    x.and_then(|o| o.get(k))
}

/// `a ?? b`: a field that is missing or null is None.
pub fn nn(v: Option<&serde_json::Value>) -> Option<&serde_json::Value> {
    v.filter(|x| !x.is_null())
}

/// An object's own keys in JavaScript's order: the array-index keys first, ascending, then the rest as inserted.
pub fn js_keys(m: &serde_json::Map<String, serde_json::Value>) -> Vec<String> {
    let index = |k: &str| -> Option<u32> {
        let ok = !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) && (k == "0" || !k.starts_with('0'));
        ok.then(|| k.parse::<u64>().ok()).flatten().filter(|&n| n < 4_294_967_295).map(|n| n as u32)
    };
    let mut ints: Vec<(u32, String)> = m.keys().filter_map(|k| index(k).map(|n| (n, k.clone()))).collect();
    ints.sort();
    let mut out: Vec<String> = ints.into_iter().map(|(_, k)| k).collect();
    out.extend(m.keys().filter(|k| index(k).is_none()).cloned());
    out
}
