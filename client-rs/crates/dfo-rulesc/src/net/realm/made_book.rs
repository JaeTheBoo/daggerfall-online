//! The made book (`src/net/realm/madeBook.js`): the made pieces a character has spent (`s`, `[id, at]` rows) and the
//! floor under which every older one counts as spent (`f`).

use serde_json::{json, Map, Value};

use crate::net::v::{is_safe, n, rec};

/// `MADE_SPENT_MAX`: the most spent rows kept.
pub const MADE_SPENT_MAX: usize = 96;

/// `MADE_ID_RE`: sixteen lower-case hex digits, then perhaps `.0`, `.1` or `.2`.
pub fn made_id_ok(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 16
        && b[..16].iter().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c))
        && matches!(&b[16..], b"" | b".0" | b".1" | b".2")
}

fn time(v: Option<&Value>) -> bool {
    is_safe(v) && n(v).is_some_and(|x| x >= 0.0)
}

fn entry(e: &Value) -> bool {
    e.as_array().is_some_and(|e| e.len() == 2 && e[0].as_str().is_some_and(made_id_ok) && time(e.get(1)))
}

/// `madeBookOf`: the lawful book, or None when it holds nothing.
pub fn made_book_of(v: Option<&Value>) -> Option<Value> {
    let o = rec(v)?;
    let mut out = Map::new();
    if time(o.get("f")) && n(o.get("f")).is_some_and(|f| f > 0.0) {
        out.insert("f".into(), o["f"].clone());
    }
    let s: Vec<&Value> = o.get("s").and_then(Value::as_array).into_iter().flatten().filter(|e| entry(e)).collect();
    let s = &s[s.len().saturating_sub(MADE_SPENT_MAX)..];
    if !s.is_empty() {
        out.insert("s".into(), Value::Array(s.iter().map(|e| json!([e[0], e[1]])).collect()));
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

/// `madeSpentIn`: whether piece `id` is in the spent rows.
pub fn made_spent_in(book: Option<&Value>, id: &Value) -> bool {
    book.and_then(|b| b.get("s")).and_then(Value::as_array).is_some_and(|s| s.iter().any(|r| r.get(0) == Some(id)))
}

/// `madeUnderFloor`: whether a piece made at `at` lies under the book's floor.
pub fn made_under_floor(book: Option<&Value>, at: f64) -> bool {
    let f = match book.and_then(|b| b.get("f")) {
        None | Some(Value::Null) => 0.0,
        x => crate::js::to_number(x),
    };
    at < f
}

/// `madeSpent`: the book with piece `id` spent at `at`; past [`MADE_SPENT_MAX`] the oldest rows fold into the floor.
pub fn made_spent(book: Option<&Value>, id: &Value, at: &Value) -> Value {
    let b = made_book_of(book).unwrap_or_else(|| json!({}));
    let mut s: Vec<Value> = b.get("s").and_then(Value::as_array).cloned().unwrap_or_default();
    s.push(json!([id, at]));
    let mut f = b.get("f").and_then(Value::as_f64).unwrap_or(0.0);
    let over = s.len().saturating_sub(MADE_SPENT_MAX);
    if over > 0 {
        let t = |r: &Value| crate::js::to_number(r.get(1));
        // shortcut: a spend time that is no number sorts last (the JS's NaN comparison is its sort's to place); the
        // book's own times are whole, and a caller's is the clock's
        let key = |r: &Value| if t(r).is_nan() { f64::INFINITY } else { t(r) };
        dfo_js::sort_by(&mut s, |x, y| (key(x).partial_cmp(&key(y)).unwrap_or(std::cmp::Ordering::Equal)) as i8 as f64);
        for r in s.drain(..over) {
            f = crate::js::max(f, t(&r) + 1.0);
        }
    }
    let mut out = Map::new();
    if f > 0.0 {
        out.insert("f".into(), crate::net::v::num(f));
    }
    out.insert("s".into(), Value::Array(s));
    Value::Object(out)
}
