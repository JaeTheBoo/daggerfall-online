//! JS value semantics the gambit port reads JSON with: `Number.isInteger`, a field read off an object, `typeof x ===
//! 'string'`, truthiness, a string's UTF-16 length, a JS object's key order, and Unity's `Mathf.RoundToInt`.

use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::Value;

/// The largest safe integer (`Number.MAX_SAFE_INTEGER`).
pub const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// A JSON number as the f64 JS holds, or None for anything else.
pub fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}

/// `Number.isInteger(x)`: the number when it is one.
pub fn int(v: Option<&Value>) -> Option<f64> {
    num(v).filter(|x| x.is_finite() && x.fract() == 0.0)
}

/// `Number.isInteger(x) && x >= lo && x <= hi`.
pub fn int_in(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    int(v).is_some_and(|x| x >= lo && x <= hi)
}

/// `Number.isSafeInteger(x)`.
pub fn safe_int(v: Option<&Value>) -> Option<f64> {
    int(v).filter(|x| x.abs() <= MAX_SAFE)
}

/// `Number.isFinite(x)`.
pub fn finite(v: Option<&Value>) -> bool {
    num(v).is_some_and(f64::is_finite)
}

/// `x.k` off a value: None where JS reads `undefined` (a missing key, or a value that is no object).
pub fn get<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    v.as_object().and_then(|o| o.get(k))
}

/// `typeof x === 'string'`: the string when it is one.
pub fn string(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

/// JS truthiness of a value (`undefined` is None).
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `x === 0 || x === 1`: the seat when it is one.
pub fn seat(v: Option<&Value>) -> Option<i64> {
    let x = num(v)?;
    if x == 0.0 {
        Some(0)
    } else if x == 1.0 {
        Some(1)
    } else {
        None
    }
}

/// A string's `.length` in UTF-16 code units.
pub fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// A number as JSON writes it: an integer as one, else the float.
pub fn number(x: f64) -> Value {
    if x.is_finite() && x.fract() == 0.0 && x.abs() <= MAX_SAFE {
        Value::from(x as i64)
    } else {
        serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
    }
}

/// `Mathf.RoundToInt` (`src/systems/mathf.js` `roundToInt`): a half to the even neighbour, else `Math.round`.
// shortcut: private copy of src/systems/mathf.js:roundToInt (owned by no arena module), dedupe at merge.
pub fn round_to_int(v: f64) -> f64 {
    let f = v.floor();
    let d = v - f;
    if d != 0.5 {
        // Math.round: the nearest, a tie up; v - floor(v) is exact
        return if d >= 0.5 { f + 1.0 } else { f };
    }
    if f % 2.0 == 0.0 {
        f
    } else {
        f + 1.0
    }
}

/// Whether a key is an array index, which a JS object lists first, ascending.
fn index_key(k: &str) -> Option<u32> {
    let n: u32 = k.parse().ok()?;
    (n != u32::MAX && n.to_string() == k).then_some(n)
}

/// A JS object's own keys in their order: index keys ascending, then the rest as first set.
pub type JsObj<T> = Vec<(String, T)>;

/// `o[k] = v` on a JS object: a key it holds keeps its place, a new one takes JS's.
pub fn js_set<T>(o: &mut JsObj<T>, k: String, v: T) {
    if let Some(slot) = o.iter_mut().find(|(x, _)| *x == k) {
        slot.1 = v;
        return;
    }
    match index_key(&k) {
        Some(n) => {
            let at = o.iter().position(|(x, _)| index_key(x).is_none_or(|m| m > n)).unwrap_or(o.len());
            o.insert(at, (k, v));
        }
        None => o.push((k, v)),
    }
}

/// `Object.fromEntries(entries)`.
pub fn from_entries<T>(entries: impl IntoIterator<Item = (String, T)>) -> JsObj<T> {
    let mut o = Vec::new();
    for (k, v) in entries {
        js_set(&mut o, k, v);
    }
    o
}

/// A JSON value as `JSON.parse` builds it, keeping each object's keys in JS's order (serde_json's map sorts them).
#[derive(Debug, Clone, PartialEq)]
pub enum OrderedJson {
    /// `null`.
    Null,
    /// A boolean.
    Bool(bool),
    /// A number.
    Num(f64),
    /// A string.
    Str(String),
    /// An array.
    Arr(Vec<OrderedJson>),
    /// An object, its keys in JS's order (a repeated key keeps its first place and its last value).
    Obj(JsObj<OrderedJson>),
}

impl OrderedJson {
    /// `x.k`, None for `undefined`.
    pub fn get(&self, k: &str) -> Option<&OrderedJson> {
        match self {
            OrderedJson::Obj(o) => o.iter().find(|(x, _)| x == k).map(|(_, v)| v),
            _ => None,
        }
    }
    /// `Number.isSafeInteger(x)`.
    pub fn safe_int(&self) -> Option<i64> {
        match self {
            OrderedJson::Num(x) if x.is_finite() && x.fract() == 0.0 && x.abs() <= MAX_SAFE => Some(*x as i64),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for OrderedJson {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = OrderedJson;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("JSON")
            }
            fn visit_unit<E>(self) -> Result<OrderedJson, E> {
                Ok(OrderedJson::Null)
            }
            fn visit_bool<E>(self, b: bool) -> Result<OrderedJson, E> {
                Ok(OrderedJson::Bool(b))
            }
            fn visit_i64<E>(self, x: i64) -> Result<OrderedJson, E> {
                Ok(OrderedJson::Num(x as f64))
            }
            fn visit_u64<E>(self, x: u64) -> Result<OrderedJson, E> {
                Ok(OrderedJson::Num(x as f64))
            }
            fn visit_f64<E>(self, x: f64) -> Result<OrderedJson, E> {
                Ok(OrderedJson::Num(x))
            }
            fn visit_str<E>(self, s: &str) -> Result<OrderedJson, E> {
                Ok(OrderedJson::Str(s.to_owned()))
            }
            fn visit_string<E>(self, s: String) -> Result<OrderedJson, E> {
                Ok(OrderedJson::Str(s))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<OrderedJson, A::Error> {
                let mut out = Vec::new();
                while let Some(x) = a.next_element()? {
                    out.push(x);
                }
                Ok(OrderedJson::Arr(out))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<OrderedJson, A::Error> {
                let mut out = Vec::new();
                while let Some((k, v)) = a.next_entry::<String, OrderedJson>()? {
                    js_set(&mut out, k, v);
                }
                Ok(OrderedJson::Obj(out))
            }
        }
        d.deserialize_any(V)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_as_unity_does() {
        assert_eq!(round_to_int(2.5), 2.0);
        assert_eq!(round_to_int(3.5), 4.0);
        assert_eq!(round_to_int(2.4999), 2.0);
        assert_eq!(round_to_int(-1.5), -2.0);
        assert_eq!(round_to_int(0.49999999999999994), 0.0);
    }

    #[test]
    fn keys_keep_js_order() {
        let o: OrderedJson = serde_json::from_str(r#"{"b":1,"2":2,"a":3,"1":4,"b":5}"#).unwrap();
        let OrderedJson::Obj(o) = o else { panic!() };
        let keys: Vec<_> = o.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["1", "2", "b", "a"]);
        assert_eq!(o[2].1, OrderedJson::Num(5.0));
    }
}
