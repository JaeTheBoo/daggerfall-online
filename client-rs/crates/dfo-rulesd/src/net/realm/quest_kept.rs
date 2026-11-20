//! A quest's gold asked before the server holds its steps (src/net/realm/questKept.js): the home keeps the claim on its
//! take (`kc`) and pays it the moment the take's record holds the steps. The home's book; the page reads it.

use serde_json::{json, Value};

use super::quest_book::{quest_book_of, quest_gold_left, quest_key_of, quest_key_parts, quest_steps_done};

/// `questClaimKept(book, claim)`: the book with the claim kept on its take, and whether it is kept.
pub fn quest_claim_kept(book: Option<&Value>, claim: &Value) -> (Option<Value>, bool) {
    let b = quest_book_of(book);
    let key = claim.get("key");
    let Some(k) = quest_key_parts(key) else { return (b, false) };
    let Some(bv) = b.as_ref() else { return (b, false) };
    let takes = bv.get("t").and_then(Value::as_array).cloned().unwrap_or_default();
    let ix = takes.iter().position(|t| {
        t.get("s").and_then(Value::as_str) == Some(&k.s) && t.get("n").and_then(Value::as_f64) == Some(k.n)
    });
    let Some(ix) = ix else { return (b, false) };
    if !(quest_gold_left(Some(bv), key) > 0.0) {
        return (b, false);
    }
    let kc: Vec<Value> = takes[ix].get("kc").and_then(Value::as_array).cloned().unwrap_or_default();
    let id = claim.get("i").cloned().unwrap_or(Value::Null);
    if kc.iter().any(|e| e.get(0) == Some(&id) || e.get(1).and_then(Value::as_str) == Some(&k.sym)) {
        return (b, true);
    }
    let mut kc = kc;
    kc.push(json!([id, k.sym, claim.get("c").cloned().unwrap_or(Value::Null)]));
    let mut nb = bv.clone();
    nb["t"][ix]["kc"] = Value::Array(kc);
    (quest_book_of(Some(&nb)), true)
}

/// One claim due (`{ i, k: 'quest', key, c }`).
pub type Due = Value;

/// `questClaimsDue(book, rooms)`: the claims whose steps the server now holds, and the book with them let go.
pub fn quest_claims_due(book: Option<&Value>, rooms: &[&str]) -> (Option<Value>, Vec<Due>) {
    let b = quest_book_of(book);
    let mut due = Vec::new();
    let Some(bv) = b.as_ref() else { return (b, due) };
    let takes = bv.get("t").and_then(Value::as_array).cloned().unwrap_or_default();
    if !takes.iter().any(|t| t.get("kc").and_then(Value::as_array).is_some_and(|k| !k.is_empty())) {
        return (b, due);
    }
    let t: Vec<Value> = takes
        .into_iter()
        .map(|mut take| {
            let kc = take.get("kc").and_then(Value::as_array).cloned().unwrap_or_default();
            let (ready, rest): (Vec<Value>, Vec<Value>) = kc
                .into_iter()
                .partition(|e| quest_steps_done(Some(&take), e.get(1).and_then(Value::as_str).unwrap_or(""), rooms));
            if ready.is_empty() {
                return take;
            }
            let (s, n) = (dfo_rulesc::js::template_string(take.get("s")), take["n"].as_f64().unwrap_or(f64::NAN));
            for e in &ready {
                let sym = e.get(1).and_then(Value::as_str).unwrap_or("");
                due.push(json!({ "i": e[0], "k": "quest", "key": quest_key_of(&s, n, sym), "c": e[2] }));
            }
            if let Some(o) = take.as_object_mut() {
                o.remove("kc");
                if !rest.is_empty() {
                    o.insert("kc".into(), Value::Array(rest));
                }
            }
            take
        })
        .collect();
    if due.is_empty() {
        return (b, due);
    }
    let mut nb = bv.clone();
    nb["t"] = Value::Array(t);
    (quest_book_of(Some(&nb)), due)
}
