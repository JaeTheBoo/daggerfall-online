//! The proof book's page half (`src/net/realm/proofBook.js`): whether a proof a page sends is one, and the lawful read
//! of the book (by kind, the proofs spent and the prover's own book).

use serde_json::{json, Map, Value};

use crate::js::{js_key_order, stringify};
use crate::net::v::{len16, rec};

/// `PROOF_CHARS_MAX`: the longest proof, as text or as JSON.
pub const PROOF_CHARS_MAX: usize = 2048;
/// `PROOF_SPENT_MAX`.
pub const PROOF_SPENT_MAX: usize = 512;
/// `PROOF_BOOK_CHARS_MAX`.
pub const PROOF_BOOK_CHARS_MAX: usize = 4096;
/// `PROOF_KINDS_MAX`.
pub const PROOF_KINDS_MAX: usize = 16;

/// `jsonChars`: the length of a value as JSON (UTF-16 units).
fn json_chars(v: &Value) -> usize {
    len16(&stringify(v))
}

/// `proofValid`: absent, a short text, or a small record.
pub fn proof_valid(pf: Option<&Value>) -> bool {
    match pf {
        None => true,
        Some(Value::String(s)) => (1..=PROOF_CHARS_MAX).contains(&len16(s)),
        Some(v @ Value::Object(_)) => json_chars(v) <= PROOF_CHARS_MAX,
        _ => false,
    }
}

fn kind_ok(k: &str) -> bool {
    (1..=16).contains(&k.len()) && k.bytes().all(|b| b.is_ascii_lowercase())
}

fn hash_ok(h: &Value) -> bool {
    h.as_str()
        .is_some_and(|h| (1..=11).contains(&h.len()) && h.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase()))
}

/// `proofBookOf`: the lawful book, a fresh copy, or None when it holds nothing.
pub fn proof_book_of(v: Option<&Value>) -> Option<Value> {
    let m = rec(v)?;
    let mut out = Map::new();
    for kind in js_key_order(m).into_iter().take(PROOF_KINDS_MAX) {
        let Some(e) = rec(m.get(kind)).filter(|_| kind_ok(kind)) else { continue };
        let all: Vec<Value> =
            e.get("s").and_then(Value::as_array).into_iter().flatten().filter(|h| hash_ok(h)).cloned().collect();
        let s = all[all.len().saturating_sub(PROOF_SPENT_MAX)..].to_vec();
        let b = e.get("b").filter(|b| !b.is_null() && json_chars(b) <= PROOF_BOOK_CHARS_MAX);
        if !s.is_empty() || b.is_some() {
            let mut k = Map::new();
            if !s.is_empty() {
                k.insert("s".into(), json!(s));
            }
            if let Some(b) = b {
                k.insert("b".into(), b.clone());
            }
            out.insert(kind.clone(), Value::Object(k));
        }
    }
    (!out.is_empty()).then_some(Value::Object(out))
}
