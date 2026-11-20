//! src/scenes/travelViewMarks.js's rules: a quest mark's words on the overworld.

/// `QUEST_OW_TITLE_MAX`: a mark's title's most UTF-16 units before it is cut at a word.
pub const QUEST_OW_TITLE_MAX: usize = 40;

/// `questMarkWords`: a quest mark's label (its first quest's title, else the mark's label, cut at a word with an
/// ellipsis past `QUEST_OW_TITLE_MAX`, and how many more quests) and its sub line (the distance, and what is left).
pub fn quest_mark_words(first_title: &str, label: &str, more: usize, left: &str, distance: &str) -> (String, String) {
    let title = if first_title.is_empty() { label } else { first_title };
    let units: Vec<u16> = title.encode_utf16().collect();
    let title = if units.len() > QUEST_OW_TITLE_MAX {
        let cut = String::from_utf16_lossy(&units[..QUEST_OW_TITLE_MAX - 1]);
        format!("{}\u{2026}", trim_last_word(&cut))
    } else {
        title.to_string()
    };
    let more = if more > 0 { format!(" (+{more})") } else { String::new() };
    let sub = if left.is_empty() { distance.to_string() } else { format!("{distance} \u{b7} {left}") };
    (format!("{title}{more}"), sub)
}

/// `s.replace(/\s+\S*$/, '')`: the last whitespace run and the partial word after it taken off.
fn trim_last_word(s: &str) -> &str {
    let tail = s.trim_end_matches(|c: char| !c.is_whitespace());
    if tail.len() == s.len() && !s.ends_with(char::is_whitespace) {
        return s;
    }
    let head = tail.trim_end_matches(char::is_whitespace);
    if head.len() == tail.len() {
        s
    } else {
        head
    }
}
