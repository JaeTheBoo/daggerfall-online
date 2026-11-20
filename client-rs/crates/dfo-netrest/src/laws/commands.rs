//! The developers' and moderators' chat words the books read - `/note` (`src/net/noticeBook.js`), `/hall` (`src/net/npcHallBook.js`)
//! and `/town` (`src/net/townEconBook.js`) - and the lines their audits print. Never guarded here: whether this player may is
//! the service's question.

use serde_json::Value;

use super::post::id_shape;
use super::util::text_of;
use crate::js::is_safe_integer;

/// `src/net/noticeBook.js` NOTE_USAGE.
pub const NOTE_USAGE: &str = "Usage: /note remove <note id> - the id a moderator sees on the note.";
/// `src/net/npcHallBook.js` HALL_USAGE.
pub const HALL_USAGE: &str =
    "Usage: /hall audit - the towns of this region the audit names; /hall strike <map id> - a false town struck.";
/// `src/net/townEconBook.js` TOWN_USAGE.
pub const TOWN_USAGE: &str = "Usage: /town audit [page] - the confirmed towns of this region, 400 a page; /town strike <map id> - a false town struck from the registry.";

/// A book's chat word.
#[derive(Clone, Debug, PartialEq)]
pub enum BookCommand {
    /// `/note remove <id>`.
    NoteRemove(String),
    /// `/hall audit` or `/town audit [page]` (the page from 0).
    Audit(Option<f64>),
    /// `/hall strike <map id>` or `/town strike <map id>`.
    Strike(f64),
    /// A word typed wrong: the usage.
    Error(&'static str),
}

use dfo_js::is_space as js_space;

/// `^\/<word>(?:\s+([\s\S]*))?$` (case-insensitive) on the trimmed line: the words after it, or None.
fn words_after<'a>(text: &'a str, word: &str) -> Option<Vec<&'a str>> {
    let t = text.trim_matches(js_space);
    let body = t.strip_prefix('/')?;
    let head = body.get(..word.len())?;
    if !head.eq_ignore_ascii_case(word) {
        return None;
    }
    let rest = &body[word.len()..];
    if !(rest.is_empty() || rest.starts_with(js_space)) {
        return None;
    }
    Some(rest.split(js_space).filter(|w| !w.is_empty()).collect())
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// `src/net/noticeBook.js` `parseNoteCommand(text)`: `/note remove <id>`, an error, or None for another line.
pub fn parse_note_command(text: &str) -> Option<BookCommand> {
    let w = words_after(text, "note")?;
    let op = w.first().map(|s| s.to_lowercase());
    match (op.as_deref(), w.get(1), w.len()) {
        (Some("remove"), Some(id), 2) if id_shape(id, 16, 40) => Some(BookCommand::NoteRemove((*id).into())),
        _ => Some(BookCommand::Error(NOTE_USAGE)),
    }
}

/// `src/net/npcHallBook.js` `parseHallCommand(text)`: `/hall audit`, `/hall strike <map id>`, an error, or None.
pub fn parse_hall_command(text: &str) -> Option<BookCommand> {
    let w = words_after(text, "hall")?;
    let op = w.first().map(|s| s.to_lowercase()).unwrap_or_default();
    if op == "audit" && w.len() <= 1 {
        return Some(BookCommand::Audit(None));
    }
    let key = w.get(1).copied().unwrap_or("");
    let k: f64 = key.parse().unwrap_or(f64::NAN);
    if op != "strike" || !digits(key) || !is_safe_integer(k) || k > 4_294_967_295.0 || w.len() > 2 {
        return Some(BookCommand::Error(HALL_USAGE));
    }
    Some(BookCommand::Strike(k))
}

/// `src/net/townEconBook.js` `parseTownCommand(text)`: `/town audit [page]`, `/town strike <map id>`, an error, or None.
pub fn parse_town_command(text: &str) -> Option<BookCommand> {
    let w = words_after(text, "town")?;
    let op = w.first().map(|s| s.to_lowercase()).unwrap_or_default();
    if op == "audit" && w.len() <= 1 {
        return Some(BookCommand::Audit(None));
    }
    let key = w.get(1).copied().unwrap_or("");
    let k: f64 = key.parse().unwrap_or(f64::NAN);
    if op == "audit" && digits(key) && key.len() <= 4 && k >= 1.0 && w.len() == 2 {
        return Some(BookCommand::Audit(Some(k - 1.0)));
    }
    if op != "strike" || !digits(key) || !is_safe_integer(k) || !(1.0..=4_294_967_295.0).contains(&k) || w.len() > 2 {
        return Some(BookCommand::Error(TOWN_USAGE));
    }
    Some(BookCommand::Strike(k))
}

/// `src/net/npcHallBook.js` `hallAuditLines(data, name)`: a line a town the audit names, or a line that none is.
pub fn hall_audit_lines(data: &Value, name: &dyn Fn(&Value) -> String) -> Vec<String> {
    let towns: Vec<&Value> =
        data["towns"].as_array().into_iter().flatten().filter(|t| super::util::truthy(t.get("audit"))).collect();
    if towns.is_empty() {
        let ignored = if data["ignored"].is_null() { "0".to_string() } else { text_of(data.get("ignored")) };
        return vec![format!("No town of this region is on the halls' audit list ({ignored} accounts ignored).")];
    }
    towns
        .iter()
        .map(|t| {
            let guilds =
                t["factions"].as_array().map(|f| f.iter().map(name).collect::<Vec<_>>().join(", ")).unwrap_or_default();
            format!(
                "Town {}: {}, {} witnesses - {}",
                text_of(t.get("key")),
                text_of(t.get("state")),
                text_of(t.get("witnesses")),
                if guilds.is_empty() { "no hall".into() } else { guilds }
            )
        })
        .collect()
}

/// `src/net/townEconBook.js` `townAuditLines(data, mapAt)`: a confirmed town a line, FALSE where this client's map holds
/// another town at that pixel; `mapAt(px, py)` the map id here, or None.
pub fn town_audit_lines(data: &Value, map_at: &dyn Fn(&Value, &Value) -> Option<f64>) -> Vec<String> {
    let towns = data["towns"].as_array().map_or(&[][..], |v| v.as_slice());
    if towns.is_empty() {
        return vec!["No town of this region is confirmed in the registry.".into()];
    }
    let mut lines: Vec<String> = towns
        .iter()
        .map(|t| {
            let own = match map_at(&t["px"], &t["py"]) {
                None => "no town here at that pixel".to_string(),
                Some(here) => {
                    let h = f64::from(crate::js::to_uint32(here));
                    if t["map"].as_f64() == Some(h) {
                        "the town here".into()
                    } else {
                        format!("FALSE - the town here is {}", crate::js::num_str(h))
                    }
                }
            };
            let by = t["by"]
                .as_array()
                .map(|b| {
                    b.iter()
                        .map(|x| if x.is_null() { String::new() } else { text_of(Some(x)) })
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            format!(
                "Town {} at {},{} (location {}): {own}; confirmed by {}",
                text_of(t.get("map")),
                text_of(t.get("px")),
                text_of(t.get("py")),
                text_of(t.get("location")),
                if by.is_empty() { "nobody kept".into() } else { by }
            )
        })
        .collect();
    if data["more"] == true {
        let page = super::util::number(data.get("page"));
        let p = if page.is_nan() || page == 0.0 { 0.0 } else { page };
        lines.push(format!("More confirmed towns of this region: /town audit {}", super::util::js_string(p + 2.0)));
    }
    lines
}

/// A request id of a prefix and fifteen base-36 digits, one a random byte (`x % 36`): `src/net/noticeBook.js` `mintNoticeRid`
/// ('n') and `src/net/writBook.js` `mintWritRid` ('w').
pub fn rid36(prefix: char, bytes: &[u8; 15]) -> String {
    let mut s = String::from(prefix);
    for b in bytes {
        s.push(char::from_digit(u32::from(b % 36), 36).unwrap_or('0'));
    }
    s
}

/// Random bytes as lower-case hex: `src/net/renownTracker.js` `renownRid` (8 bytes) and `src/net/npcRollTracker.js` `rollRid` (12).
pub fn hex_rid(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
