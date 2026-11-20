//! The JS string rules the society's laws lean on, where Rust's own differ.

use serde_json::Value;

pub use dfo_js::is_space as is_js_space;

pub use dfo_js::trim;

/// `s.replace(/\s+/g, ' ').trim()`: every run of white space one space, the ends trimmed.
pub fn tidy(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for c in s.chars() {
        if is_js_space(c) {
            space = true;
        } else {
            if space && !out.is_empty() {
                out.push(' ');
            }
            space = false;
            out.push(c);
        }
    }
    out
}

/// `s.length`: UTF-16 code units.
pub fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `Number.isInteger(v)`: a JSON number with no fraction.
pub fn is_integer(v: &Value) -> bool {
    v.as_f64().is_some_and(|n| n.is_finite() && n.trunc() == n)
}
