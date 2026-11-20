//! Who owns each top-level field of a realm character's save (`net/realm/saveOwners.js`). The page writes its client
//! fields freely; the server keeps its own, and a checkpoint that changes one is answered with the server's value.
//! A field in no list is the server's. The page reads this law to know what a checkpoint keeps, to merge the judge's
//! answers into its save, and in its offline home (systems/realmHome.js) to merge as the relay's home does.
//!
//! The JS keeps three live switches as module state (the skill slots held, the page fields held, the standing held);
//! here they are one `Owners` value the host keeps and changes as the home's word arrives.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use crate::net::realm::guild_reps::{all_reps_over, guild_reps_over};
use crate::net::realm::reward_book::reward_book_ok;
use crate::net::v::{arr, finite, is_int, is_safe, n, nullish, rec, whole};

/// `FIELD_RULES`: how a server field moves at a checkpoint.
pub const FIELD_RULES: [&str; 7] = ["act", "once", "rises", "clock", "night", "book", "falls"];

/// `SERVER_FIELDS`: the server's fields and each one's rule.
pub const SERVER_FIELDS: &[(&str, &str)] = &[
    ("race", "act"),
    ("raceId", "act"),
    ("careerIndex", "act"),
    ("career", "act"),
    ("reflexes", "act"),
    ("biographyResistDiseaseMod", "act"),
    ("biographyResistMagicMod", "act"),
    ("biographyAvoidHitMod", "act"),
    ("biographyResistPoisonMod", "act"),
    ("biographyFatigueMod", "act"),
    ("biographyReactionMod", "act"),
    ("masteredSkills", "act"),
    ("arcanePath", "act"),
    ("martialPath", "act"),
    ("level", "act"),
    ("stats", "act"),
    ("maxHealth", "act"),
    ("startingLevelUpSkillSum", "act"),
    ("currentLevelUpSkillSum", "act"),
    ("levelingSystem", "act"),
    ("levelProgress", "act"),
    ("levelRollUp", "act"),
    ("lastMadeIndex", "act"),
    ("swappedFrom", "act"),
    ("lastSkillCheckTime", "act"),
    ("timeOfLastSkillTraining", "act"),
    ("bankAccounts", "act"),
    ("houses", "act"),
    ("ownedShip", "act"),
    ("shipCrossed", "act"),
    ("loanAmnesty", "act"),
    ("loanHeldDue", "act"),
    ("sceneDecorPaid", "act"),
    ("daedraSummonDay", "act"),
    ("daedraSummonIndex", "act"),
    ("rewardBook", "act"),
    ("rentedRooms", "falls"),
    ("characterId", "once"),
    ("legacyChoice", "once"),
    ("pathPrompted", "once"),
    ("martialPrompted", "once"),
    ("binderGift", "rises"),
    ("walletGift", "rises"),
    ("lockpickGift", "rises"),
    ("portalGift", "rises"),
    ("portalBookGift", "rises"),
    ("oghmaRead", "rises"),
    ("classicMinutes", "clock"),
    ("worldMinutes", "clock"),
    ("restNightAt", "night"),
    ("held", "act"),
    ("spells", "book"),
    ("yardShips", "act"),
    ("yardCargo", "act"),
    ("yardCharts", "act"),
    ("yardJobs", "act"),
    ("seaFights", "act"),
];

/// The server field's rule, when `key` is a server field.
fn server_rule(key: &str) -> Option<&'static str> {
    SERVER_FIELDS.iter().find(|(k, _)| *k == key).map(|(_, r)| *r)
}

/// `Object.hasOwn(SERVER_FIELDS, key)`.
pub fn is_server_field(key: &str) -> bool {
    server_rule(key).is_some()
}

const SKILL_MOST: f64 = 200.0;
const SKILL_SLOTS: usize = 35;
const REGION_ROWS_MOST: usize = 128;
/// `DECOR_PAID_ROWS_MOST`.
pub const DECOR_PAID_ROWS_MOST: usize = 64;
/// `DECOR_PAID_MOST`.
pub const DECOR_PAID_MOST: f64 = 600.0 * 200.0;
const YEAR_DAYS: f64 = 360.0;
const PRINCES: f64 = 16.0;
const ROOMS_MOST: usize = 256;
/// `YARD_SHIPS_MOST`.
pub const YARD_SHIPS_MOST: usize = 256;
/// `YARD_VALUE_MOST`.
pub const YARD_VALUE_MOST: f64 = 10_000_000.0;
const YARD_TIERS_MOST: f64 = 16.0;
/// `YARD_GOODS_MOST`.
pub const YARD_GOODS_MOST: usize = 64;
/// `YARD_GOOD_MOST`.
pub const YARD_GOOD_MOST: f64 = 1_000_000.0;
const YARD_CREW_MOST: f64 = 1_000.0;
/// `YARD_CHARTS_MOST`.
pub const YARD_CHARTS_MOST: usize = 64;
/// `YARD_JOBS_MOST`.
pub const YARD_JOBS_MOST: usize = 32;
/// `SEA_FIGHTS_MOST`.
pub const SEA_FIGHTS_MOST: usize = 32;
/// `SEA_TASKS_MOST`.
pub const SEA_TASKS_MOST: usize = 32;
/// `LEVEL_CAP` (levelCap.js).
pub const LEVEL_CAP: f64 = 45.0;
/// `STAT_KEYS_ORDER` (statMods.js).
pub const STAT_KEYS_ORDER: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];
/// `MAX_STAT_VALUE` (statMods.js).
pub const MAX_STAT_VALUE: f64 = 100.0;
const U32: f64 = 4_294_967_295.0;
const MAX_SAFE: f64 = crate::net::v::MAX_SAFE;

fn fin(v: Option<&Value>) -> Option<f64> {
    n(v).filter(|x| x.is_finite())
}

fn account_row(r: &Value) -> bool {
    r.is_null()
        || rec(Some(r)).is_some_and(|m| {
            m.get("accountGold").is_none_or(|v| is_safe(Some(v)))
                && m.get("loanTotal").is_none_or(|v| whole(Some(v), 0.0, f64::INFINITY))
                && m.get("loanDueDate").is_none_or(|v| fin(Some(v)).is_some_and(|x| x >= 0.0))
        })
}

fn slot_value_ok(key: &str, v: &Value) -> bool {
    match key {
        "skills" => is_int(Some(v)) && n(Some(v)).is_some_and(|x| (0.0..=SKILL_MOST).contains(&x)),
        "skillUses" => whole(Some(v), 0.0, f64::INFINITY),
        "skillProgress" => fin(Some(v)).is_some_and(|x| x >= 0.0),
        _ => false,
    }
}

fn room_row(v: &Value) -> bool {
    let count = |x: Option<&Value>| x.is_none() || whole(x, 0.0, f64::INFINITY);
    rec(Some(v)).is_some_and(|m| {
        is_safe(m.get("mapId"))
            && is_safe(m.get("buildingKey"))
            && finite(m.get("expiryMinutes"))
            && count(m.get("allocatedBedIndex"))
            && count(m.get("nights"))
            && count(m.get("heldEnd"))
    })
}

fn yard_key_ok(k: &str) -> bool {
    (1..=24).contains(&k.len()) && k.bytes().all(|c| c.is_ascii_lowercase())
}

fn chart_row(v: &Value) -> bool {
    arr(Some(v)).is_some_and(|a| {
        a.len() == 2 && whole(a.first(), 0.0, U32) && n(a.get(1)).is_some_and(|x| x == 0.0 || x == 1.0)
    })
}

/// `JOB_ID_RE`: `^-?\d{1,5},-?\d{1,5}:\d{1,7}:\d{1,2}$`.
pub fn job_id_ok(s: &str) -> bool {
    let mut parts = s.split(':');
    let (Some(port), Some(day), Some(at), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    port_key_ok(port) && digits(day, 1, 7) && digits(at, 1, 2)
}

fn digits(s: &str, lo: usize, hi: usize) -> bool {
    (lo..=hi).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_digit())
}

/// `^-?\d{1,5},-?\d{1,5}$`.
fn port_key_ok(s: &str) -> bool {
    let Some((a, b)) = s.split_once(',') else { return false };
    let signed = |t: &str| digits(t.strip_prefix('-').unwrap_or(t), 1, 5);
    signed(a) && signed(b)
}

fn job_row(v: &Value) -> bool {
    arr(Some(v)).is_some_and(|a| {
        a.len() == 4
            && a[0].as_str().is_some_and(job_id_ok)
            && a[1].as_str().is_some_and(port_key_ok)
            && whole(a.get(2), 0.0, 1_000_000.0)
            && n(a.get(3)).is_some_and(|x| x == 0.0 || x == 1.0 || x == 2.0)
    })
}

fn fight_row(v: &Value) -> bool {
    arr(Some(v)).is_some_and(|a| {
        let w = |i: usize, lo: f64, hi: f64| whole(a.get(i), lo, hi);
        a.len() == 12
            && w(11, 0.0, U32)
            && w(0, 0.0, U32)
            && w(1, 0.0, 63.0)
            && [2, 3, 4].iter().all(|&i| w(i, 0.0, 100_000.0))
            && w(5, 0.0, 3.0)
            && w(6, -100_000.0, 100_000.0)
            && w(7, -100_000.0, 100_000.0)
            && w(8, 0.0, 255.0)
            && w(9, 0.0, 15.0)
            && w(10, 0.0, 1_000_000.0)
    })
}

fn gun_row(v: &Value) -> bool {
    arr(Some(v)).is_some_and(|a| {
        a.len() == 4
            && whole(a.first(), 0.0, 3.0)
            && whole(a.get(1), 0.0, MAX_SAFE)
            && whole(a.get(2), 0.0, U32)
            && whole(a.get(3), 0.0, 64.0)
    })
}

fn legend_row(v: &Value) -> bool {
    arr(Some(v)).is_some_and(|a| a.len() == 2 && whole(a.first(), 0.0, 15.0) && whole(a.get(1), 0.0, 100_000_000.0))
}

fn task_row(v: &Value) -> bool {
    arr(Some(v)).is_some_and(|a| {
        let w = |i: usize, lo: f64, hi: f64| whole(a.get(i), lo, hi);
        a.len() == 13
            && a[0].as_str().is_some_and(job_id_ok)
            && w(1, 0.0, 3.0)
            && w(2, 0.0, 1_000_000.0)
            && w(3, 1.0, 5.0)
            && w(4, 0.0, 5.0)
            && n(a.get(5)).is_some_and(|x| x == 0.0 || x == 2.0)
            && w(6, 0.0, U32)
            && w(7, 0.0, MAX_SAFE)
            && w(8, -100_000.0, 100_000.0)
            && w(9, -100_000.0, 100_000.0)
            && w(10, -1.0, 2.0)
            && w(11, -1.0, 63.0)
            && arr(a.get(12)).is_some_and(|s| s.len() <= 5 && s.iter().all(|x| whole(Some(x), 0.0, U32)))
    })
}

fn tier_count(v: &Value) -> bool {
    is_int(Some(v)) && n(Some(v)).is_some_and(|x| (0.0..=YARD_TIERS_MOST).contains(&x))
}

fn yard_ship(v: &Value) -> bool {
    rec(Some(v)).is_some_and(|s| {
        is_safe(s.get("u"))
            && n(s.get("u")).is_some_and(|u| u > 0.0)
            && is_int(s.get("h"))
            && n(s.get("h")).is_some_and(|h| (0.0..=4.0).contains(&h))
            && whole(s.get("v"), 0.0, YARD_VALUE_MOST)
            && s.get("c").is_none_or(|c| whole(Some(c), 0.0, YARD_CREW_MOST))
            && s.get("r")
                .is_none_or(|r| rec(Some(r)).is_some_and(|r| r.iter().all(|(k, x)| yard_key_ok(k) && tier_count(x))))
    })
}

/// A JS `Set`'s size over the values `key` picks (SameValueZero).
fn distinct<'a>(rows: impl Iterator<Item = Option<&'a Value>>) -> usize {
    let mut seen: Vec<String> = Vec::new();
    for v in rows {
        let k = match v {
            None => "u".to_string(),
            Some(Value::Number(x)) => format!("n{}", x.as_f64().map_or(0.0, |f| if f == 0.0 { 0.0 } else { f })),
            Some(Value::String(s)) => format!("s{s}"),
            // objects and arrays are each their own key
            Some(o @ (Value::Array(_) | Value::Object(_))) => format!("o{:p}", o),
            Some(other) => format!("v{other}"),
        };
        if !seen.contains(&k) {
            seen.push(k);
        }
    }
    seen.len()
}

fn list_ok(v: &Value, most: usize, row: fn(&Value) -> bool) -> Option<&Vec<Value>> {
    arr(Some(v)).filter(|a| a.len() <= most && a.iter().all(row))
}

fn unique_by(a: &[Value], at: impl Fn(&Value) -> Option<&Value>) -> bool {
    distinct(a.iter().map(at)) == a.len()
}

fn sea_fights_ok(v: &Value) -> bool {
    let Some(m) = rec(Some(v)) else { return false };
    m.keys().all(|k| matches!(k.as_str(), "f" | "g" | "l" | "c" | "n"))
        && m.get("n").is_none_or(|x| whole(Some(x), 0.0, U32))
        && m.get("c").is_none_or(|c| list_ok(c, SEA_TASKS_MOST, task_row).is_some_and(|a| unique_by(a, |r| r.get(0))))
        && m.get("l").is_none_or(|l| list_ok(l, 16, legend_row).is_some_and(|a| unique_by(a, |r| r.get(0))))
        && m.get("f").and_then(|f| list_ok(f, SEA_FIGHTS_MOST, fight_row)).is_some_and(|a| unique_by(a, |r| r.get(0)))
        && m.get("g").and_then(|g| list_ok(g, 4, gun_row)).is_some_and(|a| unique_by(a, |r| r.get(0)))
}

/// `FIELD_LAWS[key](v)`: whether a bounded server field's value keeps its bounds; `None` for a field with no law.
pub fn field_law(key: &str, v: &Value) -> Option<bool> {
    let x = v.as_f64();
    let safe0 = || whole(Some(v), 0.0, f64::INFINITY);
    let fin0 = || x.is_some_and(|x| x.is_finite() && x >= 0.0);
    Some(match key {
        "level" => is_int(Some(v)) && x.is_some_and(|x| (1.0..=LEVEL_CAP).contains(&x)),
        "stats" => rec(Some(v)).is_some_and(|m| {
            STAT_KEYS_ORDER
                .iter()
                .all(|k| is_int(m.get(*k)) && n(m.get(*k)).is_some_and(|x| (0.0..=MAX_STAT_VALUE).contains(&x)))
        }),
        "maxHealth" => x.is_some_and(|x| x.is_finite() && x >= 1.0),
        "startingLevelUpSkillSum" | "currentLevelUpSkillSum" | "lastSkillCheckTime" | "timeOfLastSkillTraining" => {
            fin0()
        }
        "oghmaRead" | "loanAmnesty" | "loanHeldDue" => safe0(),
        "skills" | "skillUses" | "skillProgress" => arr(Some(v))
            .is_some_and(|a| a.len() <= SKILL_SLOTS && a.iter().all(|s| s.is_null() || slot_value_ok(key, s))),
        "bankAccounts" => arr(Some(v)).is_some_and(|a| a.len() <= REGION_ROWS_MOST && a.iter().all(account_row)),
        "houses" => {
            arr(Some(v)).is_some_and(|a| a.len() <= REGION_ROWS_MOST && a.iter().all(|h| h.is_null() || h.is_object()))
        }
        "ownedShip" => x.is_some_and(|x| x == -1.0 || x == 0.0 || x == 1.0),
        "shipCrossed" => v.is_boolean(),
        "sceneDecorPaid" => rec(Some(v)).is_some_and(|m| {
            m.len() <= DECOR_PAID_ROWS_MOST && m.values().all(|n| whole(Some(n), 0.0, DECOR_PAID_MOST))
        }),
        "daedraSummonDay" => whole(Some(v), 0.0, YEAR_DAYS),
        "daedraSummonIndex" => whole(Some(v), 0.0, PRINCES - 1.0),
        "rewardBook" => reward_book_ok(Some(v)),
        "rentedRooms" => arr(Some(v)).is_some_and(|a| a.len() <= ROOMS_MOST && a.iter().all(room_row)),
        "yardShips" => list_ok(v, YARD_SHIPS_MOST, yard_ship).is_some_and(|a| unique_by(a, |s| s.get("u"))),
        "yardCargo" => rec(Some(v)).is_some_and(|m| {
            m.len() <= YARD_GOODS_MOST
                && m.iter().all(|(k, n)| {
                    yard_key_ok(k) && is_safe(Some(n)) && n.as_f64().is_some_and(|c| c > 0.0 && c <= YARD_GOOD_MOST)
                })
        }),
        "yardCharts" => list_ok(v, YARD_CHARTS_MOST, chart_row).is_some_and(|a| unique_by(a, |c| c.get(0))),
        "yardJobs" => list_ok(v, YARD_JOBS_MOST, job_row).is_some_and(|a| unique_by(a, |c| c.get(0))),
        "seaFights" => sea_fights_ok(v),
        _ => return None,
    })
}

/// `lawfulSet`: whether each value of `set` keeps its field's bounds.
pub fn lawful_set(set: &Map<String, Value>) -> bool {
    set.iter().all(|(k, v)| field_law(k, v).unwrap_or(true))
}

/// `seaFightsCopy`: a sea fights value, copied: its rows and clocks, each a fresh list.
pub fn sea_fights_copy(v: Option<&Value>) -> Value {
    let rows = |k: &str| -> Option<Vec<Value>> {
        arr(v.and_then(|v| v.get(k))).map(|a| a.iter().filter(|r| r.is_array()).cloned().collect())
    };
    let mut out = Map::new();
    out.insert("f".into(), Value::Array(rows("f").unwrap_or_default()));
    out.insert("g".into(), Value::Array(rows("g").unwrap_or_default()));
    if let Some(l) = rows("l") {
        out.insert("l".into(), Value::Array(l));
    }
    if let Some(c) = rows("c") {
        let c = c
            .into_iter()
            .map(|r| {
                let a = r.as_array().cloned().unwrap_or_default();
                let mut row: Vec<Value> = a.iter().take(12).cloned().collect();
                // `[...r.slice(0, 12), r[12]]`: a short row still gains its thirteenth, undefined (null in JSON)
                row.push(a.get(12).cloned().unwrap_or(Value::Null));
                Value::Array(row)
            })
            .collect();
        out.insert("c".into(), Value::Array(c));
    }
    if let Some(nv) = v.and_then(|v| v.get("n")) {
        out.insert("n".into(), nv.clone());
    }
    Value::Object(out)
}

/// `CLIENT_FIELDS`: fields with no value a cheat could want.
pub const CLIENT_FIELDS: [&str; 39] = [
    "v",
    "realmCk",
    "position",
    "pose",
    "readiedSpellIndex",
    "locationKey",
    "talk",
    "interior",
    "dungeon",
    "travelMap",
    "escortingFaces",
    "quickslots",
    "smallerDungeonsState",
    "terrainScale",
    "groundFrame",
    "weather",
    "name",
    "gender",
    "faceIndex",
    "chargenDone",
    "discovery",
    "automap",
    "backStory",
    "lightSourceIndex",
    "skillsRecentlyRaised",
    "previousVampireClan",
    "masterSkillsAsked",
    "masterSkillsInfoSeen",
    "masteryPrompted",
    "testRoom",
    "realmCopy",
    "boardShipPosition",
    "anchorPosition",
    "readyToLevelUp",
    "pendingLevel",
    "pendingBonusPool",
    "practice",
    "lessons",
    "minMetalToHit",
];

/// `PAGE_FIELDS`: fields that still take the page's word.
pub const PAGE_FIELDS: [&str; 58] = [
    "activeEffects",
    "appearances",
    "arena",
    "arenaLeague",
    "bagItems",
    "bagTakes",
    "boatCabinLink",
    "cardRegulars",
    "crimeCommitted",
    "currentBreath",
    "darkBrotherhoodRequirementTally",
    "dragonKeep",
    "factionRep",
    "fatigue",
    "foragingWait",
    "furnishings",
    "gambitCrown",
    "gambitPurses",
    "goldPieces",
    "guildMemberships",
    "haveShownSurrenderDialogue",
    "health",
    "iliacForfeits",
    "items",
    "lastTimePlayerAteOrDrankAtTavern",
    "lefayTribute",
    "legacyBlessings",
    "legalRep",
    "magicka",
    "masterPracticeHeld",
    "masterSkills",
    "maxMagicka",
    "modData",
    "otherItems",
    "pendingFactionRep",
    "portalBook",
    "quest",
    "racialOverridePending",
    "realmHeld",
    "regionConditions",
    "regionPrices",
    "sceneCache",
    "sGroupReputations",
    "skillProgress",
    "skillUseFrac",
    "skillUses",
    "skills",
    "spawns",
    "standing",
    "stewartTribute",
    "survival",
    "thievesGuildRequirementTally",
    "timeForDarkBrotherhoodLetter",
    "timeForThievesGuildLetter",
    "timeToBecomeVampireOrWerebeast",
    "wagonItems",
    "world",
    "worldVariation",
];

/// `BASE_SKILL_SLOTS`: Jumping, Stealth, Swimming, Climbing and Running.
pub const BASE_SKILL_SLOTS: [usize; 5] = [3, 16, 17, 18, 21];
/// `SLOT_FIELDS`.
pub const SLOT_FIELDS: [&str; 3] = ["skills", "skillUses", "skillProgress"];
/// `CAREER_MIRRORS`.
pub const CAREER_MIRRORS: [&str; 2] = ["martialMirror", "arcaneMirror"];
const FALLING: [&str; 2] = ["expiryMinutes", "nights"];
const ROOM_NIGHTS_MOST: f64 = 350.0;
const CLOCK_MAX: f64 = 2_147_483_648.0;

/// `slotField`.
pub fn slot_field(key: &str) -> bool {
    SLOT_FIELDS.contains(&key)
}

/// `slotValue`: a slot's value as the merge compares it: one its field holds, else 0.
pub fn slot_value(key: &str, list: Option<&Value>, i: usize) -> Value {
    match arr(list).and_then(|a| a.get(i)) {
        Some(v) if slot_value_ok(key, v) => v.clone(),
        _ => Value::from(0),
    }
}

/// The owners' live switches: which skill slots and page fields the server holds now, and whether it holds every
/// faction's standing. The host keeps one and changes it as the home's word arrives.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Owners {
    /// `holdAllSkills(true)`: every slot is the server's, not only the five.
    pub all_skills: bool,
    /// `HELD_PAGE`: the page fields the server holds now.
    pub held_page: BTreeSet<String>,
    /// `standingHeld()` (standingReps.js).
    pub standing_held: bool,
    /// The held groups (heldGroups.js), in the order first named.
    pub groups: Vec<String>,
}

/// What `mergeServerFields` answers.
#[derive(Debug, Clone, PartialEq)]
pub struct Merged {
    /// The save to keep.
    pub save: Value,
    /// The fields kept against the page.
    pub kept: Vec<String>,
    /// What to tell the page.
    pub told: Map<String, Value>,
    /// The server's fields after.
    pub fields: Map<String, Value>,
    /// The held clock after.
    pub held: Value,
}

impl Owners {
    /// `SERVER_SKILL_SLOTS`: the slots the server holds now.
    pub fn server_skill_slots(&self) -> Vec<usize> {
        if self.all_skills {
            (0..SKILL_SLOTS).collect()
        } else {
            BASE_SKILL_SLOTS.to_vec()
        }
    }

    /// `holdAllSkills`.
    pub fn hold_all_skills(&mut self, all: bool) {
        self.all_skills = all;
    }

    /// `skillsAllHeld`.
    pub fn skills_all_held(&self) -> bool {
        self.all_skills
    }

    /// `holdPageFields`: the page fields held now (only names of PAGE_FIELDS), the rest the page's again.
    pub fn hold_page_fields(&mut self, keys: Option<&Value>) {
        self.held_page.clear();
        for k in arr(keys).into_iter().flatten().filter_map(Value::as_str) {
            if PAGE_FIELDS.contains(&k) {
                self.held_page.insert(k.to_string());
            }
        }
    }

    /// `heldPageField`.
    pub fn held_page_field(&self, key: &str) -> bool {
        self.held_page.contains(key)
    }

    /// `ownerOf`: `client`, `page` or `server`.
    pub fn owner_of(&self, key: &str) -> &'static str {
        if is_server_field(key) {
            "server"
        } else if CLIENT_FIELDS.contains(&key) {
            "client"
        } else if PAGE_FIELDS.contains(&key) && !self.held_page.contains(key) {
            "page"
        } else {
            "server"
        }
    }

    /// `serverFieldsOf`: the save's server fields, and each slot field whole unless `slots` is false.
    pub fn server_fields_of(&self, save: Option<&Value>, slots: bool) -> Map<String, Value> {
        let mut out = Map::new();
        for (k, v) in rec(save).into_iter().flatten() {
            if self.owner_of(k) == "server" || (slots && slot_field(k)) {
                out.insert(k.clone(), v.clone());
            }
        }
        out
    }

    /// `slotsTaken`: slot field `key` as a checkpoint keeps it, or None when each server slot agrees already.
    pub fn slots_taken(&self, key: &str, have: Option<&Value>, page: Option<&Value>) -> Option<Value> {
        let slots = self.server_skill_slots();
        let agrees = |i: usize| {
            crate::js::strict_eq(Some(&slot_value(key, have, i)), Some(&slot_value(key, page, i)))
                && arr(page).is_none_or(|p| p.get(i).is_none_or(|x| x.is_null() || slot_value_ok(key, x)))
        };
        if slots.iter().all(|&i| agrees(i)) {
            return None;
        }
        let mut out: Vec<Value> = arr(page).cloned().unwrap_or_default();
        for &i in &slots {
            while out.len() <= i {
                out.push(Value::from(0));
            }
            out[i] = slot_value(key, have, i);
        }
        Some(Value::Array(out))
    }

    /// `serverSetOf`: a set of server fields as the judge answers it, or None when it names a field the table does
    /// not.
    pub fn server_set_of<'a>(&self, set: Option<&'a Value>) -> Option<&'a Map<String, Value>> {
        let s = rec(set)?;
        if s.keys().all(|k| self.held_page.contains(k) || is_server_field(k) || slot_field(k)) {
            return Some(s);
        }
        s.keys().all(|k| is_server_field(k) || slot_field(k)).then_some(s)
    }

    /// `mergeServerFields`: a page's save merged with the server's fields. `now` is the wall clock's ms; `held` the
    /// home's held clock run to it.
    ///
    /// shortcut: the held clock is read for its clock fields alone (dfo-travel `held_of`); the books a home's clock
    /// also carries pass through as given, not re-read. Upgrade when the home's books are ported.
    pub fn merge_server_fields(
        &self,
        fields: &Map<String, Value>,
        save: &Map<String, Value>,
        now: f64,
        held: Option<&Value>,
    ) -> Merged {
        let mut out = save.clone();
        let mut kept: Vec<String> = Vec::new();
        let mut keys: Vec<&String> = fields.keys().collect();
        for k in save.keys() {
            if !fields.contains_key(k) {
                keys.push(k);
            }
        }
        let put = |out: &mut Map<String, Value>, key: &str, take: Option<Value>| match take {
            None => {
                out.remove(key);
            }
            Some(v) => {
                out.insert(key.to_string(), v);
            }
        };
        for key in keys {
            if self.owner_of(key) != "server" {
                continue;
            }
            let rule = server_rule(key).unwrap_or("act");
            if rule == "night" || key == "held" {
                continue;
            }
            let have = fields.get(key.as_str());
            let page = save.get(key.as_str());
            if same_value(compared(key, have).as_ref(), compared(key, page).as_ref()) {
                continue;
            }
            let mut said = true;
            let mut take: Option<Value> = have.cloned();
            let mut is_page = false;
            if rule == "clock" {
                let (t, s) = clock_taken(key, have, page, now);
                take = t;
                said = s;
                is_page = crate::js::strict_eq(take.as_ref(), page);
            } else if nullish(have) && empty(page) {
                is_page = true;
            } else if rule == "once" && unset(have) {
                is_page = true;
            } else if rule == "rises" && is_safe(page) && !(crate::js::to_number(have) >= n(page).unwrap_or(f64::NAN)) {
                is_page = true;
            } else if rule == "book" && book_within(have, page) {
                is_page = true;
            } else if rule == "falls" && falls_within(have, page) {
                is_page = true;
            } else if key == "factionRep" && self.held_page.contains(key) && self.standing_held {
                take = Some(all_reps_over(page, have));
                is_page = identical_over(page, have, true);
            } else if key == "factionRep" && self.held_page.contains(key) {
                take = Some(guild_reps_over(page, have));
                is_page = identical_over(page, have, false);
            }
            if is_page {
                continue;
            }
            put(&mut out, key, take);
            if !said {
                continue;
            }
            if page.is_some() || is_server_field(key) {
                kept.push(key.clone());
            }
        }
        for key in SLOT_FIELDS {
            let Some(take) = self.slots_taken(key, fields.get(key), save.get(key)) else { continue };
            out.insert(key.into(), take);
            kept.push(key.into());
        }
        let clock_of = |v: Option<&Value>| v.and_then(|v| dfo_travel::held::held_of(v).map(|h| held_value(v, &h)));
        let mut clock = clock_of(held)
            .or_else(|| clock_of(fields.get("held")))
            .unwrap_or_else(|| serde_json::to_value(dfo_travel::held::new_held()).unwrap_or(Value::Null));
        if !same_value(fields.get("restNightAt"), save.get("restNightAt")) {
            let was =
                if is_safe(fields.get("restNightAt")) { n(fields.get("restNightAt")).unwrap_or(-1.0) } else { -1.0 };
            let stamp =
                if is_safe(save.get("restNightAt")) { n(save.get("restNightAt")).unwrap_or(-1.0) } else { -1.0 };
            let cm = out.get("classicMinutes");
            let rises = stamp > was && sane_clock(cm) && stamp <= n(cm).unwrap_or(f64::NAN);
            let h = dfo_travel::held::held_of(&clock);
            match h.filter(|h| rises && dfo_travel::held::night_held_open(h)) {
                Some(h) => clock = held_value(&clock, &dfo_travel::held::held_night(&h)),
                None => {
                    put(&mut out, "restNightAt", fields.get("restNightAt").cloned());
                    kept.push("restNightAt".into());
                }
            }
        }
        if !same_value(save.get("held"), Some(&clock)) {
            out.insert("held".into(), clock.clone());
            if save.contains_key("held") {
                kept.push("held".into());
            }
        }
        let out = with_mirrors(out);
        let mut told = Map::new();
        for key in &kept {
            if is_server_field(key) || slot_field(key) {
                told.insert(key.clone(), out.get(key.as_str()).cloned().unwrap_or(Value::Null));
            }
        }
        for key in &kept {
            if self.held_page.contains(key.as_str()) {
                told.insert(key.clone(), out.get(key.as_str()).cloned().unwrap_or(Value::Null));
            }
        }
        let save_v = Value::Object(out);
        let fields_after = self.server_fields_of(Some(&save_v), true);
        Merged { save: save_v, kept, told, fields: fields_after, held: clock }
    }
}

/// A held clock as a value: the clock fields `h` holds, over the other keys of the value it was read from.
fn held_value(from: &Value, h: &dfo_travel::held::Held) -> Value {
    let mut out = Map::new();
    let clock = serde_json::to_value(h).unwrap_or(Value::Null);
    let clock = clock.as_object().cloned().unwrap_or_default();
    for k in ["minutes", "seconds", "raise", "train", "night", "lo"] {
        if let Some(v) = clock.get(k) {
            out.insert(k.into(), v.clone());
        }
    }
    for (k, v) in from.as_object().into_iter().flatten() {
        if !["minutes", "seconds", "raise", "train", "night", "lo"].contains(&k.as_str()) {
            out.insert(k.clone(), v.clone());
        }
    }
    Value::Object(out)
}

/// Whether `guildRepsOver(page, have)` (or `allRepsOver`) answers `page` itself: it does when nothing moved, or
/// when either is no saved store.
fn identical_over(page: Option<&Value>, have: Option<&Value>, all: bool) -> bool {
    let over = if all { all_reps_over(page, have) } else { guild_reps_over(page, have) };
    page.is_some_and(|p| &over == p) || (page.is_none() && over.is_null())
}

/// `canonical`: JSON with each object's keys in order.
pub fn canonical(v: Option<&Value>) -> String {
    match v {
        None => "null".into(),
        Some(Value::Array(a)) => format!("[{}]", a.iter().map(|x| canonical(Some(x))).collect::<Vec<_>>().join(",")),
        Some(Value::Object(m)) => {
            let sorted: BTreeMap<Vec<u16>, (&String, &Value)> =
                m.iter().map(|(k, x)| (k.encode_utf16().collect(), (k, x))).collect();
            let body: Vec<String> = sorted
                .values()
                .map(|(k, x)| format!("{}:{}", serde_json::to_string(k).unwrap_or_default(), canonical(Some(x))))
                .collect();
            format!("{{{}}}", body.join(","))
        }
        Some(Value::Number(x)) => {
            let f = x.as_f64().unwrap_or(f64::NAN);
            if f.is_finite() {
                crate::js::number_to_string(f)
            } else {
                "null".into()
            }
        }
        Some(other) => serde_json::to_string(other).unwrap_or_default(),
    }
}

fn unset(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null) | Some(Value::Bool(false))) || v.and_then(Value::as_str) == Some("")
}

fn empty(v: Option<&Value>) -> bool {
    unset(v) || arr(v).is_some_and(Vec::is_empty) || rec(v).is_some_and(Map::is_empty)
}

/// `sameValue`: two values the same, a missing field equal to null.
pub fn same_value(a: Option<&Value>, b: Option<&Value>) -> bool {
    (nullish(a) && nullish(b)) || canonical(a) == canonical(b)
}

/// `bookWithin`: whether the page's book is the server's with entries taken out or moved.
pub fn book_within(have: Option<&Value>, page: Option<&Value>) -> bool {
    let Some(page) = arr(page) else { return false };
    let mut left: BTreeMap<String, usize> = BTreeMap::new();
    for e in arr(have).into_iter().flatten() {
        *left.entry(canonical(Some(e))).or_default() += 1;
    }
    for e in page {
        match left.get_mut(&canonical(Some(e))) {
            Some(n) if *n > 0 => *n -= 1,
            _ => return false,
        }
    }
    true
}

fn room_identity(r: &Map<String, Value>) -> String {
    let m: Map<String, Value> =
        r.iter().filter(|(k, _)| !FALLING.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
    canonical(Some(&Value::Object(m)))
}

fn room_fell(h: &Map<String, Value>, p: &Map<String, Value>) -> bool {
    let (Some(pe), Some(he)) = (fin(p.get("expiryMinutes")), fin(h.get("expiryMinutes"))) else { return false };
    if pe > he {
        return false;
    }
    let most = if is_safe(h.get("nights")) { n(h.get("nights")).unwrap_or(0.0) } else { ROOM_NIGHTS_MOST };
    match p.get("nights") {
        None => !is_safe(h.get("nights")),
        Some(x) => whole(Some(x), 0.0, most),
    }
}

/// `fallsWithin`: whether the page's rooms are the server's with some gone or ending sooner.
pub fn falls_within(have: Option<&Value>, page: Option<&Value>) -> bool {
    let Some(page) = arr(page) else { return false };
    let mut left: Vec<(&Map<String, Value>, String)> =
        arr(have).into_iter().flatten().filter_map(Value::as_object).map(|h| (h, room_identity(h))).collect();
    for p in page {
        let Some(p) = p.as_object() else { return false };
        let id = room_identity(p);
        let Some(i) = left.iter().position(|(h, hid)| *hid == id && room_fell(h, p)) else { return false };
        left.remove(i);
    }
    true
}

/// `bareCareer`: a career without its mirrors.
pub fn bare_career(career: Option<&Value>) -> Option<Value> {
    let Some(m) = rec(career) else { return career.cloned() };
    let mut out = m.clone();
    for k in CAREER_MIRRORS {
        out.remove(k);
    }
    Some(Value::Object(out))
}

/// `careerWithMirrors`: each path's mirror written from the save's own fields.
pub fn career_with_mirrors(career: Option<&Value>, save: &Value) -> Option<Value> {
    if rec(career).is_none() {
        return career.cloned();
    }
    let mut out = bare_career(career).and_then(|c| c.as_object().cloned()).unwrap_or_default();
    let g = |k: &str| save.get(k).cloned();
    let mut mirror = |name: &str, parts: &[(&str, Option<Value>)]| {
        let mut m = Map::new();
        for (k, v) in parts {
            if let Some(v) = v {
                m.insert((*k).into(), v.clone());
            }
        }
        out.insert(name.into(), Value::Object(m));
    };
    if crate::js::truthy(save.get("martialPath")) {
        mirror("martialMirror", &[("path", g("martialPath")), ("of", g("characterId"))]);
    }
    mirror("arcaneMirror", &[("path", g("arcanePath")), ("prompted", g("pathPrompted")), ("of", g("characterId"))]);
    Some(Value::Object(out))
}

fn guilds_compared(v: Option<&Value>) -> Value {
    let book = |b: Option<&Value>| rec(b).cloned().map_or(Value::Object(Map::new()), Value::Object);
    match rec(v) {
        Some(m) if m.contains_key("mortal") && m.contains_key("vampire") => {
            serde_json::json!({ "mortal": book(m.get("mortal")), "vampire": book(m.get("vampire")) })
        }
        _ => serde_json::json!({ "mortal": book(v), "vampire": {} }),
    }
}

fn compared(key: &str, v: Option<&Value>) -> Option<Value> {
    match key {
        "career" => bare_career(v),
        "guildMemberships" => Some(guilds_compared(v)),
        _ => v.cloned(),
    }
}

fn with_mirrors(save: Map<String, Value>) -> Map<String, Value> {
    if rec(save.get("career")).is_none() {
        return save;
    }
    let sv = Value::Object(save);
    let career = career_with_mirrors(sv.get("career"), &sv);
    let mut save = match sv {
        Value::Object(m) => m,
        _ => Map::new(),
    };
    if canonical(career.as_ref()) != canonical(save.get("career")) {
        if let Some(c) = career {
            save.insert("career".into(), c);
        }
    }
    save
}

fn sane_clock(v: Option<&Value>) -> bool {
    fin(v).is_some_and(|x| (0.0..CLOCK_MAX).contains(&x))
}

/// `clockTaken`: a clock as a checkpoint keeps it, and whether the page's word was refused.
fn clock_taken(key: &str, have: Option<&Value>, page: Option<&Value>, now: f64) -> (Option<Value>, bool) {
    if !sane_clock(page) {
        return (have.cloned(), true);
    }
    let floor = dfo_motor::jsmath::floor;
    let floored = floor(n(page).unwrap_or(0.0));
    let v = if key == "worldMinutes" {
        dfo_motor::jsmath::min(floored, floor(dfo_travel::clock::shared_classic_minutes(now)))
    } else {
        floored
    };
    if sane_clock(have) && v < floor(n(have).unwrap_or(0.0)) {
        return (have.cloned(), true);
    }
    // `[v, v !== floored]`: the page's own number where it was whole already, so `take === page` holds
    let take = if Some(v) == n(page) { page.cloned() } else { Some(crate::net::v::num(v)) };
    (take, v != floored)
}

/// `summaryOwned`: the page's tile summary with the level, the class's name and the race read from the save.
pub fn summary_owned(summary: Option<&Value>, save: Option<&Value>) -> Option<Value> {
    let Some(m) = rec(summary) else { return summary.cloned() };
    let mut out = m.clone();
    let s = |k: &str| save.and_then(|s| s.get(k));
    out.insert(
        "level".into(),
        if is_safe(s("level")) { s("level").cloned().unwrap_or(Value::Null) } else { Value::Null },
    );
    let name = s("career").and_then(|c| c.get("name")).filter(|v| v.is_string()).cloned();
    out.insert("className".into(), name.unwrap_or(Value::Null));
    out.insert("race".into(), s("race").filter(|v| v.is_string()).cloned().unwrap_or(Value::Null));
    Some(Value::Object(out))
}

/// What `withActSlots` answers.
#[derive(Debug, Clone, PartialEq)]
pub struct ActSlots {
    pub save: Map<String, Value>,
    pub told: Map<String, Value>,
    /// The uses' shift by slot (`d`), in slot order.
    pub d: BTreeMap<usize, f64>,
    pub rest: Map<String, Value>,
}

/// `withActSlots`: an act's slot fields written into `save` from `judged`, the save the judge read.
pub fn with_act_slots(save: &Map<String, Value>, judged: Option<&Value>, set: &Map<String, Value>) -> ActSlots {
    let mut out = save.clone();
    let mut rest = Map::new();
    let mut told = Map::new();
    let mut d = BTreeMap::new();
    for (key, v) in set {
        let Some(list) = v.as_array().filter(|_| slot_field(key)) else {
            rest.insert(key.clone(), v.clone());
            continue;
        };
        let was_v =
            judged.and_then(|j| j.get(key.as_str())).filter(|w| w.is_array()).cloned().unwrap_or(Value::Array(vec![]));
        let was = was_v.as_array().cloned().unwrap_or_default();
        if key == "skillUses" {
            for i in 0..list.len() {
                let a = slot_value(key, Some(v), i).as_f64().unwrap_or(0.0);
                let b = slot_value(key, Some(&was_v), i).as_f64().unwrap_or(0.0);
                let n = a - b;
                if n != 0.0 && !n.is_nan() {
                    d.insert(i, n);
                }
            }
            continue;
        }
        let mut now: Vec<Value> = out.get(key.as_str()).and_then(Value::as_array).cloned().unwrap_or_default();
        for (i, x) in list.iter().enumerate() {
            if same_value(Some(x), was.get(i)) {
                continue;
            }
            while now.len() <= i {
                now.push(Value::from(0));
            }
            now[i] = x.clone();
        }
        out.insert(key.clone(), Value::Array(now.clone()));
        told.insert(key.clone(), Value::Array(now));
    }
    ActSlots { save: out, told, d, rest }
}

/// `withServerSet`: `save` with the server's `set` written in (a null in the set is written as null), and the
/// career's mirrors after it.
pub fn with_server_set(save: &Map<String, Value>, set: &Map<String, Value>) -> Map<String, Value> {
    let mut out = save.clone();
    for (k, v) in set {
        out.insert(k.clone(), v.clone());
    }
    with_mirrors(out)
}
