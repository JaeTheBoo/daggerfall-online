//! What an outcome pays, the client's half (`qlRewards.js`): the gold's factor, the tier's step, the reward's seed,
//! the gold still owed at the end and the standing moved. The three pieces of gear themselves are the item system's
//! roll ([`crate::World::roll_reward_choice`]): this crate hands it the seed, level, tier and named piece.

use serde_json::Value;

use super::sheets::{Named, Outcome};
use crate::table::QuestTables;

/// A pay's gold factor, whether it offers gear, and its step up the tier ladder (`PAY_PROFILES`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PayProfile {
    /// The gold factor.
    pub gold: f64,
    /// It offers a choice of gear.
    pub gear: bool,
    /// Its step up the tier's ladder.
    pub step: i64,
}

/// The bounds of an outcome's gold factor.
pub const OUTCOME_GOLD_MIN: f64 = 0.75;
/// See [`OUTCOME_GOLD_MIN`].
pub const OUTCOME_GOLD_MAX: f64 = 1.5;
/// How many pieces an outcome that pays gear offers.
pub const REWARD_CHOICES: usize = 3;

/// `payProfileOf`: an unknown or missing pay pays as `none`.
pub fn pay_profile_of(o: Option<&Outcome>) -> PayProfile {
    let p = |gold, gear, step| PayProfile { gold, gear, step };
    match o.and_then(|o| o.pay.as_deref()) {
        Some("standard") | Some("double") => p(1.0, true, 0),
        Some("lesser") => p(0.75, true, 0),
        Some("greater") => p(1.25, true, 1),
        _ => p(1.0, false, 0),
    }
}

/// `goldFactor`, bounded.
pub fn gold_factor(o: Option<&Outcome>) -> f64 {
    pay_profile_of(o)
        .gold
        .clamp(OUTCOME_GOLD_MIN, OUTCOME_GOLD_MAX)
}

/// `scaleGold`'s count: the count after, at least one coin (JS `Math.round`).
pub fn scaled_gold(before: i64, o: Option<&Outcome>) -> i64 {
    js_round(before.max(0) as f64 * gold_factor(o)).max(1)
}

fn js_round(x: f64) -> i64 {
    (x + 0.5).floor() as i64
}

/// `rewardTier`: the quest's tier stepped by the pay, 1 to 4.
pub fn reward_tier(tier: i64, o: Option<&Outcome>) -> i64 {
    (tier + pay_profile_of(o).step).clamp(1, 4)
}

/// `rewardSeed`: the quest's name, uid and start, FNV-1a over UTF-16 units (32 bits).
pub fn reward_seed(name: &str, uid: u64, start_time: f64) -> u32 {
    let s = format!("{name}|{uid}|{}", start_time.floor() as i64);
    let mut h: u32 = 0x811c_9dc5;
    for u in s.encode_utf16() {
        h ^= u32::from(u);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// The gold a GivePc paid (`{ base, factor, shares }`), kept until the quest's end settles it.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct PaidGold {
    /// The script's count.
    pub base: i64,
    /// The factor applied then.
    pub factor: f64,
    /// The party's shares it was split in.
    pub shares: i64,
}

/// `goldStillOwed`: what the settled outcome pays above what was paid (a share's worth), never less than 0.
pub fn gold_still_owed(paid: Option<&PaidGold>, o: Option<&Outcome>) -> i64 {
    let (Some(paid), Some(o)) = (paid, o) else {
        return 0;
    };
    if o.failure || o.pay.as_deref() == Some("none") || paid.base < 0 || !paid.factor.is_finite() {
        return 0;
    }
    let shares = paid.shares.max(1);
    let share = |f: f64| (js_round(paid.base as f64 * f).max(1) / shares).max(1);
    (share(gold_factor(Some(o))) - share(paid.factor)).max(0)
}

/// `factionIdOf`: a Quests-Factions individual row's faction id (p2 -1), else `None`.
pub fn faction_id_of(tables: &QuestTables, name: &str) -> Option<i32> {
    let t = tables.factions().ok()?;
    if !t.has_value(name) || t.int("p2", name).ok()? != -1 {
        return None;
    }
    t.int("p3", name).ok().filter(|&id| id > 0 && id != 10000)
}

/// `standingMovesOf`: `(factionId, name, amount)` for each faction the outcome names that the table knows.
pub fn standing_moves_of(tables: &QuestTables, o: &Outcome) -> Vec<(i32, String, i64)> {
    o.standing
        .0
        .iter()
        .filter_map(|(name, v)| {
            let amount = super::state::safe_int(Some(v)).filter(|&a| a != 0)?;
            Some((faction_id_of(tables, name)?, name.clone(), amount))
        })
        .collect()
}

/// What the item system rolls a choice from (`rollRewardChoice`'s arguments).
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct RewardRoll {
    /// `rewardSeed`.
    pub seed: u32,
    /// The player's level.
    pub level: i64,
    /// The reward's tier.
    pub tier: i64,
    /// The named piece, if the line's name is still to give.
    pub named: Option<Named>,
}

/// One piece offered (`{ item, tier, kind, named? }`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Piece {
    /// The item as the item system made it.
    pub item: Value,
    /// Its rarity.
    pub tier: String,
    /// `weapon`, `armor` or `jewel`.
    pub kind: String,
    /// The line's named piece.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub named: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gold_owed_above_what_was_paid() {
        let o = Outcome {
            pay: Some("greater".into()),
            ..Outcome::default()
        };
        let paid = PaidGold {
            base: 100,
            factor: 1.0,
            shares: 1,
        };
        assert_eq!(gold_still_owed(Some(&paid), Some(&o)), 25);
        assert_eq!(reward_tier(4, Some(&o)), 4);
        assert_eq!(scaled_gold(0, Some(&o)), 1);
        assert_eq!(reward_seed("", 0, 0.0), reward_seed("", 0, 0.4));
    }
}
