//! A posted item in chat (`src/ui/chatItemLink.js`): which pieces a line links, how its words split round each
//! `[Label]`, the unfinished `[query` that opens the pack picker, the bag pieces a query matches and the pending links
//! a field's text still holds. The span, its colour and its hover card are the drawing thread's; an item's chat label
//! (`itemChatLabel`) and the loot check (`validLootItem`) come from the host.

use std::collections::HashMap;

use serde_json::Value;

use crate::js::{from_units, template_string, truthy, units};
use crate::ui::top::work_sift::name_order;

/// `CHAT_ITEMS_MAX` (src/net/wire.js): the most pieces one line links.
pub const CHAT_ITEMS_MAX: f64 = dfo_wire::relay::limits::CHAT_ITEMS_MAX as f64;

/// `chatItemOf(rec)`: a plain object through the host's loot check, else None.
pub fn chat_item_of(rec: &Value, valid: &impl Fn(&Value) -> Option<Value>) -> Option<Value> {
    if rec.is_object() {
        valid(rec)
    } else {
        None
    }
}

/// `chatItemsOf(line)`: the line's `items` (when a non-empty array), else its legacy single `item`, each through
/// chatItemOf.
pub fn chat_items_of(line: &Value, valid: &impl Fn(&Value) -> Option<Value>) -> Vec<Value> {
    let raw: Vec<&Value> = match line.get("items").and_then(Value::as_array) {
        Some(a) if !a.is_empty() => a.iter().collect(),
        _ => line.get("item").filter(|v| truthy(Some(v))).into_iter().collect(),
    };
    raw.into_iter().filter_map(|r| chat_item_of(r, valid)).collect()
}

/// One stretch of a chat line.
#[derive(Debug, Clone, PartialEq)]
pub enum ChatPart {
    /// Words between links.
    Plain(String),
    /// The link of the item at this index of the line's items.
    Link(usize),
}

/// `chatTextParts(text, items, ...)` over the items' labels: the words left to right, each earliest `[Label]` turned
/// into its item's link, each item linked once. A line with no parts is one plain stretch of its words.
pub fn chat_text_parts(text: &str, labels: &[String]) -> Vec<ChatPart> {
    let words = units(text);
    let needles: Vec<Vec<u16>> = labels.iter().map(|l| units(&format!("[{l}]"))).collect();
    let mut pool: Vec<bool> = vec![true; labels.len()];
    let mut out = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let mut best: Option<(usize, usize)> = None;
        for (p, needle) in needles.iter().enumerate() {
            if !pool[p] {
                continue;
            }
            if let Some(at) = index_of(&words, needle, i) {
                if best.is_none_or(|(b, _)| at < b) {
                    best = Some((at, p));
                }
            }
        }
        let Some((at, p)) = best else {
            out.push(ChatPart::Plain(from_units(&words[i..])));
            break;
        };
        if at > i {
            out.push(ChatPart::Plain(from_units(&words[i..at])));
        }
        out.push(ChatPart::Link(p));
        pool[p] = false;
        i = at + needles[p].len();
    }
    if out.is_empty() {
        out.push(ChatPart::Plain(text.to_string()));
    }
    out
}

/// `String.prototype.indexOf` over UTF-16 units from `from`.
fn index_of(hay: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    if needle.is_empty() {
        return Some(from.min(hay.len()));
    }
    (from..=hay.len().saturating_sub(needle.len()))
        .find(|&k| k + needle.len() <= hay.len() && hay[k..k + needle.len()] == *needle)
}

/// `openLinkQuery(text, caret)`: the unfinished `[query` before the caret as `(start, query)` (UTF-16 units), or None
/// when the caret is not inside an open bracket.
pub fn open_link_query(text: &str, caret: f64) -> Option<(usize, String)> {
    let u = units(text);
    // Math.max(0, Number(caret) || 0), then slice's own truncation
    let c = if caret.is_nan() || caret <= 0.0 { 0.0 } else { caret.trunc() };
    let before = &u[..(c.min(u.len() as f64) as usize)];
    let open = before.iter().rposition(|&x| x == u16::from(b'['))?;
    if before[open + 1..].iter().any(|&x| x == u16::from(b']')) {
        return None;
    }
    Some((open, from_units(&before[open + 1..])))
}

/// One bag piece for matchBagItems: its chat label and whether it is worn.
#[derive(Debug, Clone, PartialEq)]
pub struct BagRow {
    pub label: String,
    pub equipped: bool,
}

/// `matchBagItems(items, query, { limit })` over the bag's labels: the indexes of the rows whose label holds the query
/// (case-blind; '' matches all), worn first, then starts-with before contains, then by label. A label of '' or '?'
/// never matches. `limit` caps the list when it is finite and not below 0.
pub fn match_bag_items(rows: &[BagRow], query: &str, limit: f64) -> Vec<usize> {
    let q = query.to_lowercase();
    let mut scored: Vec<(usize, u8)> = Vec::new();
    for (k, r) in rows.iter().enumerate() {
        if r.label.is_empty() || r.label == "?" {
            continue;
        }
        let hay = r.label.to_lowercase();
        if !q.is_empty() && !hay.contains(&q) {
            continue;
        }
        scored.push((k, if q.is_empty() || hay.starts_with(&q) { 0 } else { 1 }));
    }
    scored.sort_by(|a, b| {
        let (ra, rb) = (&rows[a.0], &rows[b.0]);
        rb.equipped.cmp(&ra.equipped).then(a.1.cmp(&b.1)).then_with(|| name_order(&ra.label, &rb.label))
    });
    let mut idx: Vec<usize> = scored.into_iter().map(|s| s.0).collect();
    if limit.is_finite() && limit >= 0.0 {
        idx.truncate(limit as usize);
    }
    idx
}

/// `prunePendingLinks(pending, text, { max })`: the indexes of the pending `{ label, item }` rows still matched by a
/// `[Label]` in the text, at most one kept per occurrence, at most `max` in all. A row with no label or item is dropped.
pub fn prune_pending_links(pending: &[Value], text: &str, max: f64) -> Vec<usize> {
    let words = units(text);
    let mut used: HashMap<String, usize> = HashMap::new();
    let mut kept = Vec::new();
    for (k, row) in pending.iter().enumerate() {
        if (kept.len() as f64) >= max {
            break;
        }
        let (label, item) = (row.get("label"), row.get("item"));
        if !truthy(label) || !truthy(item) {
            continue;
        }
        let needle = units(&format!("[{}]", template_string(label)));
        let mut count = 0;
        let mut at = 0;
        while let Some(i) = index_of(&words, &needle, at) {
            count += 1;
            at = i + needle.len();
        }
        // a Map keyed by the label value itself: 1 and '1' are two keys
        let key = label.map(Value::to_string).unwrap_or_default();
        let taken = used.get(&key).copied().unwrap_or(0);
        if taken >= count {
            continue;
        }
        kept.push(k);
        used.insert(key, taken + 1);
    }
    kept
}

/// `takePendingLinks(pending, text, opts)`: the kept rows' item records, for the wire.
pub fn take_pending_links(pending: &[Value], text: &str, max: f64) -> Vec<Value> {
    prune_pending_links(pending, text, max).into_iter().map(|k| pending[k]["item"].clone()).collect()
}
