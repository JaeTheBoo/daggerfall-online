//! The two tiles beside the Renown bar (`src/ui/hud/hudAdvance.js`): what they count (the skills ready, the
//! Firmament's stars not placed), their words, when the Firmament's book is asked again, and how far out they stand
//! clear of the hotbar. The tiles' frames, presses and hover cards are the drawing thread's.

use serde_json::Value;

use crate::js::{max, to_int32, to_number};
use dfo_powers::firmament::law::points_left;

/// The fewest milliseconds between two reads of the book.
pub const ASK_EVERY_MS: f64 = 15_000.0;
/// The pause page a press on the stars opens.
pub const FIRM_PAGE: &str = "firmament";
/// The tiles' air past each end of the Renown row.
pub const ADV_GAP: f64 = 10.0;

pub const SKILL_TITLE: &str = "Skills ready";
pub const STARS_TITLE: &str = "Firmament stars";
pub const STARS_GO: &str = "Click to open your Firmament.";
pub const STARS_NO_DOOR: &str = "Open it from the Growth tab of the pause menu.";

/// `ADV_WORDS.skillLine(n)`.
pub fn skill_line(n: f64) -> String {
    let n_s = crate::js::number_to_string(n);
    let one = n == 1.0;
    format!(
        "{} earned a rise. Rest to raise {}.",
        if one { "One skill has".to_string() } else { format!("{n_s} skills have") },
        if one { "it" } else { "them" }
    )
}

/// `ADV_WORDS.starsLine(stars, craft)`.
pub fn stars_line(stars: f64, craft: f64) -> String {
    let mut parts = Vec::new();
    let n = crate::js::number_to_string;
    if stars > 0.0 {
        parts.push(format!("{} {}", n(stars), if stars == 1.0 { "star" } else { "stars" }));
    }
    if craft > 0.0 {
        parts.push(format!("{} craft {}", n(craft), if craft == 1.0 { "point" } else { "points" }));
    }
    format!("You have {} not yet placed in your Firmament.", parts.join(" and "))
}

/// The stars and craft points not placed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Unplaced {
    pub stars: f64,
    pub craft: f64,
}

/// `unplacedStars(state)`: the purses less the tree in force (the keys being sent, else the tree's), or None while
/// the book is not open or its keys are neither a list nor a string (the JS throws and draws no line).
pub fn unplaced_stars(state: &Value) -> Option<Unplaced> {
    if state.get("open") != Some(&Value::Bool(true)) {
        return None;
    }
    fn pick(v: Option<&Value>) -> Option<&Value> {
        v.filter(|k| !k.is_null())
    }
    let keys_v = pick(state.get("sending").and_then(|s| s.get("keys")))
        .or_else(|| pick(state.get("tree").and_then(|s| s.get("keys"))));
    // firmCostOf's `for...of`: a list walks its keys, a string its letters, and anything else throws (no line drawn)
    let keys: Vec<String> = match keys_v {
        None => Vec::new(),
        Some(Value::Array(a)) => a.iter().map(crate::js::value_to_string).collect(),
        Some(Value::String(t)) => t.chars().map(String::from).collect(),
        Some(_) => return None,
    };
    let or0 = |v: Option<&Value>| {
        let x = to_number(v);
        if x.is_nan() {
            0.0
        } else {
            x
        }
    };
    let left = points_left(&keys, or0(state.get("stars")), or0(state.get("craft")));
    Some(Unplaced {
        stars: max(0.0, f64::from(to_int32(left.stars))),
        craft: max(0.0, f64::from(to_int32(left.craft))),
    })
}

/// `askBookWhenDue`'s memory: when the book was last asked and the Renown level then.
#[derive(Debug, Clone, PartialEq)]
pub struct AskClock {
    asked_at: f64,
    asked_level: Option<f64>,
}

impl Default for AskClock {
    fn default() -> Self {
        Self { asked_at: f64::NEG_INFINITY, asked_level: None }
    }
}

/// What askBookWhenDue reads of the book.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BookSeen {
    /// The book exists and can read.
    pub readable: bool,
    /// A save of its tree is on its way.
    pub sending: bool,
    /// Its state's `open` is null or absent: never read.
    pub unread: bool,
}

impl AskClock {
    /// `askBookWhenDue(book, level, now)`: whether to ask the book now - once, and again when the Renown level seen
    /// rose, never twice in ASK_EVERY_MS.
    pub fn ask_when_due(&mut self, book: BookSeen, level: Option<f64>, now: f64) -> bool {
        if !book.readable || book.sending {
            return false;
        }
        if now - self.asked_at < ASK_EVERY_MS {
            return false;
        }
        let unread = book.unread && self.asked_level.is_none();
        let rose = matches!((level, self.asked_level), (Some(l), Some(a)) if l > a);
        if !unread && !rose {
            if self.asked_level.is_none() && level.is_some() {
                self.asked_level = level;
            }
            return false;
        }
        self.asked_at = now;
        self.asked_level = Some(level.or(self.asked_level).unwrap_or(0.0));
        true
    }
}

/// A screen rectangle's left and right edges and width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    pub left: f64,
    pub right: f64,
    pub width: f64,
}

/// `advanceReach(row, bar, scale)`: how far past each end of the Renown row a tile stands, in the row's own pixels -
/// ADV_GAP, or past the hotbar's end where the hotbar is wider.
pub fn advance_reach(row: Option<Span>, bar: Option<Span>, scale: f64) -> (f64, f64) {
    let k = if scale > 0.0 { scale } else { 1.0 };
    match (row, bar) {
        (Some(r), Some(b)) if b.width > 0.0 => (
            max(ADV_GAP, ((r.left - b.left) / k).ceil() + ADV_GAP),
            max(ADV_GAP, ((b.right - r.right) / k).ceil() + ADV_GAP),
        ),
        _ => (ADV_GAP, ADV_GAP),
    }
}
