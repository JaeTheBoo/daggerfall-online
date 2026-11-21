//! The crate's one shared-helpers file: the JS value semantics the ports lean on. It re-exports dfo-items' helpers
//! (truthiness, strict equality, Number to string, Math.round, ToInt32, UTF-16 lengths). Math functions (sin, cos,
//! hypot, pow) come from `dfo_motor::jsmath`, never from std, so the numbers match V8 bit for bit.

pub use dfo_items::js::*;
pub use dfo_motor::jsmath;

/// A field that is a JS number (`typeof v === 'number'`), else None.
pub fn num_v(v: Option<&serde_json::Value>) -> Option<f64> {
    v.and_then(serde_json::Value::as_f64)
}

/// A field that is a JS string, else None.
pub fn str_v(v: Option<&serde_json::Value>) -> Option<&str> {
    v.and_then(serde_json::Value::as_str)
}

/// `Number.isFinite(x)` of a field: a finite number.
pub fn finite_v(v: Option<&serde_json::Value>) -> Option<f64> {
    num_v(v).filter(|x| x.is_finite())
}

/// `t(key, en, args)` (src/systems/textManager.js) in English: the fallback pattern said with `args` (a JS object), the
/// ICU subset the game speaks. A locale's own table is the drawing thread's text loader's; English has none.
pub fn t(_key: &str, en: &str, args: &serde_json::Value) -> String {
    dfo_actors::poi::text::format_message(en, args)
}

/// `Number.isInteger(x)`.
pub fn is_integer(x: f64) -> bool {
    x.is_finite() && x.fract() == 0.0
}

/// `String(v ?? '')`: a read field as text, `undefined` and `null` as the empty string.
pub fn str_or_empty(v: Option<&serde_json::Value>) -> String {
    match v {
        None | Some(serde_json::Value::Null) => String::new(),
        Some(x) => value_to_string(x),
    }
}

/// `Number.isInteger(v)` of a field: a whole number, else None.
pub fn int_v(v: Option<&serde_json::Value>) -> Option<f64> {
    num_v(v).filter(|x| x.is_finite() && x.fract() == 0.0)
}

/// `Number.isSafeInteger(x)`.
pub fn is_safe_integer(x: f64) -> bool {
    is_integer(x) && x.abs() <= 9_007_199_254_740_991.0
}
