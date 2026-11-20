//! `src/systems/breachBook.js`: the first Deadlands Ember into a pack brings a copy of On the Burning Doors, once a
//! character. The record rides the save's mod data under `BreachBook`.

use serde_json::{json, Value};

/// The courier's line.
pub const BREACH_BOOK_TEXT: &str =
    "A Mages Guild courier finds you: 'On the Burning Doors', with the Guild's compliments.";
/// The save's slot for the record.
pub const BREACH_BOOK_SAVE_VENDOR: &str = "BreachBook";
/// The Sigil Stone's template (`src/systems/gate/gateSpoils.js` SIGIL_STONE_TEMPLATE).
const SIGIL_STONE_TEMPLATE: f64 = 570.0;

/// The record: whether this character has had the book.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BreachBook {
    pub given: bool,
}

impl BreachBook {
    /// `breachBookFor(item)`: for the first ember, asks `make_book` for the book and keeps the record when one came.
    pub fn book_for(&mut self, item: &Value, make_book: impl FnOnce() -> Option<Value>) -> Option<Value> {
        let sigil = item.get("templateIndex").and_then(Value::as_f64) == Some(SIGIL_STONE_TEMPLATE);
        if self.given || !sigil {
            return None;
        }
        let book = make_book();
        if book.is_some() {
            self.given = true;
        }
        book
    }
    /// The mod data's `newSaveData`.
    pub fn new_save_data() -> Value {
        json!({ "given": false })
    }
    /// The mod data's `getSaveData`.
    pub fn save_data(&self) -> Value {
        json!({ "given": self.given })
    }
    /// The mod data's `restoreSaveData`.
    pub fn restore(&mut self, r: &Value) {
        self.given = r.get("given") == Some(&Value::Bool(true));
    }
}
