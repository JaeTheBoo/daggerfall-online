//! The JS a route's body is built with, over [`J`] (a value, or `undefined` as None): truthiness, `??` and `||`,
//! member reads, `===`, object and array spread, `String(x)` and `encodeURIComponent`. The generated route builders
//! (`account_routes`) are written in these, one JS expression for one call here, so a body comes out as the JS's
//! `JSON.stringify` writes it. An expression the JS throws on is [`Thrown`].

use indexmap::IndexMap;
use serde_json::{Map, Value};

/// A JS value: None is `undefined`.
pub type J = Option<Value>;

/// The JS threw a TypeError building the request (a member of null, a spread of a number).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Thrown;

/// An object literal under construction: its keys in insertion order, `undefined` values kept until it is written.
#[derive(Debug, Default)]
pub struct Obj(IndexMap<String, J>);

impl Obj {
    /// `{}`.
    pub fn new() -> Self {
        Self::default()
    }
    /// `key: value` (a key set again keeps its first place, as JS's does).
    pub fn put(&mut self, key: &str, value: J) {
        self.0.insert(key.to_string(), value);
    }
    /// `...src`: an object's own keys, a string's or an array's indexes; anything else adds nothing.
    pub fn spread(&mut self, src: &J) {
        match src {
            Some(Value::Object(m)) => {
                for (k, v) in m {
                    self.put(k, Some(v.clone()));
                }
            }
            Some(Value::Array(a)) => {
                for (i, v) in a.iter().enumerate() {
                    self.put(&i.to_string(), Some(v.clone()));
                }
            }
            Some(Value::String(s)) => {
                for (i, u) in s.encode_utf16().enumerate() {
                    self.put(
                        &i.to_string(),
                        Some(Value::String(String::from_utf16_lossy(&[u]))),
                    );
                }
            }
            _ => {}
        }
    }
    /// The object as JSON holds it: `undefined` values dropped, and the integer keys first, ascending, as JS orders
    /// an object's own keys.
    pub fn done(self) -> J {
        let mut ints: Vec<(u32, String, Value)> = Vec::new();
        let mut rest = Map::new();
        for (k, v) in self.0 {
            let Some(v) = v else { continue };
            match index_key(&k) {
                Some(i) => ints.push((i, k, v)),
                None => {
                    rest.insert(k, v);
                }
            }
        }
        ints.sort_by_key(|(i, _, _)| *i);
        let mut out = Map::new();
        for (_, k, v) in ints {
            out.insert(k, v);
        }
        out.extend(rest);
        Some(Value::Object(out))
    }
}

/// A canonical array index (`"0"`, `"17"`, never `"07"`), which JS orders before every other key.
fn index_key(k: &str) -> Option<u32> {
    let n: u32 = k.parse().ok()?;
    (n < u32::MAX && n.to_string() == k).then_some(n)
}

/// A value of an argument.
pub fn arg(v: &Value) -> J {
    Some(v.clone())
}

/// A literal.
pub fn lit(v: Value) -> J {
    Some(v)
}

/// A request's body: the value when it is truthy (`body ? JSON.stringify(body) : undefined`).
pub fn body_of(v: J) -> Option<Value> {
    if truthy(&v) {
        v
    } else {
        None
    }
}

/// `realmSaves.js` headerJson: JSON with every UTF-16 unit past U+007E written as its `\uXXXX` escape, so a header
/// carries ASCII alone.
pub fn header_json(v: &J) -> String {
    let text = match v {
        None => return "undefined".into(),
        Some(x) => crate::js::stringify(x),
    };
    let mut out = String::with_capacity(text.len());
    for u in text.encode_utf16() {
        if u >= 0x7f {
            out.push_str(&format!("\\u{u:04x}"));
        } else {
            out.push(char::from(u as u8));
        }
    }
    out
}

/// JS truthiness.
pub fn truthy(v: &J) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `x == null`.
pub fn nullish(v: &J) -> bool {
    matches!(v, None | Some(Value::Null))
}

/// `a ?? b`.
pub fn coalesce(a: J, b: J) -> J {
    if nullish(&a) {
        b
    } else {
        a
    }
}

/// `a || b`.
pub fn or(a: J, b: J) -> J {
    if truthy(&a) {
        a
    } else {
        b
    }
}

/// A boolean.
pub fn bool_of(b: bool) -> J {
    Some(Value::Bool(b))
}

/// `o.k`: throws on null and undefined; an array's or a string's `length`, an object's own key, else undefined.
pub fn member(o: &J, k: &str) -> Result<J, Thrown> {
    match o {
        None | Some(Value::Null) => Err(Thrown),
        Some(v) => Ok(opt_member(&Some(v.clone()), k)),
    }
}

/// `o?.k`.
pub fn opt_member(o: &J, k: &str) -> J {
    match o {
        Some(Value::Object(m)) => m.get(k).cloned(),
        Some(Value::Array(a)) if k == "length" => Some(Value::from(a.len())),
        Some(Value::Array(a)) => index_key(k).and_then(|i| a.get(i as usize).cloned()),
        Some(Value::String(s)) if k == "length" => Some(Value::from(s.encode_utf16().count())),
        _ => None,
    }
}

/// `a === b` (two objects or arrays are never the same one here).
pub fn strict_eq(a: &J, b: &J) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(x @ (Value::Null | Value::Bool(_) | Value::String(_))), Some(y)) => x == y,
        _ => false,
    }
}

/// `Number(x)`.
pub fn to_number(v: &J) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Array(a)) if a.is_empty() => 0.0,
        Some(Value::Array(a)) if a.len() == 1 => to_number(&Some(a[0].clone())),
        Some(Value::Array(_) | Value::Object(_)) => f64::NAN,
        Some(x) => crate::js::number(Some(x)),
    }
}

/// `a > n`.
pub fn gt(a: &J, n: f64) -> bool {
    to_number(a) > n
}

/// `Number.isSafeInteger(x)`.
pub fn is_safe_integer(v: &J) -> bool {
    crate::js::is_safe_integer(v.as_ref())
}

/// `Array.isArray(x)`.
pub fn is_array(v: &J) -> bool {
    matches!(v, Some(Value::Array(_)))
}

/// `typeof x === t`.
pub fn type_is(v: &J, t: &str) -> bool {
    let of = match v {
        None => "undefined",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
        Some(_) => "object",
    };
    of == t
}

/// `[...x]`: an array's items, a string's code points; anything else throws.
pub fn spread_arr(v: &J) -> Result<Vec<Value>, Thrown> {
    match v {
        Some(Value::Array(a)) => Ok(a.clone()),
        Some(Value::String(s)) => Ok(s.chars().map(|c| Value::String(c.to_string())).collect()),
        _ => Err(Thrown),
    }
}

/// An array literal.
pub fn arr(items: Vec<Value>) -> J {
    Some(Value::Array(items))
}

/// `String(x)`.
pub fn js_string(v: &J) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                x => js_string(&Some(x.clone())),
            })
            .collect::<Vec<_>>()
            .join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
        Some(x) => crate::js::stringify(x),
    }
}

/// `encodeURIComponent(String(x))`; a lone surrogate (which the JS throws on) cannot reach a Rust string.
pub fn encode_uri_component(v: &J) -> String {
    let mut out = String::new();
    for b in js_string(v).bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_object_writes_as_json_stringify_does() {
        let mut o = Obj::new();
        o.put("days", lit(json!(3)));
        o.put("gone", None);
        o.spread(&lit(json!("ab")));
        o.put("days", lit(json!(4)));
        assert_eq!(o.done(), lit(json!({"0": "a", "1": "b", "days": 4})));
        assert!(!truthy(&lit(json!(""))) && truthy(&lit(json!([]))) && !truthy(&None));
        assert_eq!(coalesce(lit(json!(0)), lit(json!(1))), lit(json!(0)));
        assert_eq!(or(lit(json!(0)), lit(json!(1))), lit(json!(1)));
        assert_eq!(member(&lit(Value::Null), "x"), Err(Thrown));
        assert_eq!(encode_uri_component(&lit(json!("a b/é"))), "a%20b%2F%C3%A9");
        assert_eq!(js_string(&lit(json!(1.5))), "1.5");
    }
}
