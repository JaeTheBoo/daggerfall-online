//! The Witches' Festival: its law (`src/net/festivalLaw.js`), what a foe is to it (`src/systems/festival/
//! src/systems/festival/festivalFoes.js`) and its item rows (`src/systems/festival/festivalRows.js`). The account service holds every Soul Cake an account has;
//! the pack's cakes are the count's face ([`cake`]). The page's half of the economy is [`client`], its words [`words`],
//! and the page's rest after a refusal, shared with the Battle Pass, [`rest`].
//!
//! Full paths of the JS this module ports: `src/systems/festival/festivalFoes.js`,
//! `src/systems/festival/festivalRows.js`.

pub mod cake;
pub mod client;
pub mod rest;
pub mod words;

use dfo_quest::questlines::acts::{ACT_KINDS, ACT_NOT_FOUND, ACT_WARDEN};
use serde_json::Value;

/// One festival: its id, its first and end instant (UTC ms; the end is not inside), and its own night's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Festival {
    pub id: &'static str,
    pub from_ms: f64,
    pub to_ms: f64,
    pub eve_from_ms: f64,
    pub eve_to_ms: f64,
}
/// `FESTIVALS`: 2026's opens 20 October and closes at the end of 7 November.
pub const FESTIVALS: [Festival; 1] = [Festival {
    id: "witches-2026",
    from_ms: 1_792_454_400_000.0,
    to_ms: 1_794_096_000_000.0,
    eve_from_ms: 1_793_404_800_000.0,
    eve_to_ms: 1_793_491_200_000.0,
}];
/// `festivalAt(nowMs)`: the festival open then.
pub fn festival_at(now_ms: f64) -> Option<&'static Festival> {
    if !now_ms.is_finite() {
        return None;
    }
    FESTIVALS.iter().find(|f| now_ms >= f.from_ms && now_ms < f.to_ms)
}
pub fn festival_open(now_ms: f64) -> bool {
    festival_at(now_ms).is_some()
}
/// `festivalNext(nowMs)`: the festival open now or the next to come.
pub fn festival_next(now_ms: f64) -> Option<&'static Festival> {
    festival_at(now_ms).or_else(|| FESTIVALS.iter().find(|f| f.from_ms > now_ms))
}

/// The sky's Witches' Festival (13 Frostfall, holiday 43) and Tales and Tallows (3 Hearthfire, holiday 38), by their
/// day of the year (`holidayDayOfYear`).
pub const FESTIVAL_NIGHT_DAYS: [f64; 2] = [283.0, 243.0];
pub const FIND_NIGHT_MULT: f64 = 2.0;
/// `festivalNight(dayOfYear)`.
pub fn festival_night(day_of_year: f64) -> bool {
    FESTIVAL_NIGHT_DAYS.contains(&day_of_year)
}
/// `festivalEve(nowMs)`: inside an open festival's own night (31 October, UTC).
pub fn festival_eve(now_ms: f64) -> bool {
    festival_at(now_ms).is_some_and(|f| now_ms >= f.eve_from_ms && now_ms < f.eve_to_ms)
}
/// `deadWalk(dayOfYear, nowMs)`: the sky's night, or the festival's own.
pub fn dead_walk(day_of_year: f64, now_ms: f64) -> bool {
    festival_night(day_of_year) || festival_eve(now_ms)
}

pub const SOUL_CAKE_TEMPLATE: i64 = 2000;
pub const HEARTH_OFFERING_TEMPLATE: i64 = 2001;

/// `FIND_SOURCES`: a find's source, the chance the service's die gives it and its count.
pub const FIND_SOURCES: [(&str, f64, f64); 11] = [
    ("foe", 0.25, 1.0),
    ("undead", 0.5, 1.0),
    ("daedra", 0.5, 1.0),
    ("elite", 1.0, 2.0),
    ("gather", 0.2, 1.0),
    ("make", 0.3, 1.0),
    ("loot", 0.3, 1.0),
    ("tavern", 1.0, 2.0),
    ("sea", 0.5, 2.0),
    ("world", 1.0, 2.0),
    ("endgame", 1.0, 4.0),
];
pub fn is_find_source(s: &str) -> bool {
    FIND_SOURCES.iter().any(|r| r.0 == s)
}
pub const FIND_ASKS_PER_DAY: f64 = 1500.0;
pub const FIND_CAKES_PER_DAY: f64 = 120.0;
/// `findCount(source, dayOfYear, nowMs)`: the source's count, twice while the dead walk.
pub fn find_count(source: &str, day_of_year: f64, now_ms: f64) -> f64 {
    FIND_SOURCES
        .iter()
        .find(|r| r.0 == source)
        .map_or(0.0, |r| r.2 * if dead_walk(day_of_year, now_ms) { FIND_NIGHT_MULT } else { 1.0 })
}

pub const OFFERING_STOCK_MAX: f64 = 60.0;
pub const OFFERING_FILL: f64 = 10.0;
pub const OFFERING_TAKE: f64 = 1.0;
pub const HEARTHKEEPER_GIVEN: f64 = 25.0;
pub const SOULCAKE_TAKEN: f64 = 10.0;
pub const QL_STARWARDEN_CAKES: f64 = 30.0;

pub const WYRD_PIECE_IDS: [&str; 9] = [
    "wyrd-hood",
    "wyrd-right-mantle",
    "wyrd-left-mantle",
    "wyrd-robe",
    "wyrd-gloves",
    "wyrd-greaves",
    "wyrd-boots",
    "wyrd-hearthward",
    "wyrd-athame",
];
pub const FESTIVAL_CARD_IDS: [&str; 6] =
    ["warlock", "thaumaturge", "glenmoril-witch", "demonologist", "tales-and-tallows", "spectre-of-lysandus"];
pub const FESTIVAL_ICONS: [&str; 4] = ["tallowskull", "twinmoons", "wyrdcauldron", "soulcake"];

/// A ware of the Wyrd Sister's: `kind:key` and its price in cakes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ware {
    pub id: String,
    pub kind: &'static str,
    pub key: &'static str,
    pub price: u32,
}
fn ware(kind: &'static str, key: &'static str, price: u32) -> Ware {
    Ware { id: format!("{kind}:{key}"), kind, key, price }
}
/// `FESTIVAL_WARES`, in the window's order.
pub fn festival_wares() -> Vec<Ware> {
    let mut w = vec![
        ware("title", "witchwarden", 60),
        ware("aura", "witchfire", 150),
        ware("icon", "tallowskull", 40),
        ware("icon", "twinmoons", 40),
        ware("icon", "wyrdcauldron", 40),
        ware("item", "offering", 5),
    ];
    w.extend(WYRD_PIECE_IDS.iter().map(|id| {
        ware(
            "piece",
            id,
            if *id == "wyrd-athame" {
                60
            } else if *id == "wyrd-robe" {
                50
            } else {
                40
            },
        )
    }));
    w.extend(FESTIVAL_CARD_IDS.iter().map(|id| ware("card", id, if *id == "spectre-of-lysandus" { 45 } else { 20 })));
    w
}
/// `wareById(id)`.
pub fn ware_by_id(id: &str) -> Option<Ware> {
    festival_wares().into_iter().find(|w| w.id == id)
}
/// `bowlWare(w)`: the Hearth Offering, a bowl the account's count holds.
pub fn bowl_ware(w: Option<&Ware>) -> bool {
    w.is_some_and(|w| w.kind == "item" && w.key == "offering")
}
/// `accountWare(w)`: a title, an aura or an icon - bought once and kept.
pub fn account_ware(w: Option<&Ware>) -> bool {
    w.is_some_and(|w| matches!(w.kind, "title" | "aura" | "icon"))
}
/// `festivalWaresHeld(col)`: the account wares a stored column (space-separated ids) holds.
pub fn festival_wares_held(col: &str) -> Vec<String> {
    col.split(' ').filter(|id| account_ware(ware_by_id(id).as_ref())).map(str::to_string).collect()
}
/// `SALE_RID_RE`: twelve lowercase hex digits.
pub fn sale_rid_ok(rid: &str) -> bool {
    rid.len() == 12 && rid.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The walking dead and the summoned (`FESTIVAL_UNDEAD`, `FESTIVAL_SUMMONED`, MobileTypes ids).
pub const FESTIVAL_UNDEAD: [f64; 9] = [15.0, 17.0, 18.0, 19.0, 23.0, 28.0, 30.0, 32.0, 33.0];
pub const FESTIVAL_SUMMONED: [f64; 9] = [25.0, 26.0, 27.0, 29.0, 31.0, 35.0, 36.0, 37.0, 38.0];
fn mobile_of(e: &Value) -> Option<f64> {
    e.get("mobileType").and_then(Value::as_f64)
}
/// `hallowedFoe(e)`: the dead or the summoned.
pub fn hallowed_foe(e: &Value) -> bool {
    mobile_of(e).is_some_and(|m| FESTIVAL_UNDEAD.contains(&m) || FESTIVAL_SUMMONED.contains(&m))
}
/// `foeFindSource(e)`: `elite`, `undead`, `daedra` or `foe`; none for a world boss's body (its deed is its find).
pub fn foe_find_source(e: &Value) -> Option<&'static str> {
    if e.get("worldBoss") == Some(&Value::Bool(true)) {
        return None;
    }
    if e.get("eliteFoe") == Some(&Value::Bool(true))
        || e.get("champion").and_then(Value::as_str).is_some_and(|c| !c.is_empty())
    {
        return Some("elite");
    }
    match mobile_of(e) {
        Some(m) if FESTIVAL_UNDEAD.contains(&m) => Some("undead"),
        Some(m) if FESTIVAL_SUMMONED.contains(&m) => Some("daedra"),
        _ => Some("foe"),
    }
}
/// `KNIGHT_CITY_WATCH`.
pub const KNIGHT_CITY_WATCH: f64 = 146.0;
/// A kill that never pays (Renown's rule): the city watch, and the player's own ally.
pub fn never_pays(e: &Value) -> bool {
    mobile_of(e) == Some(KNIGHT_CITY_WATCH)
        || e.get("team").and_then(Value::as_str) == Some("PlayerAlly")
        || e.get("mobileTeam").and_then(Value::as_str) == Some("PlayerAlly")
}
/// An act's family as a find asks it (`ACT_KINDS[kind]`), none for an act that is no deed (`ACT_NOT_FOUND`).
pub fn act_find_family(kind: &str) -> Option<&'static str> {
    if ACT_NOT_FOUND.contains(&kind) {
        return None;
    }
    if kind == ACT_WARDEN {
        return Some("endgame");
    }
    ACT_KINDS.iter().find(|(k, _)| *k == kind).map(|(_, g)| *g)
}

/// The rows the item law reads (`SOUL_CAKE_LAW_ROW`, `HEARTH_OFFERING_LAW_ROW`): bound, stacked, pack-only, weightless.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceRow {
    pub index: i64,
    pub base_weight: f64,
    pub hit_points: f64,
    pub base_price: f64,
    pub rarity: f64,
}
pub const SOUL_CAKE_LAW_ROW: FaceRow =
    FaceRow { index: SOUL_CAKE_TEMPLATE, base_weight: 0.0, hit_points: 1.0, base_price: 0.0, rarity: 20.0 };
pub const HEARTH_OFFERING_LAW_ROW: FaceRow =
    FaceRow { index: HEARTH_OFFERING_TEMPLATE, base_weight: 0.0, hit_points: 100.0, base_price: 0.0, rarity: 20.0 };
