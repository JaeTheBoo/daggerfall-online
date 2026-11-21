//! The Ketchmaster's hold, ported from `src/systems/ketch/ketchSpoils.js`: the share's numbers, the Pellets a downed
//! construct lays and their voyage cap, the spoils pool's keys and words, and the share's gold. The share's pieces,
//! guns and Gilded are rolled by the loot ladder (`src/systems/loot/lootRarity.js`, `src/systems/gate/gateSpoils.js`), which this crate does not hold.

use super::kit::{int32, SeededRng};
use crate::js::round;

/// Gold a level of the member's, before the seed's variation.
pub const KT_SPOILS_GOLD_PER_LEVEL: f64 = 450.0;
/// The first piece is Legendary this share of the time, else Rare.
pub const KT_SPOILS_LEGENDARY: f64 = 0.25;
/// The Pellets the Ketch's foundry pays, always: `(min, max)`.
pub const KT_SPOILS_PELLETS: (f64, f64) = (20.0, 40.0);
/// A construct's Pellets: its kind, `min`, `max` and the chance `p` it drops any.
pub const KT_CONSTRUCT_PELLETS: [(&str, f64, f64, f64); 6] = [
    ("sphere", 2.0, 4.0, 1.0),
    ("sentry", 3.0, 5.0, 1.0),
    ("spider", 1.0, 1.0, 0.35),
    ("warden", 8.0, 12.0, 1.0),
    ("captain", 10.0, 15.0, 1.0),
    ("tonal", 15.0, 25.0, 1.0),
];
/// The most construct Pellets a voyage pays.
pub const KT_CONSTRUCT_PELLETS_MAX: f64 = 90.0;
/// The bosses pay their own, outside the cap.
pub const KT_PELLETS_OWN: [&str; 3] = ["warden", "captain", "tonal"];
/// The device's tally of a voyage's capped Pellets.
pub const KT_PELLETS_KEY: &str = "ketch.pellets";
/// The guns' chances, each its own draw.
pub const KT_THUNDERLOCK_CHANCE: f64 = 1.0 / 10.0;
pub const KT_PISTOLET_CHANCE: f64 = 1.0 / 8.0;
/// The spoils pool's two keys: the store, and the receipts spent.
pub const KT_SPOILS_KEYS: (&str, &str) = ("kt.spoils", "kt.spoilsDay");
pub const KT_SPOILS_RECORDS_MAX: f64 = 8.0;
/// `KT_SPOILS_TEXT`: the chest opened, the share packed, the rest gathered.
pub const KT_SPOILS_TEXT: [(&str, &str); 3] = [
    ("spilled", "The chest opens. Your share spills onto the floor."),
    ("granted", "Your share of the Ketchmaster's hold is in your pack."),
    ("gathered", "The rest of your share is in your pack."),
];
/// The pool's sentinel for the gathered word.
pub const KT_SPOILS_GATHERED: &str = "\u{0}ketch.spoils.gathered";

/// What construct `kind`'s `rolled` Pellets pay with `given` of the cap already paid: `(n, given after)`.
pub fn ketch_pellets_due(kind: &str, rolled: f64, given: f64) -> (f64, f64) {
    let r = int32(rolled).max(0.0);
    let g = int32(given).max(0.0);
    if KT_PELLETS_OWN.contains(&kind) {
        return (r, g);
    }
    let n = r.min((KT_CONSTRUCT_PELLETS_MAX - g).max(0.0));
    (n, g + n)
}

/// How many Pellets construct `kind` drops, drawing from `rolls` (`Math.random` in the page): 0 for none or an unknown
/// kind.
pub fn ketch_construct_pellets(kind: &str, rolls: &mut impl FnMut() -> f64) -> f64 {
    let Some(&(_, min, max, p)) = KT_CONSTRUCT_PELLETS.iter().find(|c| c.0 == kind) else { return 0.0 };
    if !(rolls() < p) {
        return 0.0;
    }
    min + (rolls() * (max - min + 1.0)).floor()
}

/// A receipt as the pool keys it spent: `kt:<voyage>.<ship>`.
pub fn ketch_spoils_day(d: &str, o: &str) -> String {
    format!("kt:{d}.{o}")
}

/// The voyage and ship a spent key names, or None.
pub fn ketch_spoils_of(day: &str) -> Option<(f64, String)> {
    let (d, o) = day.strip_prefix("kt:")?.split_once('.')?;
    if d.is_empty() || d.len() > 10 || !d.bytes().all(|b| b.is_ascii_digit()) || !super::kit::hex_of(o, 16) {
        return None;
    }
    Some((d.parse().ok()?, o.to_string()))
}

/// The share's gold for one member (`rollKetchSpoils(seed, level).gold`): the seed's first draw varies it a fifth
/// either way.
pub fn ketch_spoils_gold(seed: f64, level: f64) -> f64 {
    spoils_gold(KT_SPOILS_GOLD_PER_LEVEL, seed, level)
}

/// The events' shared gold roll: `round(per * lv * (0.8 + 0.4 * seededRng(seed >>> 0)()))`, `lv` at least 1.
pub fn spoils_gold(per: f64, seed: f64, level: f64) -> f64 {
    let mut rolls = SeededRng::new(crate::js::to_uint32(seed));
    let lv = if level.is_nan() || level == 0.0 { 1.0 } else { level.floor().max(1.0) };
    round(per * lv * (0.8 + 0.4 * rolls.next_f64()))
}
