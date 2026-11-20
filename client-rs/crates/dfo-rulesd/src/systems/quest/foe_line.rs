//! `src/systems/quest/questFoeLine.js`: the plaque line under a quest foe's name ("Quest: <title>"), and the
//! journal's title for a quest (`questTitleOf`, src/ui/quest/questRail.js), which the line reads.
//!
//! A quest that has written no entry, has ended or has no display name says nothing.

use dfo_quest::text::{is_js_space, js_trim};
use dfo_quest::Quest;

/// What the line says before the quest's title.
pub const QUEST_FOE_PREFIX: &str = "Quest: ";

const KINDS: [&str; 10] =
    ["main", "side", "guild", "daedric", "faction", "miscellaneous", "misc", "holiday", "class", "racial"];
const WORDS: [&str; 5] = ["quest", "quests", "questline", "storyline", "story"];

fn word_at(s: &[char], at: usize, w: &str) -> Option<usize> {
    let n = w.chars().count();
    let got = s.get(at..at + n)?;
    got.iter().zip(w.chars()).all(|(a, b)| a.to_ascii_lowercase() == b).then_some(at + n)
}

fn spaces(s: &[char], mut at: usize) -> usize {
    while s.get(at).is_some_and(|c| is_js_space(*c)) {
        at += 1;
    }
    at
}

/// `QUEST_KIND_LABEL`'s match end: `^\s*(?:the\s+)?(?:main|...)[\s\-–]*(?:quest|...)\s*[:–—|\-•]\s*`, case-blind,
/// its alternatives tried in the regex's order (the `misc(?:ellaneous)?` greedy one longest first).
fn kind_label_end(s: &[char]) -> Option<usize> {
    let lead = spaces(s, 0);
    let mut starts = Vec::new();
    if let Some(t) = word_at(s, lead, "the") {
        let after = spaces(s, t);
        if after > t {
            // \s+ backtracks, but a kind word never starts with a space: only the full run can match.
            starts.push(after);
        }
    }
    starts.push(lead);
    for start in starts {
        for kind in KINDS {
            let Some(k) = word_at(s, start, kind) else { continue };
            let mut sep = k;
            while s.get(sep).is_some_and(|c| is_js_space(*c) || *c == '-' || *c == '–') {
                sep += 1;
            }
            for w in WORDS {
                let Some(e) = word_at(s, sep, w) else { continue };
                let p = spaces(s, e);
                if s.get(p).is_some_and(|c| matches!(c, ':' | '–' | '—' | '|' | '-' | '•')) {
                    return Some(spaces(s, p + 1));
                }
            }
        }
    }
    None
}

/// `questTitleOf`: the display name with any "Main Quest:" style label cut off (the whole name where nothing is left).
pub fn quest_title_of(name: Option<&str>) -> String {
    let raw = js_trim(name.unwrap_or(""));
    let chars: Vec<char> = raw.chars().collect();
    let cut: String = match kind_label_end(&chars) {
        Some(e) => chars[e..].iter().collect(),
        None => raw.to_string(),
    };
    let cut = js_trim(&cut);
    if cut.is_empty() {
        raw.to_string()
    } else {
        cut.to_string()
    }
}

/// `questFoeLine`: the line under a quest foe's name, given the quest its behaviour names and the foe's symbol.
pub fn quest_foe_line(quest: Option<&Quest>, target_symbol: &str) -> Option<String> {
    let quest = quest?;
    quest.resource(target_symbol)?.foe()?;
    if quest.log_messages().is_none_or(|l| l.is_empty()) {
        return None;
    }
    let title = quest_title_of(quest.display_name.as_deref());
    (!title.is_empty()).then(|| format!("{QUEST_FOE_PREFIX}{title}"))
}
