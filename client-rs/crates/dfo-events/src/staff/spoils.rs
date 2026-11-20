//! A staff event's reward (`src/systems/staffEventSpoils.js`): the drop table, the pool's key, the words, the gold and
//! whether a receipt's claims are an event's. The pieces are rolled by the loot ladder, which the Rust client does not
//! mint; the gold is the seed's first draw, so it is here.

use serde_json::Value;

use crate::js::round;
use crate::raid::spoils::spoils_level;
use crate::raid::util::Mulberry;

pub const STAFF_SPOILS_GOLD_PER_LEVEL: f64 = 100.0;
/// The source each piece is laddered at: kind, tier, luck.
pub const STAFF_SPOILS_SOURCE: (&str, f64, f64) = ("pile", 16.0, 50.0);
/// Every earner's pieces, each its least tier.
pub const STAFF_SPOILS_EVERYONE: [&str; 1] = ["magic"];
/// The pieces more for a place on the board.
pub const STAFF_SPOILS_TOP: [&str; 1] = ["rare"];
/// First place's piece: Legendary this share of the time, else at least this.
pub const STAFF_SPOILS_FIRST: (f64, &str) = (0.1, "rare");
pub const STAFF_SPOILS_GRANTED: &str = "Your reward for the fight is in your pack.";

/// `staffSpoilsDay(id)`: the receipt's day as the pool keys it spent.
pub fn staff_spoils_day(id: &str) -> String {
    format!("sev:{id}")
}

/// `rollStaffSpoils(seed, level, rank).gold`: a level's gold, the seed's first draw varying it a fifth either way.
pub fn staff_spoils_gold(seed: f64, level: f64) -> f64 {
    let mut rolls = Mulberry::new(seed);
    round(STAFF_SPOILS_GOLD_PER_LEVEL * spoils_level(level) * (0.8 + 0.4 * rolls.draw()))
}

/// `staffClaims`: are a receipt's claims a staff event's (they name its id, a text)?
pub fn staff_claims(c: &Value) -> bool {
    c.get("v").is_some_and(Value::is_string)
}
