//! A save's value read the way the JS reads it. A save the JS opens must open here too, whatever a field holds:
//! `null`, a boolean, a numeric string, an array where a number was meant. Each field keeps the JS value, and the
//! rules ask it the question the JS asks (`??`, arithmetic, truthiness, `===`, an index).

use crate::js::{number_to_string, string_to_number};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

/// A JS value in a field that normally holds a number.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum JsNum {
    /// Absent (`undefined`).
    #[default]
    Undefined,
    /// `null`.
    Null,
    /// A number.
    Num(f64),
    /// A boolean.
    Bool(bool),
    /// A string.
    Str(String),
    /// An array or an object, as the save holds it (ToNumber: `[]` is 0, `[5]` is 5, `{}` is NaN).
    Obj(Value),
}

impl JsNum {
    /// `x == null`.
    pub fn nullish(&self) -> bool {
        matches!(self, JsNum::Undefined | JsNum::Null)
    }

    /// `Number(x)`, what JS arithmetic reads (`+` with a string aside): undefined NaN, null 0, a boolean 0 or 1.
    pub fn num(&self) -> f64 {
        match self {
            JsNum::Undefined => f64::NAN,
            JsNum::Null => 0.0,
            JsNum::Num(n) => *n,
            JsNum::Bool(b) => f64::from(u8::from(*b)),
            JsNum::Str(s) => string_to_number(s),
            JsNum::Obj(v) => string_to_number(&value_to_js_string(v)),
        }
    }

    /// `x ?? fallback` read as a number: `None` for undefined or null, else `Number(x)`.
    pub fn opt(&self) -> Option<f64> {
        if self.nullish() {
            None
        } else {
            Some(self.num())
        }
    }

    /// `x ?? d` read as a number.
    pub fn or(&self, d: f64) -> f64 {
        self.opt().unwrap_or(d)
    }

    /// `x || d` read as a number: every falsy value (0, NaN, '', false, null, undefined) takes `d`.
    pub fn or_falsy(&self, d: f64) -> f64 {
        if self.truthy() {
            self.num()
        } else {
            d
        }
    }

    /// `!!x`.
    pub fn truthy(&self) -> bool {
        match self {
            JsNum::Undefined | JsNum::Null => false,
            JsNum::Num(n) => *n != 0.0 && !n.is_nan(),
            JsNum::Bool(b) => *b,
            JsNum::Str(s) => !s.is_empty(),
            JsNum::Obj(..) => true,
        }
    }

    /// The number when `typeof x === 'number'`.
    pub fn number(&self) -> Option<f64> {
        match self {
            JsNum::Num(n) => Some(*n),
            _ => None,
        }
    }

    /// `x === n` for a number `n`.
    pub fn is(&self, n: f64) -> bool {
        self.number() == Some(n)
    }

    /// `x === y`.
    pub fn strict_eq(&self, y: &JsNum) -> bool {
        match (self, y) {
            (JsNum::Num(a), JsNum::Num(b)) => a == b,
            (JsNum::Obj(..), _) | (_, JsNum::Obj(..)) => false,
            _ => self == y,
        }
    }

    /// `x` as the text table's `{x, number}` prints it: grouped and to three decimals where `Number(x)` is
    /// finite, else `String(x)`.
    pub fn number_arg(&self) -> String {
        let n = self.num();
        if n.is_finite() {
            crate::js::intl_number(n)
        } else {
            self.to_js_string()
        }
    }

    /// `String(x)`, as a template literal prints it.
    pub fn to_js_string(&self) -> String {
        match self {
            JsNum::Undefined => "undefined".into(),
            JsNum::Null => "null".into(),
            JsNum::Num(n) => number_to_string(*n),
            JsNum::Bool(b) => b.to_string(),
            JsNum::Str(s) => s.clone(),
            JsNum::Obj(v) => value_to_js_string(v),
        }
    }

    /// The array index `list[x]` reads: a whole number 0..2^32-1, or a string that prints as one. `None` for any
    /// other key, which no array holds (it reads undefined).
    pub fn as_index(&self) -> Option<usize> {
        let key = match self {
            JsNum::Num(n) => number_to_string(*n),
            JsNum::Str(s) => s.clone(),
            _ => return None,
        };
        let v: u32 = key.parse().ok()?;
        (v != u32::MAX && v.to_string() == key).then_some(v as usize)
    }

    /// Reads a JSON value.
    pub fn from_value(v: &Value) -> JsNum {
        match v {
            Value::Null => JsNum::Null,
            Value::Bool(b) => JsNum::Bool(*b),
            Value::Number(n) => JsNum::Num(n.as_f64().unwrap_or(f64::NAN)),
            Value::String(s) => JsNum::Str(s.clone()),
            Value::Array(_) | Value::Object(_) => JsNum::Obj(v.clone()),
        }
    }
}

impl From<f64> for JsNum {
    fn from(n: f64) -> JsNum {
        JsNum::Num(n)
    }
}

impl<'de> Deserialize<'de> for JsNum {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(JsNum::from_value(&Value::deserialize(d)?))
    }
}

impl Serialize for JsNum {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            JsNum::Undefined | JsNum::Null => s.serialize_none(),
            JsNum::Num(n) => s.serialize_f64(*n),
            JsNum::Bool(b) => s.serialize_bool(*b),
            JsNum::Str(t) => s.serialize_str(t),
            JsNum::Obj(v) => v.serialize(s),
        }
    }
}

/// `String(v)` for a JSON value: arrays join with commas (null as empty), objects are `[object Object]`.
pub fn value_to_js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if x.is_null() {
                    String::new()
                } else {
                    value_to_js_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// An array's entries; `None` for anything else.
pub fn list_of(v: &Value) -> Option<Vec<JsNum>> {
    v.as_array()
        .map(|a| a.iter().map(JsNum::from_value).collect())
}

/// `deserialize_with` for a flag the JS reads by truthiness: any value, `!!x`.
pub fn truthy<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(JsNum::from_value(&Value::deserialize(d)?).truthy())
}

/// `deserialize_with` for a flag the JS tests with `=== true`.
pub fn strict_true<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(Value::deserialize(d)? == Value::Bool(true))
}

/// `deserialize_with` for a field the JS compares with `===` to string constants: a string, else `None` (no
/// constant can equal it).
pub fn string<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::String(s) => Some(s),
        _ => None,
    })
}

/// `deserialize_with` for an object the JS reads with `?.`: an object's fields (each lenient), `None` for null,
/// undefined or a falsy primitive. A truthy primitive or an array has no such fields, so it reads as an empty
/// object.
pub fn object<'de, D: Deserializer<'de>, T: Default + serde::de::DeserializeOwned>(
    d: D,
) -> Result<Option<T>, D::Error> {
    let v = Value::deserialize(d)?;
    Ok(match &v {
        Value::Object(_) => serde_json::from_value(v).ok(),
        _ if JsNum::from_value(&v).truthy() => Some(T::default()),
        _ => None,
    })
}

/// `deserialize_with` for a list the JS walks with `for of` or `includes`: an array's entries, `None` for
/// anything else (where those throw).
pub fn num_list<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<JsNum>>, D::Error> {
    Ok(list_of(&Value::deserialize(d)?))
}

/// `deserialize_with` for a list the JS reads by `.length` and `x?.[i]`: an array's entries, `None` for null or
/// undefined. Anything else reads as an empty list: its `.length` is undefined, so no loop runs over it, and
/// `x?.[i]` finds nothing.
pub fn loose_list<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<JsNum>>, D::Error> {
    let v = Value::deserialize(d)?;
    Ok(if v.is_null() {
        None
    } else {
        Some(list_of(&v).unwrap_or_default())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_values_as_js() {
        let v = |x: Value| JsNum::from_value(&x);
        assert_eq!(v(json!(null)).num(), 0.0);
        assert!(v(json!(null)).opt().is_none());
        assert!(JsNum::Undefined.num().is_nan());
        assert_eq!(v(json!(true)).num(), 1.0);
        assert_eq!(v(json!("12")).num(), 12.0);
        assert_eq!(v(json!([])).num(), 0.0);
        assert_eq!(v(json!([7])).num(), 7.0);
        assert!(v(json!([1, 2])).num().is_nan());
        assert!(v(json!({})).num().is_nan());
        assert_eq!(v(json!("3")).as_index(), Some(3));
        assert_eq!(v(json!("03")).as_index(), None);
        assert_eq!(v(json!(3.0)).as_index(), Some(3));
        assert_eq!(v(json!(-1)).as_index(), None);
        assert_eq!(v(json!(2.5)).as_index(), None);
        assert!(!v(json!("")).truthy());
        assert!(v(json!("0")).truthy());
        assert!(v(json!([])).truthy());
        assert_eq!(v(json!(null)).to_js_string(), "null");
        assert_eq!(v(json!([null, [1, 2]])).to_js_string(), ",1,2");
    }
}
