//! The Marks book's lines for a claim's strike and a find: src/net/marksBook.js `createMarksBook`'s `set`,
//! `strikeLine` and `findLine`, over the book's own state (`balance`, `open`, `today`). The words are PORTED
//! ELSEWHERE (dfo-netrest `side::marks_book`).

use dfo_items::js::to_number;
use dfo_netrest::side::marks_book::{text_capped, text_found, text_struck};
use serde_json::{json, Map, Value};

/// The book's state as the lines read and write it: the balance (null unknown), whether Marks is open, and the day's
/// counts (`today`, null or an object).
#[derive(Clone, Debug, PartialEq)]
pub struct MarksState {
    pub balance: Value,
    pub open: Value,
    pub today: Value,
}

fn safe_int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0)
}

/// `{ ...(state.today ?? {}), ...more }`.
fn today_with(today: &Value, more: &[(&str, Value)]) -> Value {
    let mut m = match today {
        Value::Object(m) => m.clone(),
        _ => Map::new(),
    };
    for (k, v) in more {
        m.insert((*k).into(), v.clone());
    }
    Value::Object(m)
}

/// `MARKS_TEXT.cappedStar()`.
pub fn text_capped_star() -> String {
    format!(
        "No silver for this star. You've reached today's limit of {} silver.",
        dfo_economy::js::locale_en(dfo_netrest::side::marks_book::MARKS_COMBAT_PER_DAY)
    )
}

impl MarksState {
    /// `set(balance)`: a whole balance answered opens the book.
    pub fn set(&mut self, balance: Option<&Value>) {
        if let Some(b) = safe_int(balance) {
            self.balance = json!(b);
            self.open = json!(true);
        }
    }

    /// `strikeLine(marks, kind)`: the line a gate claim's `marks` says, or none.
    pub fn strike_line(&mut self, marks: &Value, kind: &str) -> Option<String> {
        if !marks.is_object() {
            return None;
        }
        self.set(marks.get("balance"));
        let combat = marks.get("combat");
        if safe_int(combat.and_then(|c| c.get("earned"))).is_some() {
            let c = combat.unwrap_or(&Value::Null);
            let max = c.get("max").cloned().unwrap_or(Value::Null);
            self.today = today_with(&self.today, &[("combat", c["earned"].clone()), ("combatMax", max)]);
        }
        let struck = to_number(marks.get("struck"));
        if struck > 0.0 {
            return Some(text_struck(struck, to_number(marks.get("balance"))));
        }
        if marks.get("why").and_then(Value::as_str) != Some("cap") {
            return None;
        }
        Some(match kind {
            "raid" => text_capped("town"),
            "serpent" => text_capped("serpent"),
            "eg" => text_capped("Redoubt"),
            "star" => text_capped_star(),
            _ => text_capped("breach"),
        })
    }

    /// `findLine(found, kind)`: a find's line, or none where it struck none; the balance and the day's count kept.
    pub fn find_line(&mut self, found: &Value, kind: &str) -> Option<String> {
        if !found.is_object() {
            return None;
        }
        self.set(found.get("balance"));
        let day = found.get("today");
        if let Some(n) = safe_int(day.and_then(|d| d.get("found"))) {
            let max = day.and_then(|d| d.get("max")).cloned().unwrap_or(Value::Null);
            let more = if kind == "gather" {
                [("gathered", json!(n)), ("gatherMax", max)]
            } else {
                [("found", json!(n)), ("findMax", max)]
            };
            self.today = today_with(&self.today, &more);
        }
        let struck = safe_int(found.get("struck")).filter(|s| *s > 0.0)?;
        Some(text_found(struck, safe_int(found.get("balance")), kind))
    }
}
