//! `src/net/renown.js`: the Renown curve, what a kill or a quest earns, the service's bounds and the words. `renownRate` is
//! dfo-trades' (`professions::law::renown_rate`) and `renownBonus` dfo-sheet's (`vitals::renown_bonus`); this crate
//! cannot reach either, so the rate is kept here privately for the sources that pass through it.

use crate::js::{is_safe_integer, jsmath, num_str, round};

/// `src/net/identityToken.js` RENOWN_MAX: the highest Renown.
pub const RENOWN_MAX: f64 = 50.0;
/// `src/net/renown.js` RENOWN_KILL_XP_PER_LEVEL.
pub const RENOWN_KILL_XP_PER_LEVEL: f64 = 10.0;
/// `src/net/renown.js` RENOWN_KILL_LEVEL_MAX.
pub const RENOWN_KILL_LEVEL_MAX: f64 = 30.0;
/// `src/net/renown.js` RENOWN_QUEST_XP_BASE.
pub const RENOWN_QUEST_XP_BASE: f64 = 100.0;
/// `src/net/renown.js` RENOWN_QUEST_XP_PER_LEVEL.
pub const RENOWN_QUEST_XP_PER_LEVEL: f64 = 40.0;
/// `src/net/renown.js` RENOWN_QUEST_LEVEL_MAX.
pub const RENOWN_QUEST_LEVEL_MAX: f64 = 30.0;
/// `src/net/renown.js` RENOWN_OVER_MAX.
pub const RENOWN_OVER_MAX: f64 = 3.0;
/// `src/net/renown.js` RENOWN_PARTY_BONUS_PCT.
pub const RENOWN_PARTY_BONUS_PCT: f64 = 10.0;
/// `src/net/renown.js` RENOWN_PARTY_COUNT_MAX.
pub const RENOWN_PARTY_COUNT_MAX: f64 = 8.0;
/// `src/net/renown.js` RENOWN_RATE_PCT.
pub const RENOWN_RATE_PCT: f64 = 75.0;
/// `src/net/renown.js` RENOWN_RAID_QUESTS.
pub const RENOWN_RAID_QUESTS: f64 = 3.0;
/// `src/net/renown.js` RENOWN_SERPENT_QUESTS.
pub const RENOWN_SERPENT_QUESTS: f64 = 6.0;
/// `src/net/renown.js` RENOWN_HP_PER_LEVEL.
pub const RENOWN_HP_PER_LEVEL: f64 = 3.0;
/// `src/net/renown.js` RENOWN_MP_PER_LEVEL.
pub const RENOWN_MP_PER_LEVEL: f64 = 2.0;
/// `src/net/renown.js` RENOWN_XP_REPORT_MAX.
pub const RENOWN_XP_REPORT_MAX: f64 = 5000.0;
/// `src/net/renown.js` RENOWN_XP_HOUR_MAX.
pub const RENOWN_XP_HOUR_MAX: f64 = 15000.0;
/// `src/net/renown.js` RENOWN_TRACKS_MAX.
pub const RENOWN_TRACKS_MAX: f64 = 60.0;
/// `src/net/renown.js` RENOWN_NAME_MAX.
pub const RENOWN_NAME_MAX: f64 = 32.0;
/// `src/net/renown.js` RENOWN_REPORT_MS.
pub const RENOWN_REPORT_MS: f64 = 60_000.0;
/// `src/net/renown.js` RENOWN_COALESCE_MS.
pub const RENOWN_COALESCE_MS: f64 = 300_000.0;

/// `Number(v) || 0`, then `Math.round` and the bounds: src/net/renown.js's `clampInt` (`v` already `Number()`).
fn clamp_int(v: f64, lo: f64, hi: f64) -> f64 {
    jsmath::max(lo, jsmath::min(hi, round(if v.is_nan() { 0.0 } else { v })))
}
fn or0(v: f64) -> f64 {
    if v.is_nan() {
        0.0
    } else {
        v
    }
}

/// `src/net/renown.js` `renownXpFor(level)`: the total XP to be at a level (`level` already `Number()`).
pub fn renown_xp_for(level: f64) -> f64 {
    let lv = if level.is_nan() || level == 0.0 { 1.0 } else { level };
    let l = jsmath::max(1.0, jsmath::min(RENOWN_MAX, lv.trunc()));
    let n = l - 1.0;
    10.0 * jsmath::floor((n * n * n * (n + 10.0) + 300.0 * n) / 30.0)
}

/// `src/net/renown.js` RENOWN_XP_MAX: the total at the cap.
pub fn renown_xp_max() -> f64 {
    renown_xp_for(RENOWN_MAX)
}

/// `src/net/renown.js` `renownForXp(xp)`: the level a total makes.
pub fn renown_for_xp(xp: f64) -> f64 {
    let x = if xp.is_finite() { jsmath::max(0.0, xp.trunc()) } else { 0.0 };
    let mut l = 1.0;
    while l < RENOWN_MAX && renown_xp_for(l + 1.0) <= x {
        l += 1.0;
    }
    l
}

/// `src/net/renown.js` `renownProgress(xp)`'s answer: what a bar draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenownProgress {
    /// The level.
    pub level: f64,
    /// The total, bounded.
    pub xp: f64,
    /// How far into the level.
    pub into: f64,
    /// What the level spans (0 at the cap).
    pub need: f64,
    /// `into / need` (1 at the cap).
    pub frac: f64,
}

/// `src/net/renown.js` `renownProgress(xp)`.
pub fn renown_progress(xp: f64) -> RenownProgress {
    let total = if xp.is_finite() { jsmath::max(0.0, jsmath::min(renown_xp_max(), xp.trunc())) } else { 0.0 };
    let level = renown_for_xp(total);
    if level >= RENOWN_MAX {
        return RenownProgress { level, xp: total, into: 0.0, need: 0.0, frac: 1.0 };
    }
    let from = renown_xp_for(level);
    let need = renown_xp_for(level + 1.0) - from;
    let into = total - from;
    RenownProgress { level, xp: total, into, need, frac: if need > 0.0 { into / need } else { 0.0 } }
}

/// `src/net/renown.js` `renownRate(fullXp)`, the one rounding the rate makes (dfo-trades holds the public copy).
fn rate(full_xp: f64) -> f64 {
    jsmath::floor((jsmath::max(0.0, or0(full_xp).trunc()) * RENOWN_RATE_PCT) / 100.0)
}

/// `src/net/renown.js` `renownCeiling(renown)`: the highest level a foe or a quest is read at (None is Renown 1).
pub fn renown_ceiling(renown: Option<f64>) -> f64 {
    clamp_int(renown.unwrap_or(1.0), 1.0, RENOWN_MAX) + RENOWN_OVER_MAX
}

/// `src/net/renown.js` `renownKillXp(foeLevel, renown)`.
pub fn renown_kill_xp(foe_level: f64, renown: Option<f64>) -> f64 {
    rate(
        RENOWN_KILL_XP_PER_LEVEL
            * jsmath::min(clamp_int(foe_level, 1.0, RENOWN_KILL_LEVEL_MAX), renown_ceiling(renown)),
    )
}

/// `src/net/renown.js` `renownQuestXp(characterLevel, renown)`.
pub fn renown_quest_xp(character_level: f64, renown: Option<f64>) -> f64 {
    let l = jsmath::min(clamp_int(character_level, 1.0, RENOWN_QUEST_LEVEL_MAX), renown_ceiling(renown));
    rate(RENOWN_QUEST_XP_BASE + RENOWN_QUEST_XP_PER_LEVEL * l)
}

/// `src/net/renown.js` `renownRaidXp(renown)`: a town defended.
pub fn renown_raid_xp(renown: Option<f64>) -> f64 {
    RENOWN_RAID_QUESTS * renown_quest_xp(RENOWN_QUEST_LEVEL_MAX, renown)
}

/// `src/net/renown.js` `renownSerpentXp(renown)`: a serpent slain.
pub fn renown_serpent_xp(renown: Option<f64>) -> f64 {
    RENOWN_SERPENT_QUESTS * renown_quest_xp(RENOWN_QUEST_LEVEL_MAX, renown)
}

/// `src/net/renown.js` `renownPartyXp(xp, present)`: a kill's XP with the party in the room counted.
pub fn renown_party_xp(xp: f64, present: f64) -> f64 {
    let n = clamp_int(present, 1.0, RENOWN_PARTY_COUNT_MAX);
    round((jsmath::max(0.0, or0(xp).trunc()) * (100.0 + RENOWN_PARTY_BONUS_PCT * (n - 1.0))) / 100.0)
}

/// `src/net/renown.js` `renownRidOf(rid)`: sixteen hex digits, or None.
pub fn renown_rid_of(rid: Option<&str>) -> Option<&str> {
    rid.filter(|r| r.len() == 16 && r.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// `src/net/renown.js` `renownText(level)`: the level left of a name, or None.
pub fn renown_text(level: f64) -> Option<String> {
    (is_safe_integer(level) && (1.0..=RENOWN_MAX).contains(&level)).then(|| num_str(level))
}

/// `src/net/renown.js` `groupedXp(n)`: `String(n)` with its thousands marked.
pub fn grouped_xp(n: f64) -> String {
    let s: Vec<char> = super::util::js_string(n).chars().collect();
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut out = String::new();
    for (i, c) in s.iter().enumerate() {
        if i > 0 && word(s[i - 1]) && c.is_ascii_digit() {
            let run = s[i..].iter().take_while(|d| d.is_ascii_digit()).count();
            if run % 3 == 0 {
                out.push(',');
            }
        }
        out.push(*c);
    }
    out
}

/// `src/net/renown.js` `renownProgressText(xp)`: "1,234 / 5,510 XP to Renown 10", or the cap's words.
pub fn renown_progress_text(xp: f64) -> String {
    let p = renown_progress(xp);
    if p.level >= RENOWN_MAX {
        return "the highest there is".into();
    }
    format!("{} / {} XP to Renown {}", grouped_xp(p.into), grouped_xp(p.need), num_str(p.level + 1.0))
}
