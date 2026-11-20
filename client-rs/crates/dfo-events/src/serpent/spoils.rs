//! The serpent's hoard as the page reads it, ported from `src/systems/serpent/serpentSpoils.js` (the keys, the
//! words, the gold roll) and its sounds from `src/systems/serpent/serpentSounds.js`. The hoard's items are rolled on
//! the loot ladder and stay with the client's loot code.

use super::law::Boss;
use crate::js::round;
use crate::ketch::kit::SeededRng;
use crate::starfall::spoils::Cue;

pub const SERPENT_SPOILS_GOLD_PER_LEVEL: f64 = 160.0;
/// A stander's gold, of a dealer's.
pub const STOOD_GOLD: f64 = 0.6;
pub const SERPENT_SPOILS_LEGENDARY: f64 = 0.15;
/// The hoard's source: a boss's, its tier and luck.
pub const SERPENT_SPOILS_SOURCE: (bool, f64, f64) = (true, 18.0, 50.0);
pub const SERPENT_SPOILS_STORE_KEY: &str = "serpent1.spoils";
pub const SERPENT_SPOILS_DAY_KEY: &str = "serpent1.spoilsDay";
pub const SERPENT_SPOILS_RECORDS_MAX: f64 = 16.0;
pub fn serpent_spoils_day(d: f64) -> String {
    format!("serpent:{}", crate::js::num_str(d))
}
pub fn spoils_granted(boss: &Boss) -> String {
    format!("{}'s hoard is yours. It is in your pack.", boss.name)
}
pub const SPOILS_RECOVERED: &str = "A sea serpent's hoard is in your pack.";
pub fn spoils_kept(name: &str, boss: &Boss) -> String {
    let who = if name.is_empty() { "the one who fought it" } else { name };
    format!("{}'s hoard waits for {who}.", boss.name)
}
/// The hoard's gold: the roll's first draw, a stander's at `STOOD_GOLD`.
pub fn serpent_spoils_gold(seed: f64, level: f64, earned: &str) -> f64 {
    let mut rolls = SeededRng::new(crate::js::to_uint32(seed));
    let lv = (if level.is_nan() || level == 0.0 { 1.0 } else { level }).floor().max(1.0);
    let dealt = earned != "stood";
    round(SERPENT_SPOILS_GOLD_PER_LEVEL * lv * (0.8 + 0.4 * rolls.next_f64()) * if dealt { 1.0 } else { STOOD_GOLD })
}

/// The enemy rows whose voices it borrows.
pub const SERPENT_VOICE_ROWS: [(&str, f64); 2] = [("dreugh", 41.0), ("lamia", 42.0)];
const fn cue(clip: f64, pitch: f64, volume: f64, ref_distance: f64, max_distance: f64) -> Cue {
    Cue { clip, pitch, volume, ref_distance, max_distance }
}
/// The host's sound keys and what each plays (the dreugh's bark, the lamia's attack, the naval splashes' clips).
pub const SERPENT_SOUNDS: [(&str, Cue); 7] = [
    ("roar", cue(238.0, 0.42, 2.2, 60.0, 3200.0)),
    ("hiss", cue(242.0, 0.55, 1.6, 30.0, 1400.0)),
    ("bubbles", cue(114.0, 0.55, 1.8, 30.0, 1400.0)),
    ("breach", cue(342.0, 0.48, 2.3, 50.0, 2400.0)),
    ("lash", cue(342.0, 0.68, 1.9, 40.0, 1800.0)),
    ("splash", cue(346.0, 0.8, 1.3, 14.0, 700.0)),
    ("death", cue(238.0, 0.3, 2.6, 90.0, 4200.0)),
];
