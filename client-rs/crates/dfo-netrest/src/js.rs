//! The crate's shared helpers: JavaScript's number rules (from `dfo_events::js`) and the JS math (from
//! `dfo_motor::jsmath`, V8's own ieee754 port, so -0 and the last bit match).

pub use dfo_events::js::*;
pub use dfo_items::js::{number_to_string, to_fixed};
pub use dfo_motor::jsmath;

use serde_json::Value;

/// `String(v)` (a template literal's `${v}`) of a JSON field: a number as JS writes it, `undefined` for none.
pub fn value_str(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::Number(n)) => number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Array(a)) => {
            a.iter().map(|x| if x.is_null() { String::new() } else { value_str(Some(x)) }).collect::<Vec<_>>().join(",")
        }
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// JS truthiness of a JSON field (missing is `undefined`, falsy).
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}
