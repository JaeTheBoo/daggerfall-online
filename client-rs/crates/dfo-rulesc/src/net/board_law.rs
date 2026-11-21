//! The notice board's law, the page's half (`src/net/boardLaw.js`): a board's key, a note's id, what is new to a reader,
//! and the subject of a letter answering a note. The window's constants live in `dfo-ui-social::notices`.

use serde_json::Value;

use crate::net::v::{is_safe, len16, n, nullish};

/// `NOTES_LIVE_MAX`: the most notes a character keeps up on boards at once.
pub const NOTES_LIVE_MAX: usize = 3;
/// `BOARD_CACHE_MS`: how long a board read stands.
pub const BOARD_CACHE_MS: f64 = 60_000.0;
/// `GUILD_NOTES_LIVE_MAX`.
pub const GUILD_NOTES_LIVE_MAX: usize = 3;
/// `LETTER_SUBJECT_MAX` (src/net/letterLaw.js): a note's subject bound, and a reply's.
const LETTER_SUBJECT_MAX: usize = 60;

/// `boardKeyOk`: a whole number 0..2^32-1.
pub fn board_key_ok(k: Option<&Value>) -> bool {
    is_safe(k) && n(k).is_some_and(|x| (0.0..=4_294_967_295.0).contains(&x))
}

/// `NOTE_ID_RE`: 16 to 40 of `A-Za-z0-9_-`.
pub fn note_id_ok(id: &str) -> bool {
    (16..=40).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `noteIsNew`: a note posted after the reader last read the board (unix seconds; never read: every note).
pub fn note_is_new(note: Option<&Value>, seen_at: Option<&Value>) -> bool {
    let Some(at) = note.and_then(|x| x.get("at")).and_then(Value::as_f64).filter(|a| a.is_finite()) else {
        return false;
    };
    nullish(seen_at) || crate::js::gt(Some(&Value::from(at)), seen_at)
}

/// `unseenCount`: the notices and notes a reader has not seen.
pub fn unseen_count(board: Option<&Value>, seen_at: Option<&Value>) -> usize {
    let list = |k: &str| board.and_then(|b| b.get(k)).and_then(Value::as_array).cloned().unwrap_or_default();
    list("notices").iter().chain(list("notes").iter()).filter(|x| note_is_new(Some(x), seen_at)).count()
}

/// `noteReplySubject`: "Re: " and the note's subject, or the subject whole when it answers already or "Re: "
/// would carry it past the bound.
pub fn note_reply_subject(subject: Option<&Value>) -> String {
    let s = match subject {
        None | Some(Value::Null) => String::new(),
        Some(v) => crate::js::template_string(Some(v)),
    };
    let t = crate::js::trim(&s);
    if t.as_bytes().get(..3).is_some_and(|b| b.eq_ignore_ascii_case(b"re:")) {
        return s;
    }
    let re = format!("Re: {s}");
    if len16(&re) <= LETTER_SUBJECT_MAX {
        re
    } else {
        s
    }
}
