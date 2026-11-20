//! The drought (`src/systems/loot/lootDrought.js`): every eligible piece taken below Legendary adds one; a Legendary
//! taken empties it; the Legendary threshold is multiplied by a step every `DROUGHT_STEP` pieces, at most
//! `DROUGHT_MAX_MULT` times. The count is the character's state ([`Drought`]), saved under `DROUGHT_SAVE_VENDOR`.

use dfo_items::Item;
use serde_json::{json, Value};

use crate::level_gate::drought_held;
use crate::rarity::{is_garment, rarity_rank, Ladder};

pub const DROUGHT_STEP: f64 = 25.0;
pub const DROUGHT_STEP_MULT: f64 = 0.2;
pub const DROUGHT_MAX_MULT: f64 = 3.0;
/// A counter's ceiling.
pub const DROUGHT_MAX: f64 = 100_000.0;
/// The finder's name.
pub const DROUGHT: &str = "lootDrought";
/// The save's slot.
pub const DROUGHT_SAVE_VENDOR: &str = "LootDrought";

/// `droughtMult(d)`: the Legendary threshold's multiplier at a drought.
pub fn drought_mult(d: f64) -> f64 {
    let d = if d.is_nan() { 0.0 } else { d };
    DROUGHT_MAX_MULT.min(1.0 + DROUGHT_STEP_MULT * (d.max(0.0) / DROUGHT_STEP).floor())
}

/// `validDroughtRecord(r)`: a whole count of none or more (past the ceiling, the ceiling), else 0.
pub fn valid_drought_record(r: &Value) -> f64 {
    match r.get("drought").and_then(Value::as_f64) {
        Some(d) if d.fract() == 0.0 && d.abs() <= 9_007_199_254_740_991.0 && d >= 0.0 => d.min(DROUGHT_MAX),
        _ => 0.0,
    }
}

/// A character's drought.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drought {
    pub count: f64,
}

impl Drought {
    /// The finder's word (`registerLegendaryFind(DROUGHT, ...)`): the multiplier with the ladder on, else 1.
    pub fn finder(&self, ladder: &Ladder) -> f64 {
        if ladder.on {
            drought_mult(self.count)
        } else {
            1.0
        }
    }

    /// `noteTaken(item)`: a piece a door rolled, taken for the first time - its mark cleared, the drought one more
    /// below Legendary, emptied at Legendary or better. Answers whether it counted.
    pub fn note_taken(&mut self, ladder: &Ladder, item: &mut Item) -> bool {
        if !item.is_true("untaken") {
            return false;
        }
        item.0.shift_remove("untaken");
        if !ladder.on {
            return false;
        }
        if is_garment(item) && ladder.legendaries_for(item).is_empty() {
            return false;
        }
        let rank = rarity_rank(item);
        if drought_held(ladder.roller_level) && rank < 3 {
            return false;
        }
        self.count = if rank >= 3 { 0.0 } else { DROUGHT_MAX.min(self.count + 1.0) };
        true
    }

    /// The save's record.
    pub fn save_data(&self) -> Value {
        json!({ "drought": crate::shared::js::number(self.count) })
    }

    /// The record a new save starts with.
    pub fn new_save_data() -> Value {
        json!({ "drought": 0 })
    }

    /// The count off a save's record.
    pub fn restore(r: &Value) -> Self {
        Drought { count: valid_drought_record(r) }
    }
}
