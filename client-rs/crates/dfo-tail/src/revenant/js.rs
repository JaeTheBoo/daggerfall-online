//! The JavaScript value rules the revenant's JS reads its records by (`typeof`, `Number.isInteger`, `| 0`, `?.`),
//! its string hash and seeded streams, and the English form of its `t()` messages.

use serde_json::{Map, Value};

pub use crate::js::{js_len, num, round, safe_int, to_int32, to_uint32, Mulberry32};

/// `v?.[k]`: a field of an object, `None` for anything else or a missing key.
pub fn get<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> {
    v?.as_object()?.get(k)
}

/// `Number.isFinite(v)`: the number, where `v` is a finite number.
pub fn fin(v: Option<&Value>) -> Option<f64> {
    v?.as_f64().filter(|x| x.is_finite())
}

/// `Number.isInteger(v)`: the number, where `v` is an integral number.
pub fn int(v: Option<&Value>) -> Option<f64> {
    fin(v).filter(|x| x.trunc() == *x)
}

/// `typeof v === 'string'`: the string.
pub fn str_of(v: Option<&Value>) -> Option<&str> {
    v?.as_str()
}

/// A non-empty string (`isStr(v) && v`).
pub fn nonempty(v: Option<&Value>) -> Option<&str> {
    str_of(v).filter(|s| !s.is_empty())
}

/// `a === b` for two JSON values (numbers by value; a missing value is `undefined`, unequal to null).
pub fn strict_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(Value::Array(_)), _) | (Some(Value::Object(_)), _) => false,
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// JS truthiness.
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `v === true`.
pub fn is_true(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Bool(true)))
}

/// `v == null` (undefined or null).
pub fn nullish(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null))
}

/// `v && typeof v === 'object'` (an array counts, as in the JS).
pub fn is_obj(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Object(_)) | Some(Value::Array(_)))
}

/// `Number(v)` (ToNumber) for a JSON value; undefined is NaN.
pub fn to_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => str_to_number(s),
        Some(Value::Array(a)) => match a.as_slice() {
            [] => 0.0,
            [x] if !x.is_array() && !x.is_object() => match x {
                Value::Null => 0.0,
                Value::String(s) => str_to_number(s),
                Value::Bool(_) => f64::NAN,
                other => to_number(Some(other)),
            },
            _ => f64::NAN,
        },
        Some(Value::Object(_)) => f64::NAN,
    }
}

/// ToNumber of a string: trimmed, empty is 0, hex/binary/octal prefixes, `Infinity`, otherwise a decimal or NaN.
pub fn str_to_number(s: &str) -> f64 {
    let t = s.trim_matches(crate::decor::val::is_js_space);
    if t.is_empty() {
        return 0.0;
    }
    for (p, r) in [("0x", 16), ("0X", 16), ("0b", 2), ("0B", 2), ("0o", 8), ("0O", 8)] {
        if let Some(d) = t.strip_prefix(p) {
            return if !d.is_empty() && d.chars().all(|c| c.is_digit(r)) {
                d.chars().fold(0.0, |a, c| a * f64::from(r) + f64::from(c.to_digit(r).unwrap_or(0)))
            } else {
                f64::NAN
            };
        }
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    let ok = t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'));
    if !ok || t.contains("inf") || t.contains("nan") {
        return f64::NAN;
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// `v | 0`.
pub fn i32_of(v: Option<&Value>) -> i32 {
    to_int32(to_number(v))
}

/// The FNV-1a hash every revenant file keeps (`hashStr`), over the string's UTF-16 code units.
pub fn hash_str(s: &str) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for c in s.encode_utf16() {
        h ^= u32::from(c);
        h = h.wrapping_mul(0x01000193);
    }
    h
}

/// `idStream(id, salt)`: mulberry32 seeded with the hash of `${id}|${salt}`. Pass `"undefined"` or `"null"` for the
/// JS's missing id, as its template string writes it.
pub fn id_stream(id: &str, salt: &str) -> impl FnMut() -> f64 {
    let mut m = Mulberry32::new(hash_str(&format!("{id}|{salt}")));
    move || m.next_f64()
}

/// The text a JS template string makes of a value (`${v}`): undefined as `undefined`.
pub fn js_string(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => num_string(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => {
            a.iter().map(|x| if x.is_null() { String::new() } else { js_string(Some(x)) }).collect::<Vec<_>>().join(",")
        }
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// `String(x)` for a number as V8 prints it (integers plainly; others through Rust's shortest round trip, which agrees
/// for the values these rules print).
pub fn num_string(x: f64) -> String {
    if x.is_nan() {
        "NaN".into()
    } else if x.is_infinite() {
        if x > 0.0 { "Infinity" } else { "-Infinity" }.into()
    } else if x == 0.0 {
        "0".into()
    } else if x.trunc() == x && x.abs() < 1e21 {
        format!("{x:.0}")
    } else {
        let s = format!("{x}");
        s
    }
}

/// `pick(list, rolls)`: `list[min(len - 1, floor(rolls() * len))]`.
pub fn pick<'a, T>(list: &'a [T], rolls: &mut dyn FnMut() -> f64) -> &'a T {
    let n = list.len();
    let i = ((rolls() * n as f64).floor().max(0.0) as usize).min(n - 1);
    &list[i]
}

/// The index `floor(x * len)` capped at the last, as every revenant pick takes it.
pub fn pick_index(x: f64, len: usize) -> usize {
    ((x * len as f64).floor().max(0.0) as usize).min(len.saturating_sub(1))
}

/// A JSON object from key-value pairs, in that order.
pub fn obj(pairs: Vec<(&str, Value)>) -> Value {
    let mut m = Map::new();
    for (k, v) in pairs {
        m.insert(k.to_string(), v);
    }
    Value::Object(m)
}

/// The first `n` UTF-16 units of `s` (`s.slice(0, n)`), never splitting a pair badly: a lone surrogate is kept as
/// U+FFFD, which no record these rules cut carries.
pub fn slice_units(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
}

/// `s.charAt(0).toUpperCase() + s.slice(1)` for the ASCII and Latin text these rules capitalise.
pub fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// `s.charAt(0).toLowerCase() + s.slice(1)`.
pub fn low_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// A message argument for [`t`].
#[derive(Clone, Debug)]
pub enum Arg {
    /// Printed as it stands.
    S(String),
    /// A number: printed as JS prints it, and the count a plural reads.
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
    fn from(x: f64) -> Self {
        Arg::N(x)
    }
}
impl From<i64> for Arg {
    fn from(x: i64) -> Self {
        Arg::N(x as f64)
    }
}

impl Arg {
    fn text(&self) -> String {
        match self {
            Arg::S(s) => s.clone(),
            Arg::N(x) => num_string(*x),
        }
    }
    fn number(&self) -> f64 {
        match self {
            Arg::S(s) => str_to_number(s),
            Arg::N(x) => *x,
        }
    }
}

/// `t(key, en, args)` as English reads it (`textManager.js` formatMessage): `{arg}` and
/// `{arg, plural, one {..} other {..}}` (with `#` the count), English's plural rule (one for exactly 1). A missing
/// argument is left as `{arg}`.
pub fn t(en: &str, args: &[(&str, Arg)]) -> String {
    let chars: Vec<char> = en.chars().collect();
    let mut i = 0;
    format_nodes(&chars, &mut i, args, None, false)
}

fn arg_of<'a>(args: &'a [(&str, Arg)], k: &str) -> Option<&'a Arg> {
    args.iter().find(|(n, _)| *n == k).map(|(_, a)| a)
}

fn format_nodes(c: &[char], i: &mut usize, args: &[(&str, Arg)], pound: Option<&str>, inner: bool) -> String {
    let mut out = String::new();
    while *i < c.len() {
        let ch = c[*i];
        if ch == '}' && inner {
            return out;
        }
        if ch == '#' && pound.is_some() {
            out.push_str(pound.unwrap_or("#"));
            *i += 1;
            continue;
        }
        if ch != '{' {
            out.push(ch);
            *i += 1;
            continue;
        }
        // an argument
        *i += 1;
        let start = *i;
        while *i < c.len() && c[*i] != '}' && c[*i] != ',' {
            *i += 1;
        }
        let name: String =
            c[start..*i].iter().collect::<String>().trim_matches(crate::decor::val::is_js_space).to_string();
        if *i < c.len() && c[*i] == '}' {
            *i += 1;
            match arg_of(args, &name) {
                Some(a) => out.push_str(&a.text()),
                None => {
                    out.push('{');
                    out.push_str(&name);
                    out.push('}');
                }
            }
            continue;
        }
        // `, plural, ` options
        *i += 1;
        let ts = *i;
        while *i < c.len() && c[*i] != ',' {
            *i += 1;
        }
        let _kind: String = c[ts..*i].iter().collect();
        *i += 1;
        let n = arg_of(args, &name).map_or(f64::NAN, Arg::number);
        let shown = num_string(n);
        let mut chosen: Option<String> = None;
        let mut other: Option<String> = None;
        loop {
            while *i < c.len() && crate::decor::val::is_js_space(c[*i]) {
                *i += 1;
            }
            if *i >= c.len() || c[*i] == '}' {
                *i += 1;
                break;
            }
            let ks = *i;
            while *i < c.len() && c[*i] != '{' && !crate::decor::val::is_js_space(c[*i]) {
                *i += 1;
            }
            let key: String = c[ks..*i].iter().collect();
            while *i < c.len() && c[*i] != '{' {
                *i += 1;
            }
            *i += 1;
            let body = format_nodes(c, i, args, Some(&shown), true);
            *i += 1;
            let cat = if n == 1.0 { "one" } else { "other" };
            if key == format!("={shown}") || (chosen.is_none() && key == cat) {
                chosen = Some(body.clone());
            }
            if key == "other" {
                other = Some(body);
            }
        }
        out.push_str(&chosen.or(other).unwrap_or_default());
    }
    out
}

/// A list of JSON values from strings.
pub fn str_list<S: AsRef<str>>(xs: &[S]) -> Value {
    Value::Array(xs.iter().map(|s| Value::String(s.as_ref().to_string())).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plural_and_args() {
        let s = t("back in about {h, plural, one {# real hour} other {# real hours}}", &[("h", Arg::N(1.0))]);
        assert_eq!(s, "back in about 1 real hour");
        let s = t("{k, plural, one {a piece of gear} other {# pieces of gear}}", &[("k", Arg::N(3.0))]);
        assert_eq!(s, "3 pieces of gear");
        assert_eq!(t("{a} and {b}", &[("a", "x".into())]), "x and {b}");
    }
}
