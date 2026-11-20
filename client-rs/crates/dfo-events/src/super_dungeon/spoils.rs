//! The Brass Remnant's spoils, ported from `src/systems/superDungeon/sdSpoils.js`: the table's numbers, the words, the
//! spent key of a receipt, and the gold a fighter's share pays.
//!
//! The pieces (`rollSdSpoils`' items, `rareOrBetter`, `sdSpoilsList`) are rolled through the loot ladder, the sets,
//! the cards and the gems (systems/loot/*, src/systems/aetheric.js, src/systems/gilded.js, src/systems/bossCards.js, src/systems/gems.js), none of them in this
//! crate; only the gold, the roll's first draw, is here.

use super::brain::sd_rng;

/// Gold a level of the player's, before the seed's variation (0.8 to 1.2 of it).
pub const SD_SPOILS_GOLD_PER_LEVEL: f64 = 400.0;
/// The first piece is Legendary this share of the time, else Rare.
pub const SD_SPOILS_LEGENDARY: f64 = 0.25;
/// The source the two Rare-or-better pieces are laddered at: a boss, past the ladder's top tier, a lucky hand.
pub const SD_SPOILS_SOURCE: (bool, f64, f64) = (true, 24.0, 70.0);
/// The spoils pool's two keys, the Hour's own.
pub const SD_SPOILS_STORE_KEY: &str = "sd9.spoils";
pub const SD_SPOILS_DAY_KEY: &str = "sd9.spoilsDay";
/// The spoils the device keeps a crash's record of.
pub const SD_SPOILS_RECORDS_MAX: f64 = 8.0;
/// The words.
pub const SD_SPOILS_SPILLED: &str = "Your spoils spill across the arena floor.";
pub const SD_SPOILS_NONE: &str = "No spoils. Your part in the fight was too small.";
pub const SD_SPOILS_GATHERED: &str = "The spoils of the Last Moment are in your pack.";
pub const SD_SPOILS_GRANTED: &str = "Your share of the Brass Remnant's spoils is in your pack.";
pub const SD_SPOILS_RECOVERED: &str = "The Brass Remnant's spoils are in your pack.";

/// An Hour's receipt as the pool keys it spent: its slot.
pub fn sd_spoils_day(d: &str) -> String {
    format!("sd:{d}")
}
/// The slot a spent key names, or None.
pub fn sd_spoils_slot(day: &str) -> Option<f64> {
    let digits = day.strip_prefix("sd:")?;
    if digits.is_empty() || digits.len() > 9 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let s: f64 = digits.parse().ok()?;
    (s >= 1.0).then_some(s)
}
/// The gold one fighter's share pays: the seed's first draw (src/systems/wind/wind.js `seededRng`) varying
/// SD_SPOILS_GOLD_PER_LEVEL a level.
pub fn sd_spoils_gold(seed: f64, level: f64) -> f64 {
    let mut rolls = sd_rng(crate::js::to_uint32(seed));
    let lv = if level.is_nan() || level == 0.0 { 1.0 } else { level };
    let lv = lv.floor().max(1.0);
    crate::js::round(SD_SPOILS_GOLD_PER_LEVEL * lv * (0.8 + 0.4 * rolls()))
}
