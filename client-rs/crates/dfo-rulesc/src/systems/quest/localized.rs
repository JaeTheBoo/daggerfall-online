//! src/systems/quest/localizedQuest.js: a quest's translation (`<NAME>-LOC.txt`) read into its display name and messages.
//!
//! Left out: parseLocalizedQuestText, localizedQuestDisplayName and localizedQuestMessage, the text manager's cache
//! and tables (the host's), which take this parse's answer.
//!
//! Full paths of the JS this module ports: `src/systems/quest/localizedQuest.js`.

use dfo_quest::table::Table;
use dfo_quest::text::{field_string_value, split_field};

use crate::js::{is_js_space, string_to_number, trim};

/// `QUEST_DOCUMENT`.
pub const QUEST_DOCUMENT: &str = "quest";

/// A translation's parse: its display name and its messages by id, in the file's order.
#[derive(Clone, Debug, PartialEq)]
pub struct LocalizedQuest {
    pub display_name: String,
    pub messages: Vec<(f64, String)>,
}

fn starts_ci(text: &str, prefix: &str) -> bool {
    let head: String = text.chars().take(prefix.chars().count()).collect();
    head.to_lowercase() == prefix
}

fn peek_message_end(lines: &[&str], line: usize) -> bool {
    match lines.get(line + 1) {
        None => true,
        Some(next) => next.contains(':') || next.starts_with('-') || trim(next).is_empty(),
    }
}

/// `/^\s*[+-]?\d+\s*$/`.
fn whole_number(s: &str) -> bool {
    let t = s.trim_matches(is_js_space);
    let d = t.strip_prefix(['+', '-']).unwrap_or(t);
    !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())
}

/// `parseLocalizedQuest(lines)`: `None` for no lines; the error is the JS's throw.
pub fn parse_localized_quest(lines: &[&str], table: &Table) -> Result<Option<LocalizedQuest>, String> {
    if lines.is_empty() {
        return Ok(None);
    }
    let e = |q: dfo_quest::text::QuestError| q.0;
    let mut display_name = String::new();
    let mut messages: Vec<(f64, String)> = Vec::new();
    let (mut in_qrc, mut in_qbn) = (false, false);
    let mut i = 0;
    while i < lines.len() {
        let text = trim(lines[i]);
        if text.is_empty() || text.starts_with('-') || starts_ci(text, "quest:") {
            i += 1;
            continue;
        }
        if starts_ci(text, "displayname:") {
            display_name = field_string_value(text).map_err(e)?;
            i += 1;
            continue;
        }
        if starts_ci(text, "qrc:") {
            in_qrc = true;
        } else if starts_ci(text, "qbn:") {
            in_qbn = true;
        }
        if !in_qrc || in_qbn {
            i += 1;
            continue;
        }
        let parts = split_field(lines[i], Some(2)).map_err(e)?;
        if !table.has_value(&parts[0]) {
            i += 1;
            continue;
        }
        let id = if parts[1].starts_with('[') && parts[1].ends_with(']') {
            let id = table.int("id", &parts[0]).map_err(e)?;
            if id == -1 {
                return Err(format!(
                    "Could not parse localized quest message ID '{id}' to an int. Expected message ID value."
                ));
            }
            f64::from(id)
        } else {
            if !whole_number(&parts[1]) {
                return Err(format!(
                    "Could not parse localized quest message ID '{}' to an int. Expected message ID value.",
                    parts[1]
                ));
            }
            string_to_number(&parts[1])
        };
        let mut body = String::new();
        while i + 1 < lines.len() {
            i += 1;
            let line = lines[i].trim_end_matches('\r');
            if line.is_empty() {
                if !peek_message_end(lines, i) {
                    body.push_str(" \n");
                    continue;
                }
                break;
            }
            body.push_str(line);
            body.push('\n');
        }
        if messages.iter().any(|(k, _)| *k == id) {
            return Err("An item with the same key has already been added.".into());
        }
        messages.push((id, body.trim_end_matches('\n').to_string()));
        i += 1;
    }
    Ok(Some(LocalizedQuest { display_name, messages }))
}
