//! `src/net/reportLaw.js`: a player's private report to the developers - its bounds, its context, and the heads the lists
//! carry. `reportWordsOf` cleans the words with `src/net/wire.js visibleText`, whose Unicode classes are dfo-wire's
//! (`relay::law::core::visible_text_str`) and need the regex crate this crate does not depend on: not ported here.

use serde_json::{json, Map, Value};

use super::post::id_shape;
use crate::js::is_safe_integer;

/// `src/net/reportLaw.js` REPORT_KINDS.
pub const REPORT_KINDS: [&str; 3] = ["exploit", "bug", "security"];
/// `src/net/reportLaw.js` REPORT_STATES.
pub const REPORT_STATES: [&str; 4] = ["open", "fixed", "wontfix", "duplicate"];
/// `src/net/reportLaw.js` REPORT_SUBJECT_MIN.
pub const REPORT_SUBJECT_MIN: usize = 3;
/// `src/net/reportLaw.js` REPORT_SUBJECT_MAX.
pub const REPORT_SUBJECT_MAX: usize = 80;
/// `src/net/reportLaw.js` REPORT_WORDS_MIN.
pub const REPORT_WORDS_MIN: usize = 10;
/// `src/net/reportLaw.js` REPORT_WORDS_MAX.
pub const REPORT_WORDS_MAX: usize = 3000;
/// `src/net/reportLaw.js` REPORT_BODY_BYTES.
pub const REPORT_BODY_BYTES: f64 = 24.0 * 1024.0;
/// `src/net/reportLaw.js` REPORT_SEND_MAX.
pub const REPORT_SEND_MAX: f64 = 5.0;
/// `src/net/reportLaw.js` REPORT_WINDOW_S.
pub const REPORT_WINDOW_S: f64 = 3600.0;
/// `src/net/reportLaw.js` REPORT_OPEN_MAX.
pub const REPORT_OPEN_MAX: f64 = 20.0;
/// `src/net/reportLaw.js` REPORT_MINE_MAX.
pub const REPORT_MINE_MAX: f64 = 20.0;
/// `src/net/reportLaw.js` REPORT_INBOX_MAX.
pub const REPORT_INBOX_MAX: f64 = 100.0;
/// `src/net/reportLaw.js` REPORT_INBOX_PAGES.
pub const REPORT_INBOX_PAGES: f64 = 100.0;

/// `src/net/reportLaw.js` REPORT_ID_RE.
pub fn report_id_ok(s: &str) -> bool {
    id_shape(s, 16, 40)
}

/// `src/net/reportLaw.js` REPORT_RID_RE.
pub fn report_rid_ok(s: &str) -> bool {
    id_shape(s, 8, 40)
}

/// `src/net/reportLaw.js` `charsOf(s)`: a length in code points, as the table's CHECK counts it.
pub fn chars_of(s: &str) -> usize {
    s.chars().count()
}

/// `src/net/reportLaw.js` `reportContextOf(raw)`: `{ update?, build?, app? }`, each kept only in its own shape, or None.
pub fn report_context_of(raw: &Value) -> Option<Map<String, Value>> {
    let o = raw.as_object()?;
    let mut out = Map::new();
    if let Some(u) = o
        .get("update")
        .and_then(Value::as_str)
        .filter(|u| (1..=24).contains(&u.len()) && u.bytes().all(|b| b.is_ascii_alphanumeric() || b"+.-".contains(&b)))
    {
        out.insert("update".into(), json!(u));
    }
    if let Some(b) = o
        .get("build")
        .and_then(Value::as_str)
        .filter(|b| (7..=40).contains(&b.len()) && b.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)))
    {
        out.insert("build".into(), json!(b));
    }
    if let Some(a) = o.get("app").and_then(Value::as_str).filter(|a| *a == "desktop" || *a == "browser") {
        out.insert("app".into(), json!(a));
    }
    (!out.is_empty()).then_some(out)
}

/// `src/net/reportLaw.js` `reportHead(p)`: a reporter's own report, `{ id, kind, subject, sentAt, read, state }`, or None.
pub fn report_head(p: &Value) -> Option<Map<String, Value>> {
    if p.is_array() {
        return None;
    }
    let o = p.as_object()?;
    let id = o.get("id")?.as_str().filter(|s| report_id_ok(s))?;
    let kind = p["kind"].as_str().filter(|k| REPORT_KINDS.contains(k))?;
    let state = p["state"].as_str().filter(|k| REPORT_STATES.contains(k))?;
    let subject = p["subject"].as_str().filter(|s| !s.is_empty() && chars_of(s) <= REPORT_SUBJECT_MAX)?;
    let sent_at = p["sentAt"].as_f64().filter(|x| is_safe_integer(*x))?;
    let mut m = Map::new();
    m.insert("id".into(), json!(id));
    m.insert("kind".into(), json!(kind));
    m.insert("subject".into(), json!(subject));
    m.insert("sentAt".into(), json!(sent_at));
    m.insert("read".into(), json!(p["read"] == true));
    m.insert("state".into(), json!(state));
    Some(m)
}

/// `src/net/reportLaw.js` `reportInboxHead(p)`: a reporter's head and who sent it (`from`, cut to 40 UTF-16 units), or None.
pub fn report_inbox_head(p: &Value) -> Option<Map<String, Value>> {
    let mut head = report_head(p)?;
    let from = p["from"].as_str().filter(|s| !s.is_empty()).map(|s| js_slice(s, 40));
    head.insert("from".into(), json!(from));
    Some(head)
}

/// `String.prototype.slice(0, n)` on UTF-16 units (a cut pair's half becomes U+FFFD, as a lone surrogate prints).
fn js_slice(s: &str, n: usize) -> String {
    let u: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&u)
}

/// `src/net/reportLaw.js` `reportWhole(p)`: an inbox head, its words and its context, read, or None.
pub fn report_whole(p: &Value) -> Option<Map<String, Value>> {
    let mut head = report_inbox_head(p)?;
    let body = p["body"].as_str().filter(|b| !b.is_empty() && chars_of(b) <= REPORT_WORDS_MAX)?;
    head.insert("body".into(), json!(body));
    head.insert("context".into(), report_context_of(&p["context"]).map_or(Value::Null, Value::Object));
    head.insert("read".into(), json!(true));
    Some(head)
}
