//! The ladder (`src/systems/arena/arenaLadder.js`): ten tiers of Daggerfall's class enemies and monsters, the purses,
//! the save's ladder, the next bout, a bout's end on the ladder, the titles, the practice bout and the Hall of
//! Champions; and the hour's exhibition and the arena's seeded die it hands on.

use super::js::{self, int_i};
use super::text;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Daggerfall's MobileTypes ids the arena names (`src/characters/mobile/mobileTypes.js` `MOBILE_TYPES`).
#[allow(missing_docs)]
pub mod mobile {
    pub const SPRIGGAN: i64 = 2;
    pub const GRIZZLY_BEAR: i64 = 4;
    pub const SABERTOOTH_TIGER: i64 = 5;
    pub const GIANT_SCORPION: i64 = 20;
    pub const ORC_WARLORD: i64 = 24;
    pub const VAMPIRE: i64 = 28;
    pub const DAEDRA_SEDUCER: i64 = 29;
    pub const IRON_ATRONACH: i64 = 36;
    pub const MAGE: i64 = 128;
    pub const SPELLSWORD: i64 = 129;
    pub const BATTLEMAGE: i64 = 130;
    pub const SORCERER: i64 = 131;
    pub const HEALER: i64 = 132;
    pub const NIGHTBLADE: i64 = 133;
    pub const BARD: i64 = 134;
    pub const BURGLAR: i64 = 135;
    pub const ROGUE: i64 = 136;
    pub const ACROBAT: i64 = 137;
    pub const THIEF: i64 = 138;
    pub const ASSASSIN: i64 = 139;
    pub const MONK: i64 = 140;
    pub const ARCHER: i64 = 141;
    pub const RANGER: i64 = 142;
    pub const BARBARIAN: i64 = 143;
    pub const WARRIOR: i64 = 144;
    pub const KNIGHT: i64 = 145;
}

/// `MOBILE_TYPES[name]` for a class career's name (128..146), or `None`.
pub fn mobile_of_career(name: &str) -> Option<i64> {
    const CAREERS: [&str; 19] = [
        "Mage",
        "Spellsword",
        "Battlemage",
        "Sorcerer",
        "Healer",
        "Nightblade",
        "Bard",
        "Burglar",
        "Rogue",
        "Acrobat",
        "Thief",
        "Assassin",
        "Monk",
        "Archer",
        "Ranger",
        "Barbarian",
        "Warrior",
        "Knight",
        "Knight_CityWatch",
    ];
    CAREERS.iter().position(|c| *c == name).map(|i| 128 + i as i64)
}

/// Daggerfall's enemy names and levels, by MobileTypes id.
// shortcut: private copy of src/characters/enemy/enemyBasics.js:enemyDisplayName and ENEMY_BASICS' level (owned by the
// enemy tables' module), the classic ids only, dedupe at merge.
const MONSTERS: [(&str, Option<i64>); 43] = [
    ("Rat", Some(1)),
    ("Imp", Some(2)),
    ("Spriggan", Some(3)),
    ("Giant Bat", Some(3)),
    ("Grizzly Bear", Some(4)),
    ("Sabretooth Tiger", Some(4)),
    ("Spider", Some(4)),
    ("Orc", Some(5)),
    ("Centaur", Some(5)),
    ("Werewolf", Some(6)),
    ("Nymph", Some(6)),
    ("Slaughterfish", Some(7)),
    ("Orc Sergeant", Some(7)),
    ("Harpy", Some(8)),
    ("Wereboar", Some(8)),
    ("Skeletal Warrior", Some(9)),
    ("Giant", Some(10)),
    ("Zombie", Some(10)),
    ("Ghost", Some(11)),
    ("Mummy", Some(11)),
    ("Giant Scorpion", Some(12)),
    ("Orc Shaman", Some(13)),
    ("Gargoyle", Some(14)),
    ("Wraith", Some(15)),
    ("Orc Warlord", Some(16)),
    ("Frost Daedra", Some(17)),
    ("Fire Daedra", Some(17)),
    ("Daedroth", Some(18)),
    ("Vampire", Some(19)),
    ("Daedra Seducer", Some(19)),
    ("Ancient Vampire", Some(20)),
    ("Daedra Lord", Some(20)),
    ("Lich", Some(20)),
    ("Ancient Lich", Some(21)),
    ("Dragonling", Some(16)),
    ("Fire Atronach", Some(16)),
    ("Iron Atronach", Some(16)),
    ("Flesh Atronach", Some(16)),
    ("Ice Atronach", Some(16)),
    ("Horse", None),
    ("Dragonling", Some(16)),
    ("Dreugh", Some(16)),
    ("Lamia", Some(16)),
];
const CLASSES: [&str; 19] = [
    "Mage",
    "Spellsword",
    "Battlemage",
    "Sorcerer",
    "Healer",
    "Nightblade",
    "Bard",
    "Burglar",
    "Rogue",
    "Acrobat",
    "Thief",
    "Assassin",
    "Monk",
    "Archer",
    "Ranger",
    "Barbarian",
    "Warrior",
    "Knight",
    "City Watch",
];

/// `enemyDisplayName(mobile)`: the enemy's name, or `None` past the classic ids.
pub fn enemy_display_name(mobile: i64) -> Option<&'static str> {
    if (0..43).contains(&mobile) {
        MONSTERS.get(mobile as usize).map(|m| m.0)
    } else if (128..147).contains(&mobile) {
        CLASSES.get((mobile - 128) as usize).copied()
    } else {
        None
    }
}
/// `ENEMY_BASICS[mobile]?.level`: a monster's own level (a class enemy has none of its own).
pub fn enemy_level(mobile: i64) -> Option<i64> {
    if (0..43).contains(&mobile) {
        MONSTERS.get(mobile as usize).and_then(|m| m.1)
    } else {
        None
    }
}

// ── THE SEEDED DIE AND THE HASH ─────────────────────────────────────────────────────────────────────────────────

/// `seededRng(seed)` (`src/systems/wind/wind.js`, mulberry32): `next()` in [0, 1), the same run for the same seed.
// shortcut: private copy of src/systems/wind/wind.js:seededRng (owned by module weather), dedupe at merge.
#[derive(Clone, Debug)]
pub struct SeededRng(u32);
impl SeededRng {
    /// A die seeded `seed` (taken as JS's `seed >>> 0`).
    pub fn new(seed: u32) -> Self {
        SeededRng(seed)
    }
    /// The next draw.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}
/// `seededRng(seed)` for a JS number seed (`seed >>> 0`).
pub fn seeded_rng(seed: f64) -> SeededRng {
    SeededRng::new(to_u32(seed))
}

/// JS's `x >>> 0`.
pub fn to_u32(x: f64) -> u32 {
    if !x.is_finite() {
        return 0;
    }
    let t = x.trunc();
    (t.rem_euclid(4_294_967_296.0)) as u32
}
/// JS's `x | 0`.
pub fn to_i32(x: f64) -> i32 {
    to_u32(x) as i32
}

/// The schedule's seed (`src/net/arena/arenaExhibition.js` `ARENA_SEED`).
pub const ARENA_SEED: u32 = 0x4152_4e32;
/// `arenaHash(n, salt)`: a 32-bit mix of a number and a salt.
// shortcut: private copy of src/net/arena/arenaExhibition.js:arenaHash (owned by module pvp), dedupe at merge.
pub fn arena_hash(n: f64, salt: f64) -> u32 {
    let a = (to_i32(n) as u32) ^ ARENA_SEED;
    let b = (to_i32(salt) as u32).wrapping_add(1);
    let mut s = a.wrapping_mul(0x9e37_79b1).wrapping_add(b.wrapping_mul(0x85eb_ca6b));
    if s == 0 {
        s = 1;
    }
    for _ in 0..4 {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
    }
    s
}

// ── THE TIERS ────────────────────────────────────────────────────────────────────────────────────────────────

/// A fighter of the ladder's table: a MobileTypes id and its level (`None` a monster at its own); `elite` a champion.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Opp {
    /// MobileTypes id.
    pub mobile: i64,
    /// The level (`null`: a monster at its own).
    pub level: Option<i64>,
    /// A tier's champion fights as an elite foe.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub elite: bool,
}
const fn b(mobile: i64, level: i64) -> Opp {
    Opp { mobile, level: Some(level), elite: false }
}
const fn m(mobile: i64) -> Opp {
    Opp { mobile, level: None, elite: false }
}
const fn champ(mobile: i64, level: Option<i64>) -> Opp {
    Opp { mobile, level, elite: true }
}

/// One tier of the ladder: its three bouts' opponents, its champion, `free` the Grand Melee, `beasts` the beast tier.
#[derive(Clone, Copy, Debug)]
pub struct Tier {
    /// Each bout's opponents.
    pub bouts: [&'static [Opp]; 3],
    /// The champion's.
    pub champion: &'static [Opp],
    /// Every fighter a side of its own.
    pub free: bool,
    /// The crowd thinks it unfair.
    pub beasts: bool,
}
use mobile::*;
/// `LADDER_TIERS`: the ten tiers.
pub const LADDER_TIERS: [Tier; 10] = [
    Tier {
        bouts: [&[b(THIEF, 1)], &[b(ROGUE, 2)], &[b(BARBARIAN, 3)]],
        champion: &[champ(BARBARIAN, Some(3))],
        free: false,
        beasts: false,
    },
    Tier {
        bouts: [&[b(WARRIOR, 3)], &[b(MONK, 4)], &[b(ARCHER, 5)]],
        champion: &[champ(KNIGHT, Some(5))],
        free: false,
        beasts: false,
    },
    Tier {
        bouts: [&[b(SPELLSWORD, 5)], &[b(NIGHTBLADE, 6)], &[b(RANGER, 7)]],
        champion: &[champ(BATTLEMAGE, Some(7))],
        free: false,
        beasts: false,
    },
    Tier {
        bouts: [&[b(KNIGHT, 7)], &[b(BARBARIAN, 8)], &[b(HEALER, 9)]],
        champion: &[champ(ASSASSIN, Some(9))],
        free: false,
        beasts: false,
    },
    Tier {
        bouts: [&[b(BATTLEMAGE, 9)], &[b(SORCERER, 10)], &[b(WARRIOR, 11)]],
        champion: &[champ(WARRIOR, Some(11)), champ(WARRIOR, Some(11))],
        free: false,
        beasts: false,
    },
    Tier {
        bouts: [&[m(GRIZZLY_BEAR)], &[m(SABERTOOTH_TIGER)], &[m(GIANT_SCORPION)]],
        champion: &[champ(SPRIGGAN, None)],
        free: false,
        beasts: true,
    },
    Tier {
        bouts: [&[b(KNIGHT, 13)], &[b(SPELLSWORD, 14)], &[b(NIGHTBLADE, 15)]],
        champion: &[champ(ORC_WARLORD, None)],
        free: false,
        beasts: false,
    },
    Tier {
        bouts: [&[b(ASSASSIN, 15)], &[b(BATTLEMAGE, 16)], &[b(MONK, 17)]],
        champion: &[champ(DAEDRA_SEDUCER, None)],
        free: false,
        beasts: false,
    },
    Tier {
        bouts: [&[b(KNIGHT, 17), b(HEALER, 17)], &[b(WARRIOR, 18), b(MAGE, 18)], &[b(KNIGHT, 19), b(MAGE, 19)]],
        champion: &[champ(VAMPIRE, None)],
        free: false,
        beasts: false,
    },
    Tier {
        bouts: [
            &[b(KNIGHT, 20), b(WARRIOR, 20), b(HEALER, 20)],
            &[b(ASSASSIN, 21), b(BATTLEMAGE, 21), b(MONK, 21)],
            &[m(VAMPIRE), m(DAEDRA_SEDUCER), m(ORC_WARLORD)],
        ],
        champion: &[champ(IRON_ATRONACH, None)],
        free: true,
        beasts: false,
    },
];
/// `LADDER_TIERS.length`.
pub const TIER_COUNT: usize = 10;
/// `ARENA_LADDER_VERSION`.
pub const ARENA_LADDER_VERSION: i64 = 1;
/// `BOUTS_PER_TIER`.
pub const BOUTS_PER_TIER: i64 = 3;
/// `BOUT_PURSE`: a bout won in each tier, gold.
pub const BOUT_PURSE: [i64; 10] = [50, 100, 175, 275, 400, 550, 750, 1000, 1350, 1800];
/// `CHAMPION_PURSE`: a tier's champion beaten, gold.
pub const CHAMPION_PURSE: [i64; 10] = [200, 400, 700, 1100, 1600, 2200, 3000, 4000, 5400, 10000];
/// `EXHIBITION_PURSE`.
pub const EXHIBITION_PURSE: i64 = 100;

/// The ladder's record of the player's bouts.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct LadderRecord {
    pub wins: i64,
    pub losses: i64,
    pub yields: i64,
    pub falls: i64,
    pub ringouts: i64,
    pub purses: i64,
    pub streak: i64,
    pub best: i64,
}
/// The save's ladder (`newArenaLadder`'s shape).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArenaLadder {
    /// The shape's version.
    pub v: i64,
    /// The tier fought in (0..9).
    pub tier: i64,
    /// Bouts of the tier won this run (0..3).
    pub won: i64,
    /// Bouts of the tier ever won (a step won again pays nothing).
    pub paid: i64,
    /// Each tier's champion beaten.
    pub champs: [bool; 10],
    /// The Grand Champion beaten.
    pub grand: bool,
    /// The record.
    pub record: LadderRecord,
}
/// `newArenaLadder()`.
pub fn new_arena_ladder() -> ArenaLadder {
    ArenaLadder {
        v: ARENA_LADDER_VERSION,
        tier: 0,
        won: 0,
        paid: 0,
        champs: [false; 10],
        grand: false,
        record: LadderRecord::default(),
    }
}
/// `arenaLadderRestore(raw)`: any shape back to a whole ladder.
pub fn arena_ladder_restore(raw: &Value) -> ArenaLadder {
    let mut l = new_arena_ladder();
    let Some(o) = raw.as_object() else { return l };
    l.tier = int_i(o.get("tier"), 0, TIER_COUNT as i64 - 1, 0);
    l.won = int_i(o.get("won"), 0, BOUTS_PER_TIER, 0);
    l.paid = l.won.max(int_i(o.get("paid"), 0, BOUTS_PER_TIER, l.won));
    if let Some(c) = o.get("champs").and_then(Value::as_array) {
        for (i, v) in l.champs.iter_mut().enumerate() {
            *v = c.get(i) == Some(&Value::Bool(true));
        }
    }
    l.grand = o.get("grand") == Some(&Value::Bool(true));
    let r = o.get("record").filter(|r| !r.is_null()).cloned().unwrap_or(Value::Object(Default::default()));
    let g = |k: &str| int_i(r.get(k), 0, 1_000_000_000, 0);
    l.record = LadderRecord {
        wins: g("wins"),
        losses: g("losses"),
        yields: g("yields"),
        falls: g("falls"),
        ringouts: g("ringouts"),
        purses: g("purses"),
        streak: g("streak"),
        best: g("best"),
    };
    l
}
impl ArenaLadder {
    /// The ladder as `arenaLadderRestore` reads a whole one back (each field clamped).
    pub fn restored(&self) -> ArenaLadder {
        arena_ladder_restore(&serde_json::to_value(self).unwrap_or(Value::Null))
    }
}
/// `arenaLadderSnapshot(L)`: the ladder as the save writes it.
pub fn arena_ladder_snapshot(raw: &Value) -> ArenaLadder {
    arena_ladder_restore(raw)
}

/// `nextLadderBout(L)`'s answer (and `practiceBout`'s, `practice` set).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NextBout {
    /// The tier (0..9).
    pub tier: i64,
    /// The bout's index (0..2), 3 the champion.
    pub bout: i64,
    /// The tier's champion.
    pub champion: bool,
    /// The Grand Champion.
    pub grand: bool,
    /// The opponents.
    pub opponents: Vec<Opp>,
    /// Every fighter a side of its own.
    pub free: bool,
    /// The beast tier.
    pub beasts: bool,
    /// The purse, gold.
    pub purse: i64,
    /// A step won again after a lost run (no purse, no points).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat: Option<bool>,
    /// The label ("bout 1 of 3").
    pub label: String,
    /// The tier's name.
    pub tier_name: String,
    /// The training pit's bout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub practice: Option<bool>,
}
/// `nextLadderBout(L)`: the next bout, or `None` once the Grand Champion is beaten.
pub fn next_ladder_bout(l: &ArenaLadder) -> Option<NextBout> {
    let s = l.restored();
    if s.grand {
        return None;
    }
    let t = &LADDER_TIERS[s.tier as usize];
    let champion = s.won >= BOUTS_PER_TIER;
    let grand = champion && s.tier == TIER_COUNT as i64 - 1;
    let opponents = if champion { t.champion.to_vec() } else { t.bouts[s.won as usize].to_vec() };
    let repeat = !champion && s.won < s.paid;
    Some(NextBout {
        tier: s.tier,
        bout: if champion { BOUTS_PER_TIER } else { s.won },
        champion,
        grand,
        opponents,
        free: t.free && !champion,
        beasts: t.beasts,
        purse: if champion {
            CHAMPION_PURSE[s.tier as usize]
        } else if repeat {
            0
        } else {
            BOUT_PURSE[s.tier as usize]
        },
        repeat: Some(repeat),
        label: if grand {
            text::GRAND_LABEL.into()
        } else if champion {
            text::CHAMP_LABEL.into()
        } else {
            text::bout_label(s.won + 1)
        },
        tier_name: text::TIERS[s.tier as usize].into(),
        practice: None,
    })
}

/// `ladderAfter`'s answer.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LadderAfter {
    /// The new ladder.
    pub ladder: ArenaLadder,
    /// The title given, if any.
    pub title: Option<String>,
    /// The tier went up.
    pub tier_up: bool,
    /// The Grand Champion beaten.
    pub grand: bool,
    /// A run of wins went.
    pub run_lost: bool,
}
/// `ladderAfter(L, { won, how, purse })`: a ladder bout's end on the ladder.
pub fn ladder_after(l: &ArenaLadder, won: bool, how: &str, purse: f64) -> LadderAfter {
    // CLIENT-DECIDES: an offline ladder bout's climb, title and purse on the save.
    let mut s = l.restored();
    let next = next_ladder_bout(&s);
    let mut out = LadderAfter { ladder: s.clone(), title: None, tier_up: false, grand: false, run_lost: false };
    let Some(next) = next else { return out };
    let r = &mut s.record;
    if won {
        r.wins += 1;
        r.streak += 1;
        r.best = r.best.max(r.streak);
        r.purses += 0f64.max(js::round(purse)) as i64;
        if next.champion {
            s.champs[next.tier as usize] = true;
            out.title = Some(text::TITLES[next.tier as usize].into());
            if next.grand {
                s.grand = true;
                out.grand = true;
                s.won = BOUTS_PER_TIER;
            } else {
                s.tier = (TIER_COUNT as i64 - 1).min(s.tier + 1);
                s.won = 0;
                s.paid = 0;
                out.tier_up = true;
            }
        } else {
            s.won = BOUTS_PER_TIER.min(s.won + 1);
        }
    } else {
        r.losses += 1;
        r.streak = 0;
        out.run_lost = s.won > 0;
        s.won = 0;
        match how {
            "yield" => r.yields += 1,
            "fall" => r.falls += 1,
            "ringout" => r.ringouts += 1,
            _ => {}
        }
    }
    out.ladder = s;
    out
}

/// `ladderTitle(L)`: the highest title the ladder gives, or `None`.
pub fn ladder_title(l: &ArenaLadder) -> Option<&'static str> {
    let s = l.restored();
    if s.grand {
        return Some(text::TITLES[TIER_COUNT - 1]);
    }
    (0..TIER_COUNT).rev().find(|&i| s.champs[i]).map(|i| text::TITLES[i])
}
/// `ladderTitles(L)`: every tier title earned, lowest first.
pub fn ladder_titles(l: &ArenaLadder) -> Vec<&'static str> {
    let s = l.restored();
    (0..TIER_COUNT).filter(|&i| s.champs[i]).map(|i| text::TITLES[i]).collect()
}

/// `practiceBout(L)`: the training pit's unranked bout against the tier's first opponent.
pub fn practice_bout(l: &ArenaLadder) -> NextBout {
    let s = l.restored();
    let t = &LADDER_TIERS[s.tier as usize];
    NextBout {
        tier: s.tier,
        bout: 0,
        champion: false,
        grand: false,
        opponents: vec![t.bouts[0][0]],
        free: false,
        beasts: t.beasts,
        purse: 0,
        repeat: None,
        label: text::undercroft::PRACTICE_LABEL.into(),
        tier_name: text::TIERS[s.tier as usize].into(),
        practice: Some(true),
    }
}

/// One of the arena's Grand Champions handed to the Hall (`rosterGrandChampions`' rows).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HallChampion {
    /// The season (the year) the title was taken in.
    pub season: i64,
    /// The fighter's name.
    pub name: String,
    /// The fighter's home.
    pub home: String,
    /// The banner fought for.
    pub banner: String,
}
/// `hallOfChampions(L, name, champions)`: the lines the Keeper reads off the wall.
pub fn hall_of_champions(l: &ArenaLadder, name: &str, champions: &[HallChampion]) -> Vec<String> {
    use text::undercroft as u;
    let s = l.restored();
    let mut lines: Vec<String> = vec![u::HALL_TITLE.into(), String::new(), u::HALL_INTRO.into(), String::new()];
    let mut cut = Vec::new();
    if s.grand {
        cut.push(u::hall_grand(name));
    }
    for i in (0..TIER_COUNT).rev() {
        if s.champs[i] && !(s.grand && i == TIER_COUNT - 1) {
            cut.push(u::hall_tier(&u::hall_tier_name(i as i64 + 1, text::TIERS[i]), text::TITLES[i], name));
        }
    }
    if cut.is_empty() {
        lines.push(if champions.is_empty() { u::HALL_NONE } else { u::HALL_NOT_YOU }.into());
    } else {
        let n = cut.len() as i64;
        lines.extend(cut);
        lines.push(String::new());
        lines.push(u::hall_yours(n));
    }
    if !champions.is_empty() {
        lines.push(String::new());
        lines.push(u::HALL_THEIRS.into());
        for c in champions {
            lines.push(u::hall_their(
                c.season,
                &format!("{} of {}", c.name, c.home),
                text::teams::the(&c.banner).unwrap_or(""),
            ));
        }
    }
    lines
}

// ── THE EXHIBITIONS ──────────────────────────────────────────────────────────────────────────────────────────

/// `EXHIBITION_START_MINUTES`: the minutes of the hour an exhibition may still begin in.
pub const EXHIBITION_START_MINUTES: f64 = 20.0;
/// `EXHIBITION_HOURS`: the hours an exhibition is fought.
pub const EXHIBITION_HOURS: [i64; 14] = [8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21];
/// `ARENA_BEAST_TIER`.
pub const ARENA_BEAST_TIER: i64 = 5;

/// `hourIndexOf(gameMinutes)`: the game hour since the epoch.
pub fn hour_index_of(game_minutes: f64) -> i64 {
    let g = if game_minutes.is_nan() { 0.0 } else { game_minutes };
    (g.max(0.0) / 60.0).floor() as i64
}

/// A clock past any whole hour an i64 holds (JS's Infinity hour: no hour of the day, no exhibition).
fn beyond_hours(game_minutes: f64) -> bool {
    game_minutes / 60.0 >= 9.0e18
}

/// An hour's exhibition (`exhibitionFor`'s answer).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exhibition {
    /// The hour since the epoch.
    pub hour: i64,
    /// The bout's seed.
    pub seed: u32,
    /// The tier its pair is drawn from.
    pub tier: i64,
    /// The two fighters.
    pub opponents: [Opp; 2],
    /// Its call, game minutes.
    pub starts_at: i64,
    /// Whether it may still begin.
    pub open: bool,
    /// The beast tier's.
    pub beasts: bool,
}
/// `exhibitionFor(gameMinutes)`: the exhibition of the hour, or `None` while the gates are shut.
// shortcut: private copy of src/net/arena/arenaExhibition.js:exhibitionFor (owned by module pvp), dedupe at merge.
pub fn exhibition_for(game_minutes: f64) -> Option<Exhibition> {
    if beyond_hours(game_minutes) {
        return None;
    }
    let hour = hour_index_of(game_minutes);
    if !EXHIBITION_HOURS.contains(&(hour % 24)) {
        return None;
    }
    let seed = arena_hash(hour as f64, 1.0);
    let mut rng = SeededRng::new(seed);
    let tier = (rng.next() * 8.0).floor() as i64;
    let pool: Vec<Opp> = LADDER_TIERS[tier as usize]
        .bouts
        .iter()
        .map(|bt| Opp { mobile: bt[0].mobile, level: bt[0].level, elite: false })
        .collect();
    let i = (rng.next() * pool.len() as f64).floor() as usize;
    let mut j = (rng.next() * (pool.len() - 1) as f64).floor() as usize;
    if j >= i {
        j += 1;
    }
    let g = if game_minutes.is_nan() { 0.0 } else { game_minutes };
    let minute = g.max(0.0) - (hour * 60) as f64;
    Some(Exhibition {
        hour,
        seed,
        tier,
        opponents: [pool[i], pool[j]],
        starts_at: hour * 60,
        open: minute < EXHIBITION_START_MINUTES,
        beasts: tier == ARENA_BEAST_TIER,
    })
}

/// `nextExhibitionHour(gameMinutes)`: the next hour with an exhibition, "HH:00".
pub fn next_exhibition_hour(game_minutes: f64) -> String {
    if beyond_hours(game_minutes) {
        return "08:00".into();
    }
    for h in (hour_index_of(game_minutes) + 1..).take(48) {
        if EXHIBITION_HOURS.contains(&(h % 24)) {
            return format!("{:02}:00", h % 24);
        }
    }
    "08:00".into()
}

/// A fighter's home and the name bank their name is drawn from (`ARENA_HOMES`; bank 8 the monster bank).
pub const ARENA_HOMES: [(&str, i64); 27] = [
    ("Daggerfall", 0),
    ("Wayrest", 0),
    ("Shornhelm", 0),
    ("Evermor", 0),
    ("Camlorn", 0),
    ("Farrun", 0),
    ("Northmoor", 0),
    ("Glenpoint", 0),
    ("Menevia", 0),
    ("Kambria", 0),
    ("Gavaudon", 0),
    ("Urvaius", 0),
    ("Betony", 0),
    ("Sentinel", 1),
    ("Totambu", 1),
    ("Antiphyllos", 1),
    ("Bergama", 1),
    ("Ayasofya", 1),
    ("Myrkwasa", 1),
    ("Satakalaam", 1),
    ("Skyrim", 2),
    ("Morrowind", 3),
    ("the Summerset Isles", 4),
    ("Valenwood", 5),
    ("Elsweyr", 6),
    ("the Imperial City", 7),
    ("Orsinium", 8),
];
/// `BEAST_HOMES`: the wild places a beast is billed from.
pub const BEAST_HOMES: [&str; 6] = [
    "the Wrothgarian Mountains",
    "the Dragontail Mountains",
    "the Alik'r Desert",
    "the Ilessan Hills",
    "the Bayside Woods",
    "Glenumbra Moors",
];
