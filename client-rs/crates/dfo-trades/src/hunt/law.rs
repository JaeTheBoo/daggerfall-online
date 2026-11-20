//! The hunt's law, both ends' (`src/net/huntLaw.js`): the hunter's rank off a character's clears, what the account
//! service accepts as a clear, the week's named marks and the titles (Marks of Mastery).

use dfo_travel::clock::{shared_classic_minutes, ONLINE_EPOCH_MS};
use serde::Serialize;
use serde_json::Value;

use crate::bounty::board::{self as bb, bounty_hash, clamp_level, world_pixel_ok, BOUNTY_FULL_PURSE, BOUNTY_TIERS};
use crate::bounty::js::{self, string_of};

/// The rungs, and the board clears each needs.
pub const HUNT_RUNGS: [(&str, i64); 6] =
    [("unblooded", 0), ("tracker", 5), ("hunter", 15), ("stalker", 40), ("slayer", 100), ("huntmaster", 250)];

fn clears_ok(n: f64) -> f64 {
    if js::is_safe_integer(n) && n > 0.0 {
        n
    } else {
        0.0
    }
}

/// `huntRungOf(clears)`: the rung's index.
pub fn hunt_rung_of(clears: f64) -> usize {
    let c = clears_ok(clears);
    HUNT_RUNGS.iter().rposition(|r| c >= r.1 as f64).unwrap_or(0)
}

/// `huntNextRung(clears)`: the next rung up, or `None` at the top.
pub fn hunt_next_rung(clears: f64) -> Option<(&'static str, i64)> {
    HUNT_RUNGS.get(hunt_rung_of(clears) + 1).copied()
}

/// The rung the board's named marks open at: a Stalker.
pub const HUNT_MARK_RUNG: usize = 3;

pub fn hunt_marks_open(clears: f64) -> bool {
    hunt_rung_of(clears) >= HUNT_MARK_RUNG
}

/// Game days the event clock turns in a UTC day.
pub const GAME_DAYS_PER_UTC_DAY: i64 = 12;
pub const HUNT_CLEARS_DAY_MAX: i64 = 750;
pub const HUNT_CLEAR_LATE_DAYS: i64 = GAME_DAYS_PER_UTC_DAY;

/// `huntGameDayAt(nowMs)`: the event clock's game day.
pub fn hunt_game_day_at(now_ms: f64) -> f64 {
    (shared_classic_minutes(now_ms) / bb::MINUTES_PER_DAY).floor()
}

const H: f64 = 3_600_000.0;
/// townSeatLaw.js `SEAT_WEEK_MS`, `SEAT_WEEK0_MS`.
pub const SEAT_WEEK_MS: f64 = 7.0 * 24.0 * H;
pub const SEAT_WEEK0_MS: f64 = ONLINE_EPOCH_MS + 6.0 * 24.0 * H + 18.0 * H;

/// `huntWeekAt(nowMs)`: the seats' week (`seatWeekOf`).
pub fn hunt_week_at(now_ms: f64) -> f64 {
    ((now_ms - SEAT_WEEK0_MS) / SEAT_WEEK_MS).floor()
}

/// `seatWeekStartMs(n)`.
pub fn seat_week_start_ms(n: f64) -> f64 {
    SEAT_WEEK0_MS + n * SEAT_WEEK_MS
}

/// `huntMarkId(week, px, py, level)`.
pub fn hunt_mark_id(week: f64, px: f64, py: f64, level: f64) -> String {
    format!("m.{}.{}.{}.{}", js::num_str(week), js::num_str(px), js::num_str(py), clamp_level(level))
}

/// A mark's id read back.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct MarkIdParts {
    pub week: i64,
    pub px: i64,
    pub py: i64,
    pub level: i64,
}

fn digits(s: &str, lo: usize, hi: usize, minus: bool) -> Option<i64> {
    let d = if minus { s.strip_prefix('-').unwrap_or(s) } else { s };
    (d.len() >= lo && d.len() <= hi && d.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten()
}

/// `parseHuntMarkId(id)`.
pub fn parse_hunt_mark_id(id: &str) -> Option<MarkIdParts> {
    let p: Vec<&str> = id.split('.').collect();
    if p.len() != 5 || p[0] != "m" {
        return None;
    }
    let (week, px, py, level) =
        (digits(p[1], 1, 5, false)?, digits(p[2], 1, 4, true)?, digits(p[3], 1, 4, true)?, digits(p[4], 1, 2, false)?);
    (world_pixel_ok(px) && world_pixel_ok(py) && level >= 1).then_some(MarkIdParts { week, px, py, level })
}

/// A reported clear read against the clock (`huntClearOf`): what it clears, or why it is refused.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum HuntClear {
    Clear {
        kind: &'static str,
        id: String,
        key: String,
        level: i64,
        tier: usize,
        #[serde(skip_serializing_if = "Option::is_none")]
        week: Option<i64>,
    },
    Refused {
        why: &'static str,
    },
}

/// `huntClearOf(id, nowMs)`.
pub fn hunt_clear_of(id: &Value, now_ms: f64) -> HuntClear {
    let s = match id {
        Value::Null => String::new(),
        v => string_of(Some(v)),
    };
    if let Some(b) = bb::parse_bounty_id(&s) {
        let today = hunt_game_day_at(now_ms);
        if (b.day as f64) < today - HUNT_CLEAR_LATE_DAYS as f64 {
            return HuntClear::Refused { why: "late" };
        }
        if b.day as f64 > today + 1.0 {
            return HuntClear::Refused { why: "early" };
        }
        let tier = bb::bounty_tier_index(b.level as f64);
        return HuntClear::Clear { kind: "board", id: s, key: b.slot_key, level: b.level, tier, week: None };
    }
    let Some(m) = parse_hunt_mark_id(&s) else { return HuntClear::Refused { why: "id" } };
    let week = hunt_week_at(now_ms);
    if (m.week as f64) < week - 1.0 {
        return HuntClear::Refused { why: "late" };
    }
    if m.week as f64 > week {
        return HuntClear::Refused { why: "early" };
    }
    HuntClear::Clear {
        kind: "mark",
        id: s,
        key: format!("m.{}", m.week),
        level: m.level,
        tier: bb::bounty_tier_index(m.level as f64),
        week: Some(m.week),
    }
}

/// How far a clear's level may stand past the level the realm trusts.
pub const HUNT_LEVEL_AHEAD: f64 = 2.0;

/// `huntTierFits(level, seen)`.
pub fn hunt_tier_fits(level: f64, seen: Option<f64>) -> bool {
    let Some(seen) = seen.filter(|s| js::is_safe_integer(*s) && *s >= 1.0) else { return true };
    level <= seen + HUNT_LEVEL_AHEAD && bb::bounty_tier_index(level) as f64 >= bb::bounty_tier_index(seen) as f64 - 1.0
}

/// The marks' given names.
pub const HUNT_MARK_NAMES: [&str; 16] = [
    "Grimtooth",
    "Ashmaw",
    "Scarneck",
    "Bloodhide",
    "Gorefang",
    "Hollowgut",
    "Nightclaw",
    "Rotmaw",
    "Stonehide",
    "Greymaw",
    "Mudjaw",
    "Ironback",
    "Blackmane",
    "Hookclaw",
    "Soot",
    "Rimefang",
];
const SALT_BEAST: f64 = 0x6d1 as f64;
const SALT_NAME: f64 = 0x6d2 as f64;
const SALT_SITE: f64 = 0x6d3 as f64;
const SALT_TRAITS: f64 = 0x6d4 as f64;

/// The week's named beast of a level's tier.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct MarkOf {
    pub tier: usize,
    pub foe: i64,
    pub name: &'static str,
}

/// `huntMarkOf(week, level)`.
pub fn hunt_mark_of(week: f64, level: f64) -> MarkOf {
    let tier = bb::bounty_tier_index(level);
    let foes = BOUNTY_TIERS[tier].foes;
    MarkOf {
        tier,
        foe: foes[bounty_hash(&[week, tier as f64, SALT_BEAST]) as usize % foes.len()],
        name: HUNT_MARK_NAMES[bounty_hash(&[week, tier as f64, SALT_NAME]) as usize % HUNT_MARK_NAMES.len()],
    }
}

/// `huntMarkSeed(week, tier)`: the seed its traits are drawn from.
pub fn hunt_mark_seed(week: f64, tier: f64) -> u32 {
    bounty_hash(&[week, tier, SALT_TRAITS])
}

/// `huntMarkSite(week, px, py, sites)`: one of the board's own sites, the week's.
pub fn hunt_mark_site(week: f64, px: f64, py: f64, sites: &[(i64, i64)]) -> Option<(i64, i64)> {
    (!sites.is_empty()).then(|| sites[bounty_hash(&[week, px, py, SALT_SITE]) as usize % sites.len()])
}

pub const HUNT_MARK_PURSE_X: f64 = 3.0;
pub const HUNT_MARK_TOP_PURSE: f64 = 200.0;

/// `huntMarkGold(level)`: three full packs' purse of its tier.
pub fn hunt_mark_gold(level: f64) -> f64 {
    let tier = bb::bounty_tier_index(level);
    HUNT_MARK_PURSE_X * BOUNTY_FULL_PURSE.get(tier).copied().unwrap_or(HUNT_MARK_TOP_PURSE)
}

pub const HUNT_TITLES: [(&str, f64); 4] =
    [("bloodhound", 25.0), ("beastbane", 100.0), ("grandhuntsman", 300.0), ("huntlegend", 750.0)];
/// professionLaw.js `PROFESSIONS`' ids, in their order.
// shortcut: private copy of the professions' ids (professionLaw.js:48, owned by the professions module), dedupe at merge.
pub const PROFESSION_IDS: [&str; 10] = [
    "mining",
    "logging",
    "herbalism",
    "hunting",
    "fishing",
    "smithing",
    "building",
    "outfitting",
    "provisioning",
    "enchanting",
];
pub const SEA_TITLES: [(&str, f64); 2] = [("serpenthunter", 10.0), ("deepbane", 40.0)];
pub const DRAGON_TITLES: [&str; 4] = ["wyrmrider", "firstwyrmrider", "aetherrider", "firstaetherrider"];

/// `MASTERY_MARKS`: every title of this law, in TITLES' order.
pub fn mastery_marks() -> Vec<String> {
    let mut out: Vec<String> = HUNT_TITLES.iter().map(|t| t.0.to_string()).collect();
    out.extend(PROFESSION_IDS.iter().map(|p| format!("master{p}")));
    out.extend(SEA_TITLES.iter().map(|t| t.0.to_string()));
    out.extend(DRAGON_TITLES.iter().map(|t| t.to_string()));
    out
}

/// What an account's titles are read from (`masteryMarksOf`'s argument).
#[derive(Debug, Clone, Default)]
pub struct MasteryCounts {
    pub clears: f64,
    pub masters: Vec<String>,
    pub serpents: f64,
    pub dragons: f64,
    pub aethers: f64,
    pub first_tame: bool,
    pub first_aether: bool,
}

/// `masteryMarksOf(counts)`: the titles an account holds.
pub fn mastery_marks_of(c: &MasteryCounts) -> Vec<String> {
    let mut out = Vec::new();
    for (t, n) in HUNT_TITLES {
        if clears_ok(c.clears) >= n {
            out.push(t.to_string());
        }
    }
    for p in PROFESSION_IDS {
        if c.masters.iter().any(|m| m == p) {
            out.push(format!("master{p}"));
        }
    }
    for (t, n) in SEA_TITLES {
        if clears_ok(c.serpents) >= n {
            out.push(t.to_string());
        }
    }
    if clears_ok(c.dragons) >= 1.0 {
        out.push(DRAGON_TITLES[0].into());
        if c.first_tame {
            out.push(DRAGON_TITLES[1].into());
        }
    }
    if clears_ok(c.aethers) >= 1.0 {
        out.push(DRAGON_TITLES[2].into());
        if c.first_aether {
            out.push(DRAGON_TITLES[3].into());
        }
    }
    out
}
