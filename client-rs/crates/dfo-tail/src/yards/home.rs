//! A home's yard as `src/scenes/homeYards.js` words and lights it: the decorator's refusals, the lamps' bounds and a
//! lamp's flicker slot. The lot's geometry (`yardLot`, `yardWhyNot`, the foot and the roads) is the host's: it reads
//! the town's built models, and `notes/yards.md` lists it as the client's own measure.

use crate::decor::{DECOR_YARD_CAP, DECOR_YARD_HIGH_WHY};

pub const YARD_OFF_LOT: &str = "Outside your lot. Keep it within the marked edge.";
pub const YARD_IN_HOUSE: &str = "That is inside your house. Place it in the yard around it.";
pub const YARD_ON_OTHER: &str = "That is another building's ground.";
pub const YARD_IN_HALL: &str = "That is inside the hall. Place it in the hall's yard around it.";
pub const YARD_ON_ROAD: &str = "That is the road. Keep the street and its paths clear.";
pub const YARD_TOO_HIGH: &str = DECOR_YARD_HIGH_WHY;
/// `YARD_FULL`: "Your yard already holds 60 pieces."
pub fn yard_full() -> String {
    format!("Your yard already holds {DECOR_YARD_CAP} pieces.")
}
/// `YARD_HALL_FULL`.
pub fn yard_hall_full() -> String {
    format!("The hall's yard already holds {DECOR_YARD_CAP} pieces.")
}
/// `YARD_FREE_HIGH`: how high a piece free of its house may stand.
pub const YARD_FREE_HIGH: f64 = 4.0;
pub const YARD_MIN_ANGLE: f64 = 1.0 / 300.0;
pub const YARD_MARGIN: f64 = 6.0;
pub const YARD_NEAR: f64 = 2.0;
pub const YARD_MARK_HIGH: f64 = 1.0;
pub const YARD_SYNC_S: f64 = 0.5;
pub const YARD_MERGES_A_FRAME: f64 = 1.0;
pub const YARD_STAND_BUDGET_MS: f64 = 3.0;
pub const YARD_EDGE_PAD: f64 = 0.05;
pub const YARD_FOOT_CELL: f64 = 0.4;
pub const YARD_ROOF_Y: f64 = 2.0;
pub const YARD_DECK_SLACK: f64 = 0.05;
pub const YARD_STOREY_RISE: f64 = 1.0;
pub const YARD_DECK_MIN: f64 = 4.0;
pub const YARD_BORDER_CELL: f64 = 0.5;
pub const YARD_BORDER_TOL: f64 = 0.4;
/// `YARD_CANDLE_RECORDS`: TEXTURE.210 records a yard lights as the candle it is.
pub const YARD_CANDLE_RECORDS: [f64; 7] = [2.0, 3.0, 4.0, 5.0, 9.0, 11.0, 21.0];
/// How many of a yard's lamps light.
pub const YARD_LAMPS_MAX: usize = 8;
/// `yardLampSlot(id)`: the town's flicker slot a lamp takes, FNV-1a of its piece's id (UTF-16 units).
pub fn yard_lamp_slot(id: &str) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for u in id.encode_utf16() {
        h ^= u32::from(u);
        h = h.wrapping_mul(0x01000193);
    }
    h
}
