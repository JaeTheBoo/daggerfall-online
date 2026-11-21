//! The page's one door to a realm act (src/systems/realmActs.js): the words an act's answer reads in, and the queue
//! that holds one act at a time and every act after a timeout until its late answer lands. Each act's own rule and
//! refusal are the crates that port them (dfo-sheet's level-up, dfo-magic's spells ...); the home's session sends.

use crate::js::{is_js_space, utf16_len};
use std::collections::BTreeSet;

/// src/net/realm/actKinds.js `ACT_NOT_KEPT`: the home's short answers that say an act was not kept.
pub const ACT_NOT_KEPT: [&str; 13] = [
    "hello", "shape", "held", "leaving", "busy", "judge", "error", "save", "size", "unkept", "unlanded", "again",
    "sheet",
];
/// `SET_FIRST`: the acts that move a skill; their caller shows what they moved.
pub const SET_FIRST: [&str; 3] = ["raise", "train", "lesson"];

/// The act's words.
pub mod text {
    pub const AWAY: &str = "The realm did not answer. Try again in a moment.";
    pub const MONEY_WAIT: &str = "The realm has not answered yet. Wait before you try again.";
    pub const SEAT: &str = "You must be there to do that.";
    pub const WAITING: &str = "The realm has not answered yet.";
    pub const REFUSED: &str = "The realm refused this change. Try again later.";
    pub const NO_SHEET: &str = "The realm has not read this hall's prices yet. Try again in a few minutes.";
    pub const PARTLY: &str = "The realm made this change, but part of it could not be applied.";
    pub const ONE: &str = "Wait for the realm to answer your last change.";
    /// `actAskingText()`: the pressed act's own line while it waits.
    pub const ASKING: &str = "Asking the realm...";
}

/// The acts whose page refusal is the rule's own check (`ACT_REFUSALS` other than `() => null`); every other act
/// the window checked before it asked, or the server refuses in its own words.
pub const RULE_REFUSALS: [&str; 13] = [
    "master",
    "arcanePath",
    "martialPath",
    "specReset",
    "skillSwap",
    "levelUp",
    "oghma",
    "spellBuy",
    "spellMake",
    "spellEdit",
    "raise",
    "train",
    "lesson",
];

/// `wordsOf(why)`: the server's why when it is words a player can read (at most 200 units, two words at least).
pub fn words_of(why: Option<&str>) -> Option<&str> {
    let w = why?;
    if utf16_len(w) > 200 {
        return None;
    }
    let c: Vec<char> = w.chars().collect();
    let words = (0..c.len()).any(|i| {
        !is_js_space(c[i]) && {
            let mut j = i + 1;
            while j < c.len() && is_js_space(c[j]) {
                j += 1;
            }
            j > i + 1 && j < c.len()
        }
    });
    words.then_some(w)
}

/// `codeText(why, money)`: the page's line for a short code.
pub fn code_text(why: Option<&str>, money: bool) -> &'static str {
    match why {
        Some("timeout") if money => text::MONEY_WAIT,
        Some("timeout") => text::WAITING,
        Some("unanswered") => text::ONE,
        Some("seat") => text::SEAT,
        Some("sheet") => text::NO_SHEET,
        Some(w) if w == "offline" || ACT_NOT_KEPT.contains(&w) => text::AWAY,
        _ => text::REFUSED,
    }
}

/// A refusal's line: the rule's own refusal (`rule`), else the server's words, else the code's line.
pub fn refusal_text(rule: Option<String>, why: Option<&str>, money: bool) -> String {
    rule.or_else(|| words_of(why).map(String::from)).unwrap_or_else(|| code_text(why, money).into())
}

/// What `doAct` does with an ask through a home.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Send it to the home, under this key.
    Send(String),
    /// The same act already waits: its answer is this one's.
    Same(String),
    /// Refused: another act waits, or a timed-out one has not been answered ([`text::ONE`]).
    One,
}

/// The acts asked and not answered, and those that timed out until their late answer (`asked`, `unanswered`).
#[derive(Clone, Debug, Default)]
pub struct ActQueue {
    asked: BTreeSet<String>,
    unanswered: BTreeSet<u64>,
    next: u64,
    keys: Vec<(u64, String)>,
}

impl ActQueue {
    /// `doAct`'s gate for act `k` with its arguments' JSON `args`.
    pub fn ask(&mut self, k: &str, args: &str) -> Ask {
        let key = format!("{k}:{args}");
        if self.asked.contains(&key) {
            return Ask::Same(key);
        }
        if !self.asked.is_empty() || !self.unanswered.is_empty() {
            return Ask::One;
        }
        self.asked.insert(key.clone());
        Ask::Send(key)
    }
    /// The ask under `key` was settled on time: `timeout` when its answer was the timeout. Answers a ticket a late
    /// answer clears ([`ActQueue::late`]), for a timeout.
    pub fn settled(&mut self, key: &str, timeout: bool) -> Option<u64> {
        self.asked.remove(key);
        if !timeout {
            return None;
        }
        self.next += 1;
        self.unanswered.insert(self.next);
        self.keys.push((self.next, key.into()));
        Some(self.next)
    }
    /// A timed-out act's late answer came.
    pub fn late(&mut self, ticket: u64) {
        self.unanswered.remove(&ticket);
        self.keys.retain(|(t, _)| *t != ticket);
    }
    /// `actWaiting()`: an act waits on its answer, or on a late one while the session stands (`lost` false).
    pub fn waiting(&self, lost: bool) -> bool {
        !self.asked.is_empty() || (!self.unanswered.is_empty() && !lost)
    }
    /// `setActHome`: a new session forgets every ask.
    pub fn clear(&mut self) {
        *self = ActQueue::default();
    }
}
