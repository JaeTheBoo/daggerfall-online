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

/// `t(key, en, args)` (systems/textManager.js) in English: the fallback pattern said with `args` (a JS object), the
/// ICU subset the game speaks. A locale's own table is the drawing thread's text loader's; English has none.
pub fn t(_key: &str, en: &str, args: &serde_json::Value) -> String {
    dfo_actors::poi::text::format_message(en, args)
}
