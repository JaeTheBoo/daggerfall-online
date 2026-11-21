//! `src/net/postLaw.js`: the server's post as the box lists it, checked on the way in. Nothing a player sends writes a piece.
//!
//! Full paths of the JS this module ports: `src/net/postLaw.js`.

use serde_json::{json, Map, Value};

use super::shop::shop_ware_by_id;
use super::util::js_len;
use crate::js::is_safe_integer;

/// `src/net/postLaw.js` POST_SENDER.
pub const POST_SENDER: &str = "The Developers";
/// `src/net/postLaw.js` POST_BOX_MAX.
pub const POST_BOX_MAX: f64 = 50.0;
/// `src/net/postLaw.js` POST_SUBJECT_MAX.
pub const POST_SUBJECT_MAX: usize = 80;
/// `src/net/postLaw.js` POST_BODY_MAX.
pub const POST_BODY_MAX: usize = 1200;
/// `src/net/postLaw.js` POST_POLL_MS.
pub const POST_POLL_MS: f64 = 3.0 * 60.0 * 1000.0;
/// `src/net/giftLaw.js` GIFTS' keys: a letter's gift.
pub const GIFT_KEYS: [&str; 5] = ["thanks", "maintenance", "maintenanceplus", "outage", "ddos"];

/// `[A-Za-z0-9_-]{lo,hi}`: the service's mintId shape and its kin.
pub fn id_shape(s: &str, lo: usize, hi: usize) -> bool {
    (lo..=hi).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `src/net/postLaw.js` POST_ID_RE.
pub fn post_id_ok(s: &str) -> bool {
    id_shape(s, 16, 40)
}

/// `src/net/postLaw.js` POST_BATCH_RE: `^[a-z0-9][a-z0-9-]{2,47}$`.
pub fn post_batch_ok(s: &str) -> bool {
    let ok = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    (3..=48).contains(&s.len()) && ok(s.as_bytes()[0]) && s.bytes().skip(1).all(|b| ok(b) || b == b'-')
}

fn text(v: &Value, max: usize) -> Option<&str> {
    v.as_str().filter(|s| !s.is_empty() && js_len(s) <= max)
}

/// `src/net/postLaw.js` `postItemHead(rec)`: a piece's item as the box lists it - `{ name, rarity }`, or None.
pub fn post_item_head(rec: &Value) -> Option<Value> {
    let o = rec.as_object()?;
    let name = text(o.get("name").unwrap_or(&Value::Null), 80)?;
    let rarity = o
        .get("rarity")
        .and_then(Value::as_str)
        .filter(|r| (1..=16).contains(&r.len()) && r.bytes().all(|b| b.is_ascii_lowercase()));
    Some(json!({"name": name, "rarity": rarity}))
}

/// `src/net/postLaw.js` `postHead(p)`: a piece's head, `{ id, from, subject, sentAt, read, item, claimed, ware?, gift? }`, or
/// None.
pub fn post_head(p: &Value) -> Option<Map<String, Value>> {
    if p.is_array() {
        // an array is an object to the JS, and has none of a piece's fields
        return None;
    }
    let o = p.as_object()?;
    let id = o.get("id")?.as_str().filter(|s| post_id_ok(s))?;
    let from = text(&p["from"], 40)?;
    let subject = text(&p["subject"], POST_SUBJECT_MAX)?;
    let sent_at = p["sentAt"].as_f64().filter(|x| is_safe_integer(*x))?;
    let item = if p["item"].is_null() { None } else { Some(post_item_head(&p["item"])?) };
    let ware = shop_ware_by_id(p["ware"].as_str()).map(|w| w.id);
    let gift = p["gift"].as_str().filter(|g| GIFT_KEYS.contains(g));
    let mut m = Map::new();
    m.insert("id".into(), json!(id));
    m.insert("from".into(), json!(from));
    m.insert("subject".into(), json!(subject));
    m.insert("sentAt".into(), json!(sent_at));
    m.insert("read".into(), json!(p["read"] == true));
    m.insert("claimed".into(), json!(item.is_some() && p["claimed"] == true));
    m.insert("item".into(), item.unwrap_or(Value::Null));
    if let Some(w) = ware {
        m.insert("ware".into(), json!(w));
    }
    if let Some(g) = gift {
        m.insert("gift".into(), json!(g));
    }
    Some(m)
}

/// `src/net/postLaw.js` `postWhole(p)`: a piece's head and its body, read, or None.
pub fn post_whole(p: &Value) -> Option<Map<String, Value>> {
    let mut head = post_head(p)?;
    let body = text(&p["body"], POST_BODY_MAX)?;
    head.insert("body".into(), json!(body));
    head.insert("read".into(), json!(true));
    Some(head)
}

/// `src/net/postLaw.js` `unclaimedOf(heads)`: the pieces holding an item not yet taken.
pub fn unclaimed_of(heads: &[Value]) -> usize {
    heads.iter().filter(|h| super::util::truthy(h.get("item")) && !super::util::truthy(h.get("claimed"))).count()
}
