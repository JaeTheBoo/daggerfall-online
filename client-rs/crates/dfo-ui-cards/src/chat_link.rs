//! Items linked in chat (src/ui/chatItemLink.js): a line's text cut into plain runs and `[item]` links, the `[` query the
//! chat field is typing, the pack's items that match it, and the links a message still carries. The item's label and
//! rarity colour are the caller's (`itemChatLabel`, `rarityColour`); the hover card is the enhanced pack's.

/// `CHAT_ITEMS_MAX`: links one message may carry.
pub const CHAT_ITEMS_MAX: usize = 4;

/// A run of a chat line: plain words, or the link to the line's item at this index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatPart {
    Plain(String),
    Link(usize),
}

/// `chatTextParts`: each item's `[label]` is a link once, earliest first; the rest is plain. `labels` are the line's
/// items' chat labels, in order.
pub fn chat_text_parts(text: &str, labels: &[String]) -> Vec<ChatPart> {
    let mut pool: Vec<Option<String>> = labels.iter().map(|l| Some(format!("[{l}]"))).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let best = pool
            .iter()
            .enumerate()
            .filter_map(|(p, n)| n.as_ref().and_then(|n| text[i..].find(n.as_str()).map(|at| (i + at, p, n.len()))))
            .min_by_key(|&(at, ..)| at);
        let Some((at, p, len)) = best else {
            out.push(ChatPart::Plain(text[i..].to_string()));
            break;
        };
        if at > i {
            out.push(ChatPart::Plain(text[i..at].to_string()));
        }
        out.push(ChatPart::Link(p));
        pool[p] = None;
        i = at + len;
    }
    if out.is_empty() {
        out.push(ChatPart::Plain(text.to_string()));
    }
    out
}

/// `openLinkQuery`: an unclosed `[` before the caret (in characters): where it starts and what follows it.
pub fn open_link_query(text: &str, caret: usize) -> Option<(usize, String)> {
    let before: String = text.chars().take(caret).collect();
    let open = before.rfind('[')?;
    let q = &before[open + 1..];
    if q.contains(']') {
        return None;
    }
    Some((before[..open].chars().count(), q.to_string()))
}

/// One pack item for the link list: its label and whether it is worn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BagItem {
    pub label: String,
    pub equipped: bool,
}

/// `matchBagItems`: items whose label holds the query; worn first, then those starting with it, then by label.
/// Answers indexes into `items`.
pub fn match_bag_items(items: &[BagItem], query: &str, limit: Option<usize>) -> Vec<usize> {
    let q = query.to_lowercase();
    let mut scored: Vec<(usize, u8)> = items
        .iter()
        .enumerate()
        .filter(|(_, it)| !it.label.is_empty() && it.label != "?")
        .filter_map(|(i, it)| {
            let hay = it.label.to_lowercase();
            (q.is_empty() || hay.contains(&q)).then(|| (i, u8::from(!(q.is_empty() || hay.starts_with(&q)))))
        })
        .collect();
    scored.sort_by(|a, b| {
        let (ia, ib) = (&items[a.0], &items[b.0]);
        ib.equipped.cmp(&ia.equipped).then(a.1.cmp(&b.1)).then_with(|| ia.label.cmp(&ib.label))
    });
    let mut out: Vec<usize> = scored.into_iter().map(|(i, _)| i).collect();
    if let Some(n) = limit {
        out.truncate(n);
    }
    out
}

/// `prunePendingLinks`: the picked links (labels) the text still names, each label as often as it is written, at most
/// `max`. Answers the kept indexes.
pub fn prune_pending_links(pending: &[String], text: &str, max: usize) -> Vec<usize> {
    let mut used: std::collections::HashMap<&str, usize> = Default::default();
    let mut kept = Vec::new();
    for (i, label) in pending.iter().enumerate() {
        if kept.len() >= max {
            break;
        }
        if label.is_empty() {
            continue;
        }
        let count = text.matches(&format!("[{label}]")).count();
        let taken = used.entry(label).or_insert(0);
        if *taken >= count {
            continue;
        }
        kept.push(i);
        *taken += 1;
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_and_queries() {
        let labels = vec!["Ruby".to_string(), "Axe".to_string()];
        assert_eq!(
            chat_text_parts("see [Axe] and [Ruby] [Ruby]", &labels),
            [
                ChatPart::Plain("see ".into()),
                ChatPart::Link(1),
                ChatPart::Plain(" and ".into()),
                ChatPart::Link(0),
                ChatPart::Plain(" [Ruby]".into()),
            ]
        );
        assert_eq!(open_link_query("hi [ru", 6), Some((3, "ru".into())));
        assert_eq!(open_link_query("hi [ru] x", 9), None);
        let bag = [
            BagItem { label: "Iron Axe".into(), equipped: false },
            BagItem { label: "Axe of Ages".into(), equipped: false },
            BagItem { label: "Steel Axe".into(), equipped: true },
        ];
        assert_eq!(match_bag_items(&bag, "axe", None), [2, 1, 0]);
        let pend = vec!["Ruby".to_string(), "Ruby".into(), "Axe".into()];
        assert_eq!(prune_pending_links(&pend, "[Ruby] [Axe]", CHAT_ITEMS_MAX), [0, 2]);
    }
}
