//! An item as the wire carries it: a JSON record whose fields are those `src/systems/item/itemFields.js` declares.
//!
//! The rules read it the way the JS reads a plain object, so the record stays a map rather than a struct: a field the
//! JS has never heard of rides through untouched, and the piece print (`piece.rs`) sees every field. The accessors
//! assume a field holds the kind src/systems/item/itemFields.js gives it (a number where it says number); a field of another kind reads
//! as absent, and `null` reads as absent too.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::js;

/// One item record.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Item(pub Map<String, Value>);

impl Item {
    /// An item of a group and template, nothing else set.
    pub fn new(group: &str, template_index: i64) -> Self {
        let mut m = Map::new();
        m.insert("group".into(), Value::from(group));
        m.insert("templateIndex".into(), Value::from(template_index));
        Item(m)
    }

    /// Reads an item from a JSON value; `None` unless it is an object.
    pub fn from_value(v: &Value) -> Option<Self> {
        v.as_object().map(|m| Item(m.clone()))
    }

    /// A field as written, `None` where absent.
    pub fn get(&self, k: &str) -> Option<&Value> {
        self.0.get(k)
    }

    /// A field that is a number.
    pub fn num(&self, k: &str) -> Option<f64> {
        self.0.get(k).and_then(Value::as_f64)
    }

    /// A number field, or `d` where it is absent (`item.k ?? d`).
    pub fn num_or(&self, k: &str, d: f64) -> f64 {
        self.num(k).unwrap_or(d)
    }

    /// A number field as JS arithmetic reads an absent one: `NaN`.
    pub fn num_or_nan(&self, k: &str) -> f64 {
        self.num_or(k, f64::NAN)
    }

    /// A field as JS arithmetic reads it: absent is `NaN`, `null` is 0.
    pub fn arith(&self, k: &str) -> f64 {
        match self.0.get(k) {
            Some(Value::Null) => 0.0,
            v => v.and_then(Value::as_f64).unwrap_or(f64::NAN),
        }
    }

    /// A field that is a string.
    pub fn str(&self, k: &str) -> Option<&str> {
        self.0.get(k).and_then(Value::as_str)
    }

    /// Whether a field is truthy.
    pub fn truthy(&self, k: &str) -> bool {
        js::truthy(self.0.get(k))
    }

    /// Whether a field is the boolean `true` (`item.k === true`).
    pub fn is_true(&self, k: &str) -> bool {
        self.0.get(k) == Some(&Value::Bool(true))
    }

    /// Whether a field is set (`item.k != null`).
    pub fn has(&self, k: &str) -> bool {
        !matches!(self.0.get(k), None | Some(Value::Null))
    }

    /// Whether a number field holds a whole number (`Number.isInteger`).
    pub fn is_integer(&self, k: &str) -> bool {
        self.num(k).is_some_and(|x| x.is_finite() && x.fract() == 0.0)
    }

    /// The item's group name.
    pub fn group(&self) -> Option<&str> {
        self.str("group")
    }

    /// Whether the item is of a group.
    pub fn in_group(&self, g: &str) -> bool {
        self.group() == Some(g)
    }

    /// The template index as written, if it is a number.
    pub fn template_index(&self) -> Option<f64> {
        self.num("templateIndex")
    }

    /// Whether the template index is `i` (`item.templateIndex === i`).
    pub fn is_template(&self, i: i64) -> bool {
        self.template_index() == Some(i as f64)
    }

    /// Whether the item is of a group and a template.
    pub fn is(&self, group: &str, i: i64) -> bool {
        self.in_group(group) && self.is_template(i)
    }

    /// Sets a field.
    pub fn set(&mut self, k: &str, v: Value) {
        self.0.insert(k.into(), v);
    }

    /// Sets a number field.
    pub fn set_num(&mut self, k: &str, x: f64) {
        self.0.insert(k.into(), js::number(x));
    }

    /// The record as a JSON value.
    pub fn to_value(&self) -> Value {
        Value::Object(self.0.clone())
    }
}
