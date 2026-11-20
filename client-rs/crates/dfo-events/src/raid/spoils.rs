//! A town's thanks (`src/systems/raidSpoils.js`): the gold, the pool's keys and the words. The pieces are rolled by the
//! loot ladder (`src/systems/gate/gateSpoils.js`, `src/systems/loot/lootRarity.js`), which the Rust client does not mint; the gold is the seed's first
//! draw, so it is here.

use crate::js::round;

use super::util::Mulberry;

pub const RAID_SPOILS_GOLD_PER_LEVEL: f64 = 80.0;
pub const RAID_HELD_GOLD_X: f64 = 1.5;
/// The source the Magic-or-better piece is laddered at: kind, tier, luck.
pub const RAID_SPOILS_SOURCE: (&str, f64, f64) = ("pile", 12.0, 50.0);
/// The spoils pool's two keys: the device's record and the receipts spent.
pub const RAID_SPOILS_STORE_KEY: &str = "raid4.spoils";
pub const RAID_SPOILS_DAY_KEY: &str = "raid4.spoilsDay";
pub const RAID_SPOILS_RECORDS_MAX: f64 = 32.0;
pub const RAID_SPOILS_GRANTED: &str = "The town's thanks are in your pack.";
pub const RAID_SPOILS_RECOVERED: &str = "A town's thanks are in your pack.";

/// `RAID_SPOILS_TEXT.kept(name)`: another character's thanks.
pub fn raid_spoils_kept(name: &str) -> String {
    format!("The town's thanks wait for {}.", if name.is_empty() { "the one who fought" } else { name })
}

/// `raidSpoilsDay(w)`: a raid's receipt as the pool keys it spent.
pub fn raid_spoils_day(w: &str) -> String {
    format!("raid:{w}")
}

/// `rollRaidSpoils(seed, level, party, held).gold`: a level's gold, the seed's first draw varying it a fifth either
/// way, half as much again for a town held.
pub fn raid_spoils_gold(seed: f64, level: f64, held: bool) -> f64 {
    let mut rolls = Mulberry::new(seed);
    let lv = spoils_level(level);
    round(RAID_SPOILS_GOLD_PER_LEVEL * lv * (0.8 + 0.4 * rolls.draw()) * if held { RAID_HELD_GOLD_X } else { 1.0 })
}

/// `Math.max(1, Math.floor(Number(level) || 1))`: the level a roll reads.
pub fn spoils_level(level: f64) -> f64 {
    let l = if level.is_nan() || level == 0.0 { 1.0 } else { level };
    1f64.max(l.floor())
}
