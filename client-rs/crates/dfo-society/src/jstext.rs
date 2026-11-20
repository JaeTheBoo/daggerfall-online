//! The JS string rules the society's laws lean on, where Rust's own differ.

use serde_json::Value;

/// Whether `c` is in JS's `\s` (and what `String.prototype.trim` takes): Unicode white space, the line terminators
/// and the byte-order mark. Rust's `char::is_whitespace` also takes U+0085 and leaves out U+FEFF.
pub fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{0b}' | '\u{0c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

/// `s.trim()`.
pub fn trim(s: &str) -> &str {
    s.trim_matches(is_js_space)
}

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

/// A JSON value's number, only when it is one (`typeof v === 'number'`).
pub fn number(v: &Value) -> Option<f64> {
    v.as_f64()
}
