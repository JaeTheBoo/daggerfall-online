//! A dragon's hoard (`src/systems/dragon/dragonSpoils.js`): the gold, the pool's keys and the words. The pieces are
//! rolled by the loot ladder, which the Rust client does not mint; the gold is the seed's first draw, so it is here.

use crate::js::round;
use crate::raid::spoils::spoils_level;
use crate::raid::util::Mulberry;

pub const DRAGON_GOLD_PER_LEVEL: f64 = 180.0;
pub const DRAGON_SPOILS_LEGENDARY: f64 = 0.15;
/// A stander's share of the gold (`src/systems/serpent/serpentSpoils.js STOOD_GOLD`).
pub const STOOD_GOLD: f64 = 0.6;
pub const DRAGON_SPOILS_STORE_KEY: &str = "dragon4.spoils";
pub const DRAGON_SPOILS_DAY_KEY: &str = "dragon4.spoilsDay";
pub const DRAGON_SPOILS_RECORDS_MAX: f64 = 16.0;

/// `dragonSpoilsDay(w, p)`: its watch and place, or its watch for a receipt from before places.
pub fn dragon_spoils_day(w: f64, p: Option<f64>) -> String {
    use crate::js::num_str;
    match p {
        None => format!("dragon:{}", num_str(w)),
        Some(p) => format!("dragon:{}:{}", num_str(w), num_str(p)),
    }
}

/// `rollDragonSpoils(seed, level, earned).gold`: a level's gold, the seed's first draw varying it a fifth either way,
/// a stander's share for one who `stood`.
pub fn dragon_spoils_gold(seed: f64, level: f64, earned: &str) -> f64 {
    let mut rolls = Mulberry::new(seed);
    let dealt = earned != "stood";
    round(
        DRAGON_GOLD_PER_LEVEL * spoils_level(level) * (0.8 + 0.4 * rolls.draw()) * if dealt { 1.0 } else { STOOD_GOLD },
    )
}
