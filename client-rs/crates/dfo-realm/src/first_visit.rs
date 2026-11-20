//! Answers worked out once and kept (`src/systems/firstVisit/firstVisitStore.js`): the key's stamps over an answer's
//! inputs, the computation's pin, the stale-key sweep, and build-through over an injected store. A store that cannot
//! answer is a miss, never an error.

use serde_json::Value;
use std::collections::HashMap;

/// `src/formats/fnv1a.js fnv1a`: FNV-1a 32 over bytes, continuing from `h`.
pub fn fnv1a(bytes: &[u8], mut h: u32) -> u32 {
    for b in bytes {
        h ^= u32::from(*b);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// FNV-1a's start.
pub const FNV_START: u32 = 0x811c_9dc5;

/// `Number.prototype.toString(36)` for a whole number.
pub fn base36(mut n: u64) -> String {
    const D: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if n == 0 {
        return "0".into();
    }
    let mut out = Vec::new();
    while n > 0 {
        out.push(D[(n % 36) as usize]);
        n /= 36;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

const SAMPLE: usize = 64 * 1024;

/// `src/systems/firstVisit/firstVisitStore.js bytesStamp`: the length and FNV-1a over the first and last 64 KB; `None` for no bytes.
pub fn bytes_stamp(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() {
        return None;
    }
    let head = &bytes[..bytes.len().min(SAMPLE)];
    let tail = if bytes.len() > SAMPLE { &bytes[SAMPLE.max(bytes.len() - SAMPLE)..] } else { &[][..] };
    Some(format!("{}.{}", base36(bytes.len() as u64), base36(u64::from(fnv1a(tail, fnv1a(head, FNV_START))))))
}

/// `src/systems/firstVisit/firstVisitStore.js textStamp`: the parts (JS's `String(p ?? '')` each) joined by U+0001, FNV-1a over UTF-8.
pub fn text_stamp(parts: &[&str]) -> String {
    base36(u64::from(fnv1a(parts.join("\u{1}").as_bytes(), FNV_START)))
}

/// `src/systems/firstVisit/firstVisitStore.js firstVisitPin`: the cache's generated pin (8 hex digits), or the JS's refusal.
pub fn first_visit_pin<'a>(cache: &str, pins: &'a HashMap<String, String>) -> Result<&'a str, String> {
    match pins.get(cache) {
        Some(p) if p.len() == 8 && p.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) => Ok(p),
        _ => Err(format!(
            "FIRST-VISIT: no pin for {cache} - run scripts/firstVisitPins.mjs (npm install and npm run build do)"
        )),
    }
}

/// `src/systems/firstVisit/firstVisitStore.js staleKey`: a stored key of `scope` that is not `keep`.
pub fn stale_key(key: &str, scope: &str, keep: &str) -> bool {
    key.starts_with(scope) && key != keep
}

/// The kept answers' store (the player's DERIVED_STORE). `set` answers whether the write landed.
pub trait AnswerStore {
    fn get(&mut self, key: &str) -> Option<Value>;
    fn set(&mut self, key: &str, value: &Value) -> bool;
    fn sweep(&mut self, scope: &str, keep: &str);
}

/// `src/systems/firstVisit/firstVisitStore.js keepAnswer`: write, and only a landed write sweeps the scope's older keys.
pub fn keep_answer(store: &mut dyn AnswerStore, key: &str, value: &Value, scope: &str) -> bool {
    if !store.set(key, value) {
        return false;
    }
    store.sweep(scope, key);
    true
}

/// `src/systems/firstVisit/firstVisitStore.js keptAnswer`: the stored answer when `accept` takes it, else `build()`'s, kept when taken.
/// Answers `(value, cached)`; `value` is `None` only when `build` answered none.
pub fn kept_answer(
    store: Option<&mut dyn AnswerStore>,
    key: &str,
    scope: &str,
    build: impl FnOnce() -> Option<Value>,
    accept: impl Fn(&Value) -> bool,
) -> (Option<Value>, bool) {
    let mut store = store;
    if let Some(s) = store.as_deref_mut() {
        if let Some(hit) = s.get(key).filter(|h| !h.is_null() && accept(h)) {
            return (Some(hit), true);
        }
    }
    let value = build().filter(|v| !v.is_null());
    if let (Some(v), Some(s)) = (&value, store) {
        if accept(v) {
            keep_answer(s, key, v, scope);
        }
    }
    (value, false)
}
