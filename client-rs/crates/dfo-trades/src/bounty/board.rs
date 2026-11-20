//! The town's bounty board (`src/systems/bounty/bountyBoard.js`): what a board posts on a day, as a pure function of
//! the day, the town's pixel, the slot and the reader's level; the purse, the piece's rule, the ids, the stories, the
//! ledger a hunter keeps and the party's word on the wire.
//!
//! CLIENT-DECIDES: the purse (`bounty_gold`) and the piece's rule (`bounty_item_rule`) are the page's numbers; the home
//! rolls the paid reward (`spoilHome.js servedReward`), the page says them on the notice.

use std::collections::HashSet;

use dfo_motor::jsmath;
use serde::Serialize;
use serde_json::{Map, Value};

use super::js::{self, items, number, safe_int, slice16, string_of, truthy};

/// gameDate.js `MINUTES_PER_DAY`.
pub const MINUTES_PER_DAY: f64 = 1440.0;
/// wire.js `BOUNTY_POSE_MAX`: the most bounty rows one party pose carries.
pub const BOUNTY_POSE_MAX: usize = 8;
pub const BOUNTY_VENDOR: &str = "bountyBoard";
pub const BOUNTIES_PER_DAY: i64 = 4;
pub const BOUNTY_ACTIVE_MAX: usize = 4;
pub const BOUNTY_MIN_PX: i64 = 4;
pub const BOUNTY_MAX_PX: i64 = 10;
pub const BOUNTY_PACK_MIN: i64 = 4;
pub const BOUNTY_PACK_MAX: i64 = 8;
pub const BOUNTY_DUNGEON_PACK_MIN: i64 = 2;
pub const BOUNTY_DUNGEON_PACK_MAX: i64 = 4;
pub const BOUNTY_LIFETIME_MINUTES: f64 = MINUTES_PER_DAY;
pub const BOUNTY_LEVEL_MAX: i64 = 99;
pub const BOUNTY_DUNGEON_SLOTS_MAX: usize = 2;
pub const BOUNTY_LEDGER_VERSION: i64 = 2;

/// wire.js `worldPixelOk`: a whole number inside the world's grid.
pub fn world_pixel_ok(v: i64) -> bool {
    v.abs() < 8192
}

/// One rung of the ladder: the levels it serves, its own beasts (weakest first) and their level band.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tier {
    pub min: i64,
    /// `Infinity` for the top tier.
    pub max: f64,
    pub foes: &'static [i64],
    pub levels: (f64, f64),
}

pub const BOUNTY_TIERS: [Tier; 5] = [
    Tier { min: 1, max: 3.0, foes: &[0, 3, 6], levels: (1.0, 4.0) },
    Tier { min: 4, max: 5.0, foes: &[4, 5, 7], levels: (4.0, 5.0) },
    Tier { min: 6, max: 10.0, foes: &[8, 12, 13, 15, 17], levels: (5.0, 10.0) },
    Tier { min: 11, max: 14.0, foes: &[16, 19, 20, 21], levels: (10.0, 13.0) },
    Tier { min: 15, max: f64::INFINITY, foes: &[22, 23, 24, 27], levels: (14.0, f64::INFINITY) },
];

/// The board's beasts: id, the kind of trouble (the stories' key), the English word for a pack of them.
const FOES: &[(i64, &str, &str)] = &[
    (0, "vermin", "Rats"),
    (1, "dread", "Imps"),
    (2, "beast", "Spriggans"),
    (3, "vermin", "Giant Bats"),
    (4, "beast", "Grizzly Bears"),
    (5, "beast", "Sabretooth Tigers"),
    (6, "vermin", "Spiders"),
    (7, "orc", "Orcs"),
    (8, "beast", "Centaurs"),
    (10, "beast", "Nymphs"),
    (12, "orc", "Orc Sergeants"),
    (13, "beast", "Harpies"),
    (15, "undead", "Skeletal Warriors"),
    (16, "giant", "Giants"),
    (17, "undead", "Zombies"),
    (18, "undead", "Ghosts"),
    (19, "undead", "Mummies"),
    (20, "vermin", "Giant Scorpions"),
    (21, "orc", "Orc Shamans"),
    (22, "dread", "Gargoyles"),
    (23, "undead", "Wraiths"),
    (24, "orc", "Orc Warlords"),
    (25, "dread", "Frost Daedra"),
    (26, "dread", "Fire Daedra"),
    (27, "dread", "Daedroths"),
    (29, "dread", "Daedra Seducers"),
    (32, "undead", "Liches"),
    (33, "undead", "Ancient Liches"),
    (34, "beast", "Dragonlings"),
    (35, "dread", "Fire Atronachs"),
    (36, "dread", "Iron Atronachs"),
    (37, "dread", "Flesh Atronachs"),
    (38, "dread", "Ice Atronachs"),
    (40, "beast", "Dragonlings"),
    (256, "orc", "Goblins"),
    (258, "orc", "Lizard Men"),
    (259, "orc", "Lizard Warriors"),
    (260, "vermin", "Bats"),
    (261, "dread", "Medusas"),
    (262, "beast", "Wolves"),
    (263, "beast", "Snow Wolves"),
    (266, "undead", "Skeletal Soldiers"),
    (267, "beast", "Dogs"),
    (269, "giant", "Minotaurs"),
    (271, "vermin", "Blood Spiders"),
    (272, "giant", "Trolls"),
    (273, "undead", "Gloom Wraiths"),
    (274, "undead", "Faded Ghosts"),
    (277, "undead", "Ghouls"),
    (278, "beast", "Boars"),
    (279, "beast", "Land Dreughs"),
    (280, "beast", "Mountain Lions"),
    (281, "vermin", "Mudcrabs"),
    (282, "giant", "Ogres"),
    (283, "dread", "Will-o'-wisps"),
    (288, "vermin", "Scamps"),
    (289, "dread", "Centurion Spheres"),
];

fn foe_row(id: i64) -> Option<&'static (i64, &'static str, &'static str)> {
    FOES.iter().find(|r| r.0 == id)
}

/// `bountyNames(id)`: whether the board has words for a beast.
pub fn bounty_names(id: f64) -> bool {
    js::is_safe_integer(id) && foe_row(id as i64).is_some()
}

/// `bountyFoesWord(id)`: the board's word for a pack of a beast; "beasts" for one it has none for.
pub fn bounty_foes_word(id: f64) -> &'static str {
    if js::is_safe_integer(id) {
        if let Some(r) = foe_row(id as i64) {
            return r.2;
        }
    }
    "beasts"
}

fn kind_of(id: i64) -> &'static str {
    foe_row(id).map_or("beast", |r| r.1)
}

/// `clampLevel(level)`: a whole level, 1 to 99 (NaN and 0 read as 1).
pub fn clamp_level(level: f64) -> i64 {
    let l = if level.is_nan() || level == 0.0 { 1.0 } else { level.trunc() };
    l.clamp(1.0, BOUNTY_LEVEL_MAX as f64) as i64
}

/// `bountyTierFor(level)`.
pub fn bounty_tier_for(level: f64) -> &'static Tier {
    let l = clamp_level(level);
    BOUNTY_TIERS.iter().find(|t| l >= t.min && (l as f64) <= t.max).unwrap_or(&BOUNTY_TIERS[4])
}

/// `bountyTierIndex(level)`: 0..4.
pub fn bounty_tier_index(level: f64) -> usize {
    let t = bounty_tier_for(level);
    BOUNTY_TIERS.iter().position(|x| x == t).unwrap_or(4)
}

/// `bountyQuarry(level, wild)`: the beasts a tier hunts about a town, of the land's own wild (`[id, level]`) where
/// it holds any the board can name, those nearest the tier's band, weakest first; else the ladder's.
pub fn bounty_quarry(level: f64, wild: Option<&[(f64, f64)]>) -> Vec<i64> {
    let tier = bounty_tier_for(level);
    let land: Vec<(i64, f64)> = wild
        .unwrap_or(&[])
        .iter()
        .filter(|(id, lv)| bounty_names(*id) && lv.is_finite())
        .map(|&(id, lv)| (id as i64, lv))
        .collect();
    if land.is_empty() {
        return tier.foes.to_vec();
    }
    let (lo, hi) = tier.levels;
    let off = |lv: f64| {
        if lv < lo {
            lo - lv
        } else if lv > hi {
            lv - hi
        } else {
            0.0
        }
    };
    let best = land.iter().map(|&(_, lv)| off(lv)).fold(f64::INFINITY, f64::min);
    let mut near: Vec<(i64, f64)> = land.into_iter().filter(|&(_, lv)| off(lv) == best).collect();
    near.sort_by(|a, b| {
        let d = a.1 - b.1;
        if d != 0.0 && !d.is_nan() {
            d.partial_cmp(&0.0).unwrap()
        } else {
            a.0.cmp(&b.0)
        }
    });
    near.into_iter().map(|(id, _)| id).collect()
}

/// What a full open-ground pack of eight pays in tiers 1 to 4.
pub const BOUNTY_FULL_PURSE: [f64; 4] = [50.0, 75.0, 90.0, 100.0];

/// `purseShare(n)`: 4 -> 0.6 ... 8 -> 1.
pub fn purse_share(n: f64) -> f64 {
    let k = i64::from(js::to_int32(n)).clamp(BOUNTY_PACK_MIN, BOUNTY_PACK_MAX);
    0.6 + 0.1 * (k - BOUNTY_PACK_MIN) as f64
}

/// `bountyGold(level, count, mobileType, underground, foesList)`.
pub fn bounty_gold(level: f64, count: f64, mobile_type: i64, underground: bool, foes_list: Option<&[i64]>) -> f64 {
    let l = clamp_level(level) as f64;
    let c = i64::from(js::to_int32(count));
    let n = if underground {
        BOUNTY_PACK_MIN + 2 * (c.clamp(BOUNTY_DUNGEON_PACK_MIN, BOUNTY_DUNGEON_PACK_MAX) - BOUNTY_DUNGEON_PACK_MIN)
    } else {
        c.clamp(BOUNTY_PACK_MIN, BOUNTY_PACK_MAX)
    };
    let tier = bounty_tier_index(l);
    if tier < BOUNTY_FULL_PURSE.len() {
        return js::round(BOUNTY_FULL_PURSE[tier] * purse_share(n as f64));
    }
    let foes = foes_list.unwrap_or(bounty_tier_for(l).foes);
    let rank = foes.iter().position(|&f| f == mobile_type).unwrap_or(0) as f64;
    let strength = if foes.len() > 1 { rank / (foes.len() - 1) as f64 } else { 1.0 };
    150.0 + 10.0 * (n - BOUNTY_PACK_MIN) as f64 + js::round(10.0 * strength)
}

/// `bountyItemRule(level)`: the share of its condition the piece arrives with, and its chance of Magic.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemRule {
    pub condition: f64,
    pub magic_chance: f64,
}

pub fn bounty_item_rule(level: f64) -> ItemRule {
    let l = clamp_level(level);
    if l <= 3 {
        ItemRule { condition: 0.5, magic_chance: 0.0 }
    } else if l <= 5 {
        ItemRule { condition: 0.75, magic_chance: 0.5 }
    } else {
        ItemRule { condition: 1.0, magic_chance: 0.5 }
    }
}

/// `bountyHash(...parts)`: FNV-1a over each part's four bytes, then a murmur finaliser.
pub fn bounty_hash(parts: &[f64]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &p in parts {
        let mut v = js::to_uint32(if p.is_nan() { 0.0 } else { p });
        for _ in 0..4 {
            h ^= v & 0xff;
            h = h.wrapping_mul(0x0100_0193);
            v >>= 8;
        }
    }
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    h
}

const SALT_SITE: f64 = 0x51 as f64;
const SALT_BEAST: f64 = 0xbe as f64;
const SALT_COUNT: f64 = 0xc0 as f64;
const SALT_STORY: f64 = 0x57 as f64;
const SALT_POSTER: f64 = 0x9a as f64;

/// `bountyDay(classicMinutes)`.
pub fn bounty_day(minutes: f64) -> f64 {
    let m = if minutes.is_nan() { 0.0 } else { minutes };
    (m.max(0.0) / MINUTES_PER_DAY).floor()
}

/// `bountySlotKey(day, px, py, slot)`.
pub fn bounty_slot_key(day: f64, px: f64, py: f64, slot: f64) -> String {
    format!("{}.{}.{}.{}", js::num_str(day), js::num_str(px), js::num_str(py), js::num_str(slot))
}

/// `bountyId(day, px, py, slot, level)`.
pub fn bounty_id(day: f64, px: f64, py: f64, slot: f64, level: f64) -> String {
    format!("{}.{}", bounty_slot_key(day, px, py, slot), clamp_level(level))
}

/// A bounty id read back (`parseBountyId`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BountyIdParts {
    pub day: i64,
    pub px: i64,
    pub py: i64,
    pub slot: i64,
    pub level: i64,
    pub slot_key: String,
}

/// Digits, `lo..=hi` of them, optionally after a minus sign.
fn digits(s: &str, lo: usize, hi: usize, minus: bool) -> Option<i64> {
    let d = if minus { s.strip_prefix('-').unwrap_or(s) } else { s };
    (d.len() >= lo && d.len() <= hi && d.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten()
}

/// `BOUNTY_ID_RE`: `^(\d{1,7})\.(-?\d{1,4})\.(-?\d{1,4})\.([0-3])\.(\d{1,2})$`.
fn bounty_id_re(s: &str) -> Option<[i64; 5]> {
    let p: Vec<&str> = s.split('.').collect();
    if p.len() != 5 {
        return None;
    }
    let slot =
        (p[3].len() == 1 && matches!(p[3].as_bytes()[0], b'0'..=b'3')).then(|| i64::from(p[3].as_bytes()[0] - b'0'))?;
    Some([
        digits(p[0], 1, 7, false)?,
        digits(p[1], 1, 4, true)?,
        digits(p[2], 1, 4, true)?,
        slot,
        digits(p[4], 1, 2, false)?,
    ])
}

/// `parseBountyId(id)`.
pub fn parse_bounty_id(id: &str) -> Option<BountyIdParts> {
    let [day, px, py, slot, level] = bounty_id_re(id)?;
    if !world_pixel_ok(px) || !world_pixel_ok(py) || level < 1 {
        return None;
    }
    Some(BountyIdParts {
        day,
        px,
        py,
        slot,
        level,
        slot_key: bounty_slot_key(day as f64, px as f64, py as f64, slot as f64),
    })
}

/// `bountyHuntKey(id)`: the slot and the tier.
pub fn bounty_hunt_key(id: &str) -> Option<String> {
    parse_bounty_id(id).map(|b| format!("{}.t{}", b.slot_key, bounty_tier_index(b.level as f64)))
}

/// `bountyTierFits(id, level)`.
pub fn bounty_tier_fits(id: &str, level: f64) -> bool {
    parse_bounty_id(id).is_some_and(|b| bounty_tier_index(b.level as f64) == bounty_tier_index(level))
}

/// `bountyTierLabel(level)`: "Tier 2 (levels 4–5)", "Tier 5 (levels 15+)".
pub fn bounty_tier_label(level: f64) -> String {
    let t = bounty_tier_for(level);
    let n = bounty_tier_index(level) + 1;
    if t.max.is_finite() {
        format!("Tier {n} (levels {}\u{2013}{})", t.min, t.max)
    } else {
        format!("Tier {n} (levels {}+)", t.min)
    }
}

/// `bountyIdAtLevel(id, level)`.
pub fn bounty_id_at_level(id: &str, level: f64) -> Option<String> {
    parse_bounty_id(id).map(|b| bounty_id(b.day as f64, b.px as f64, b.py as f64, b.slot as f64, level))
}

/// `bountySites(px, py, siteOk)`: every pixel four to ten out (Chebyshev) that `site_ok` passes, row-major.
pub fn bounty_sites(px: i64, py: i64, site_ok: impl Fn(i64, i64) -> bool) -> Vec<(i64, i64)> {
    let mut out = Vec::new();
    for dy in -BOUNTY_MAX_PX..=BOUNTY_MAX_PX {
        for dx in -BOUNTY_MAX_PX..=BOUNTY_MAX_PX {
            if dx.abs().max(dy.abs()) < BOUNTY_MIN_PX {
                continue;
            }
            let (x, y) = (px + dx, py + dy);
            if world_pixel_ok(x) && world_pixel_ok(y) && site_ok(x, y) {
                out.push((x, y));
            }
        }
    }
    out
}

/// A dungeon in a board's reach.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Dungeon {
    pub px: i64,
    pub py: i64,
    pub name: String,
    pub graveyard: bool,
}

/// `bountyDungeons(px, py, dungeonAt, graveyardAt)`.
pub fn bounty_dungeons(
    px: i64,
    py: i64,
    dungeon_at: impl Fn(i64, i64) -> Option<String>,
    graveyard_at: Option<&dyn Fn(i64, i64) -> bool>,
) -> Vec<Dungeon> {
    let mut out = Vec::new();
    for dy in -BOUNTY_MAX_PX..=BOUNTY_MAX_PX {
        for dx in -BOUNTY_MAX_PX..=BOUNTY_MAX_PX {
            if dx.abs().max(dy.abs()) < BOUNTY_MIN_PX {
                continue;
            }
            let (x, y) = (px + dx, py + dy);
            if !world_pixel_ok(x) || !world_pixel_ok(y) {
                continue;
            }
            if let Some(name) = dungeon_at(x, y).filter(|n| !n.is_empty()) {
                let graveyard = graveyard_at.is_some_and(|g| g(x, y));
                out.push(Dungeon { px: x, py: y, name, graveyard });
            }
        }
    }
    out
}

/// `dungeonSlotsFor(n)`.
pub fn dungeon_slots_for(n: usize) -> Vec<i64> {
    match n {
        0 => vec![],
        1 => vec![3],
        _ => vec![2, 3],
    }
}

const WORDS8: [&str; 8] = ["east", "north-east", "north", "north-west", "west", "south-west", "south", "south-east"];

/// The eighth an angle in degrees falls in (east 0, counter-clockwise).
pub(crate) fn eighth(a: f64) -> &'static str {
    let i = (js::round(a / 45.0) % 8.0 + 8.0) % 8.0;
    WORDS8[i as usize]
}

/// `compassWord(dx, dy)`: the map's y runs south.
pub fn compass_word(dx: f64, dy: f64) -> &'static str {
    let zero = |v: f64| v == 0.0 || v.is_nan();
    if zero(dx) && zero(dy) {
        return "nearby";
    }
    eighth(jsmath::atan2(-dy, dx) * 180.0 / std::f64::consts::PI)
}

/// `distanceWord(d)`.
pub fn distance_word(d: f64) -> &'static str {
    if d <= 3.0 {
        "a short walk"
    } else if d <= 5.0 {
        "half a day's walk"
    } else if d <= 7.0 {
        "a long walk"
    } else {
        "a day's ride"
    }
}

pub const BOUNTY_POSTERS: [&str; 8] = [
    "the Captain of the Guard",
    "the town Reeve",
    "a worried farmer",
    "the Fighters Guild",
    "the local magistrate",
    "the shepherds' guild",
    "a traveling merchant",
    "the temple's steward",
];

/// `BOUNTY_STORIES[kind]`.
pub fn bounty_stories(kind: &str) -> &'static [&'static str] {
    match kind {
        "vermin" => &[
            "The granaries {dir} of {town} are overrun. {count} {foes} have made a nest out there, and the next harvest will not survive them. Clear them out.",
            "Travelers on the road {dir} of {town} come back bitten and feverish. Some {count} {foes} have taken the ditches there. Put an end to it.",
            "Something has been stripping the orchards {dir} of town at night. The hands say {foes} - a great many of them. We want them gone.",
        ],
        "orc" => &[
            "A band of {foes} has made camp {dir} of {town}, {far} out. {count} of them, bold enough to light fires. Break the camp before they come for the gates.",
            "Merchants will not use the road {dir} of {town} since the {foes} took it, {count} blades at the last count. Clear the road.",
        ],
        "undead" => &[
            "The old barrows {dir} of {town} are restless. {count} {foes} have been seen walking the fields at dusk. Lay them to rest, for good this time.",
            "Our dead will not stay buried. The gravediggers fled when {foes} came up out of the ground {dir} of town, {count} of them. End this.",
        ],
        "giant" => &[
            "The earth shakes {dir} of {town}. {count} {foes} have come down from the high country and are tearing up the farmsteads. We need a hero, and we will pay like it.",
        ],
        "dread" => &[
            "Something wicked has come to the land {dir} of {town}. {count} {foes}, the scouts swear it, and none of them came back unmarked. Only the bravest need answer this.",
            "The temple speaks of a stain upon the wilds {dir} of {town}: {foes}, {count} strong. Burn it out before it spreads to our streets.",
        ],
        _ => &[
            "I have seen {foes} out there, {far} {dir} of {town}. {count} of them at least. Get rid of them before they attack our children.",
            "Two shepherds went up into the hills {dir} of {town} and only one came back. He speaks of {foes}, {count} or more. Hunt them down.",
            "Our cattle are being taken {dir} of the walls, and the tracks are not wolves'. {count} {foes}, the hunters reckon. The town will pay for their pelts.",
        ],
    }
}

pub const BOUNTY_DUNGEON_STORIES: [&str; 4] = [
    "{count} {foes} have made their lair in {place}, {far} {dir} of {town}. They come up at night and are growing bolder. Go down there and put an end to them.",
    "The last patrol sent into {place} did not come back. The one survivor found crawling out speaks of {foes}, {count} of them, deep inside. Clear the place.",
    "Whatever sleeps in {place} has woken: {count} {foes} now roam its halls, and the farms {dir} of {town} lie in their shadow. Descend and cleanse it.",
    "A reward is offered to any blade willing to enter {place}, {dir} of {town}, and slay the {foes} nesting there, {count} strong by the trappers' count.",
];
pub const BOUNTY_MAP_LINE: &str = "Take a look at your map: the place is marked with a black circle.";
pub const BOUNTY_GRAVEYARD_STORIES: [&str; 4] = [
    "{count} {foes} have been seen at {place}, {far} {dir} of {town}. They stir among the stones after dark. Hunt them down before they reach the road.",
    "The gravedigger at {place} refuses to work after dusk: {foes}, {count} of them, have taken to the place. Put an end to them, {dir} of {town}, for good.",
    "Mourners were driven from {place}, {dir} of {town}, by {count} {foes}. Rid the graveyard of them.",
    "A reward is offered to any blade willing to stand watch at {place}, {dir} of {town}, and slay the {foes} haunting it, {count} strong by the sexton's count.",
];

/// `bountyDungeonMapLine(place)`.
pub fn bounty_dungeon_map_line(place: &str) -> String {
    format!("Take a look at your map: {place} is marked with a black circle.")
}

pub const BOUNTY_REWARD_STORIES: [&str; 5] = [
    "An unknown rider approaches you at a gallop, throws you a heavy sack and is gone as fast as he came. Inside you find {gold} gold pieces and {item}.",
    "A boy from {town} comes running up the road, red-faced and out of breath. \"From the Captain,\" he gasps, pressing a pouch into your hands, and dashes off before you can thank him. It holds {gold} gold pieces and {item}.",
    "A hooded courier steps out of the brush, nods once at the bodies, and hands you a bundle wrapped in oilcloth. Before you can ask a thing, the stranger has vanished. Inside: {gold} gold pieces and {item}.",
    "A gray-haired huntsman whistles low at the carnage. \"The town will sleep easier,\" he says, tossing you a purse of {gold} gold pieces and {item}, and walks off whistling.",
    "A raven lands on the nearest carcass with a small satchel tied to its leg. It lets you take it, croaks once, and flies back toward {town}. Inside are {gold} gold pieces and {item}.",
];
pub const BOUNTY_REWARD_TITLE: &str = "Bounty Fulfilled";

/// `FARM_STORY_RE`: a notice that speaks of a farm stands one on its pixel.
pub fn farm_story(text: &str) -> bool {
    let t = text.to_lowercase();
    ["granar", "orchard", "harvest", "cattle", "shepherd", "farm"].iter().any(|w| t.contains(w))
}

/// `fillStory(text, words)`: each `{word}` the lookup answers is filled, the rest left as written.
pub fn fill_story(text: &str, words: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let end = after.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
        match end {
            Some(e) if e > 0 && after.as_bytes()[e] == b'}' => {
                let k = &after[..e];
                match words(k) {
                    Some(w) => out.push_str(&w),
                    None => {
                        out.push('{');
                        out.push_str(k);
                        out.push('}');
                    }
                }
                rest = &after[e + 1..];
            }
            _ => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// `fillStory` over a JSON object of words (`words[k] != null` fills).
pub fn fill_story_json(text: &str, words: &Map<String, Value>) -> String {
    fill_story(text, |k| words.get(k).filter(|v| !v.is_null()).map(|v| string_of(Some(v))))
}

fn capital(s: &str) -> String {
    s.split('-')
        .map(|w| {
            let mut c = w.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
        })
        .collect::<Vec<_>>()
        .join("-")
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TownRef {
    pub px: i64,
    pub py: i64,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PixelRef {
    pub px: i64,
    pub py: i64,
}

/// One slot of a town's board as a reader reads it (`bountyPosting`'s answer).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Posting {
    pub id: String,
    pub slot_key: String,
    pub day: i64,
    pub slot: i64,
    pub level: i64,
    pub town: TownRef,
    pub target: PixelRef,
    pub mobile_type: i64,
    pub count: i64,
    pub foes: String,
    /// "field" or "dungeon".
    pub kind: &'static str,
    pub place: Option<String>,
    pub graveyard: bool,
    pub tier: usize,
    pub tier_label: String,
    pub farm: bool,
    pub title: String,
    pub story: String,
    pub map_line: String,
    pub poster: &'static str,
    pub dir: &'static str,
    pub far: &'static str,
    pub gold: f64,
    pub item: ItemRule,
}

/// What a board is read with: its day, town and the reader's level, its ground, dungeons and the land's wild.
#[derive(Debug, Clone, Copy)]
pub struct BoardInput<'a> {
    pub day: i64,
    pub px: i64,
    pub py: i64,
    pub name: &'a str,
    pub level: f64,
    pub sites: &'a [(i64, i64)],
    pub dungeons: &'a [Dungeon],
    pub wild: Option<&'a [(f64, f64)]>,
}

/// `bountyPosting(o)`: one slot, or `None` where the town has no ground to send anyone to.
pub fn bounty_posting(o: &BoardInput, slot: i64) -> Option<Posting> {
    let (day, px, py) = (o.day as f64, o.px as f64, o.py as f64);
    let h = |s: i64, salt: f64| bounty_hash(&[day, px, py, s as f64, salt]);
    let dslots = dungeon_slots_for(o.dungeons.len());
    let underground = dslots.contains(&slot);
    if !underground && o.sites.is_empty() {
        return None;
    }
    let mut place: Option<&Dungeon> = None;
    let site;
    if underground {
        let n = o.dungeons.len();
        let mut taken = HashSet::new();
        for &s in &dslots {
            let mut i = h(s, SALT_SITE) as usize % n;
            while taken.contains(&i) && taken.len() < n {
                i = (i + 1) % n;
            }
            taken.insert(i);
            if s == slot {
                place = Some(&o.dungeons[i]);
            }
        }
        let p = place?;
        site = Some((p.px, p.py));
    } else {
        let n = o.sites.len();
        let mut used = HashSet::new();
        let mut found = None;
        for s in 0..=slot {
            let mut i = h(s, SALT_SITE) as usize % n;
            if n >= BOUNTIES_PER_DAY as usize {
                while used.contains(&i) {
                    i = (i + 1) % n;
                }
            }
            used.insert(i);
            if s == slot {
                found = Some(o.sites[i]);
            }
        }
        site = found;
    }
    let (tx, ty) = site?;
    let quarry = bounty_quarry(o.level, o.wild);
    let mobile_type = quarry[h(slot, SALT_BEAST) as usize % quarry.len()];
    let count = if underground {
        BOUNTY_DUNGEON_PACK_MIN
            + i64::from(h(slot, SALT_COUNT) % (BOUNTY_DUNGEON_PACK_MAX - BOUNTY_DUNGEON_PACK_MIN + 1) as u32)
    } else {
        BOUNTY_PACK_MIN + i64::from(h(slot, SALT_COUNT) % (BOUNTY_PACK_MAX - BOUNTY_PACK_MIN + 1) as u32)
    };
    let foes = bounty_foes_word(mobile_type as f64);
    let kind = kind_of(mobile_type);
    let dir = compass_word((tx - o.px) as f64, (ty - o.py) as f64);
    let far = distance_word((tx - o.px).abs().max((ty - o.py).abs()) as f64);
    let town = if o.name.is_empty() { "town" } else { o.name };
    let graveyard = place.is_some_and(|p| p.graveyard);
    let list: &[&str] = if graveyard {
        &BOUNTY_GRAVEYARD_STORIES
    } else if place.is_some() {
        &BOUNTY_DUNGEON_STORIES
    } else {
        bounty_stories(kind)
    };
    let template = list[h(slot, SALT_STORY) as usize % list.len()];
    let place_name = place.map_or("", |p| p.name.as_str());
    let story = fill_story(template, |k| match k {
        "foes" => Some(foes.into()),
        "count" => Some(count.to_string()),
        "town" => Some(town.into()),
        "dir" => Some(dir.into()),
        "far" => Some(far.into()),
        "place" => Some(place_name.into()),
        _ => None,
    });
    let lvl = clamp_level(o.level);
    let title = match place {
        Some(p) => format!("{foes} in {}", p.name),
        None if dir == "nearby" => format!("{foes} nearby"),
        None => format!("{foes} to the {}", capital(dir)),
    };
    Some(Posting {
        id: bounty_id(day, px, py, slot as f64, lvl as f64),
        slot_key: bounty_slot_key(day, px, py, slot as f64),
        day: o.day,
        slot,
        level: lvl,
        town: TownRef { px: o.px, py: o.py, name: town.into() },
        target: PixelRef { px: tx, py: ty },
        mobile_type,
        count,
        foes: foes.into(),
        kind: if place.is_some() { "dungeon" } else { "field" },
        place: place.map(|p| p.name.clone()),
        graveyard,
        tier: bounty_tier_index(lvl as f64) + 1,
        tier_label: bounty_tier_label(lvl as f64),
        farm: place.is_none() && farm_story(template),
        title,
        story,
        map_line: place.map_or_else(|| BOUNTY_MAP_LINE.into(), |p| bounty_dungeon_map_line(&p.name)),
        poster: BOUNTY_POSTERS[h(slot, SALT_POSTER) as usize % BOUNTY_POSTERS.len()],
        dir,
        far,
        gold: bounty_gold(lvl as f64, count as f64, mobile_type, underground, Some(&quarry)),
        item: bounty_item_rule(lvl as f64),
    })
}

/// `boardPostings(o)`: the day's four as `level` reads them.
pub fn board_postings(o: &BoardInput) -> Vec<Posting> {
    (0..BOUNTIES_PER_DAY).filter_map(|s| bounty_posting(o, s)).collect()
}

/// `postingFromId(id, o)`: a taken bounty's posting rebuilt from its id (`o`'s day, pixel and level are the id's).
pub fn posting_from_id(id: &str, o: &BoardInput) -> Option<Posting> {
    let b = parse_bounty_id(id)?;
    bounty_posting(&BoardInput { day: b.day, px: b.px, py: b.py, level: b.level as f64, ..*o }, b.slot)
}

/// `rewardStory({ town, gold, itemName }, h)`.
pub fn reward_story(town: &str, gold: &str, item_name: &str, h: f64) -> String {
    let i = js::to_uint32(h) as usize % BOUNTY_REWARD_STORIES.len();
    let item = if item_name.is_empty() { "a small trinket" } else { item_name };
    fill_story(BOUNTY_REWARD_STORIES[i], |k| match k {
        "town" => Some(town.into()),
        "gold" => Some(gold.into()),
        "item" => Some(item.into()),
        _ => None,
    })
}

/// A board's box (`[minX, minY, minZ, maxX, maxY, maxZ]`), `None` for a board with none.
pub type BoardBox = Option<Vec<f64>>;

fn board_order(boards: &[BoardBox]) -> Vec<(&Vec<f64>, usize)> {
    let mut o: Vec<(&Vec<f64>, usize)> =
        boards.iter().enumerate().filter_map(|(i, b)| b.as_ref().map(|b| (b, i))).collect();
    let at = |b: &Vec<f64>, k: usize| b.get(k).copied().unwrap_or(f64::NAN);
    o.sort_by(|(a, _), (b, _)| {
        for k in [0, 2, 1] {
            let d = at(a, k) - at(b, k);
            if d != 0.0 && !d.is_nan() {
                return d.partial_cmp(&0.0).unwrap();
            }
        }
        std::cmp::Ordering::Equal
    });
    o
}

/// `questBoardIndices(boards)`: half the town's boards (every other one by position) are bounty boards, in the
/// order they were taken.
pub fn quest_board_indices(boards: &[BoardBox]) -> Vec<usize> {
    let order = board_order(boards);
    let want = order.len() / 2;
    order.iter().step_by(2).take(want).map(|&(_, i)| i).collect()
}

/// `noticeBoardIndex(boards, bounty, centre)`: the board left nearest the town's middle, or -1.
pub fn notice_board_index(boards: &[BoardBox], bounty: &[usize], centre: Option<(f64, f64)>) -> i64 {
    let (mut best, mut near) = (-1i64, f64::INFINITY);
    let at = |b: &Vec<f64>, k: usize| b.get(k).copied().unwrap_or(f64::NAN);
    for (b, i) in board_order(boards) {
        if bounty.contains(&i) {
            continue;
        }
        let d = centre
            .map_or(0.0, |(cx, cz)| jsmath::hypot2((at(b, 0) + at(b, 3)) / 2.0 - cx, (at(b, 2) + at(b, 5)) / 2.0 - cz));
        if d < near {
            near = d;
            best = i as i64;
        }
    }
    best
}

// ── the ledger ──

/// A bounty a hunter holds.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeldBounty {
    pub id: String,
    pub taken_at: f64,
    pub killed: i64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub shared: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

/// A hunter's bounties: held, the slots paid and given up, when each was paid and the kills a dropped one had.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BountyLedger {
    pub held: Vec<HeldBounty>,
    pub paid: Vec<String>,
    pub dropped: Vec<String>,
    pub paid_at: Vec<(String, i64)>,
    pub dropped_killed: Vec<(String, i64)>,
    pub v: i64,
}

impl Default for BountyLedger {
    fn default() -> Self {
        BountyLedger {
            held: vec![],
            paid: vec![],
            dropped: vec![],
            paid_at: vec![],
            dropped_killed: vec![],
            v: BOUNTY_LEDGER_VERSION,
        }
    }
}

/// An ordered record of `slotKey -> minute` (a JS object's keys in their order).
fn rec_get(rec: &[(String, i64)], k: &str) -> Option<i64> {
    rec.iter().find(|(s, _)| s == k).map(|&(_, v)| v)
}
fn rec_set(rec: &mut Vec<(String, i64)>, k: &str, v: i64) {
    match rec.iter_mut().find(|(s, _)| s == k) {
        Some(e) => e.1 = v,
        None => rec.push((k.into(), v)),
    }
}
fn rec_del(rec: &mut Vec<(String, i64)>, k: &str) {
    rec.retain(|(s, _)| s != k);
}
/// An integer-like key sorts first in a JS object, ascending.
fn rec_order(rec: &mut [(String, i64)]) {
    let index = |s: &str| {
        (s == "0" || (!s.starts_with('0') && s.len() < 10 && s.bytes().all(|b| b.is_ascii_digit())))
            .then(|| s.parse::<u64>().ok())
            .flatten()
    };
    rec.sort_by_key(|(s, _)| index(s).map_or((1, 0), |n| (0, n)));
}

impl BountyLedger {
    /// The save record's shape (`paidAt` and `droppedKilled` as objects).
    pub fn to_json(&self) -> Value {
        let obj = |r: &[(String, i64)]| {
            let mut v = r.to_vec();
            rec_order(&mut v);
            Value::Object(v.into_iter().map(|(k, n)| (k, Value::from(n))).collect())
        };
        let mut m = Map::new();
        m.insert("held".into(), serde_json::to_value(&self.held).unwrap_or(Value::Null));
        m.insert("paid".into(), self.paid.clone().into());
        m.insert("dropped".into(), self.dropped.clone().into());
        m.insert("paidAt".into(), obj(&self.paid_at));
        m.insert("droppedKilled".into(), obj(&self.dropped_killed));
        m.insert("v".into(), self.v.into());
        Value::Object(m)
    }

    /// `readBountyLedger(rec)`: a save record read defensively.
    pub fn read(rec: &Value) -> Self {
        let mut out = BountyLedger::default();
        let Some(r) = rec.as_object() else { return out };
        for h in items(r.get("held")) {
            let Some(id) = h.get("id").and_then(Value::as_str) else { continue };
            if parse_bounty_id(id).is_none() || out.held.iter().any(|x| x.id == id) {
                continue;
            }
            let taken_at = number(h.get("takenAt")).filter(|x| x.is_finite()).unwrap_or(0.0);
            let killed = i64::from(js::to_int32(number_like(h.get("killed")))).max(0);
            let from = h.get("from").and_then(Value::as_str).map(|s| slice16(s, 24));
            out.held.push(HeldBounty { id: id.into(), taken_at, killed, shared: truthy(h.get("shared")), from });
            if out.held.len() >= BOUNTY_ACTIVE_MAX {
                break;
            }
        }
        for (k, into) in [("paid", &mut out.paid), ("dropped", &mut out.dropped)] {
            for s in items(r.get(k)) {
                if let Some(s) = s.as_str().filter(|s| js::len16(s) <= 40) {
                    into.push(s.into());
                }
            }
        }
        for (k, into) in [("paidAt", &mut out.paid_at), ("droppedKilled", &mut out.dropped_killed)] {
            if let Some(src) = r.get(k).and_then(Value::as_object) {
                for (slot, v) in src {
                    if let Some(n) = safe_int(Some(v)).filter(|n| *n >= 0 && js::len16(slot) <= 40) {
                        into.push((slot.clone(), n));
                    }
                }
            }
        }
        out.v = safe_int(r.get("v")).filter(|v| *v >= 1).unwrap_or(1);
        out
    }

    fn held_slot(&self, slot_key: &str) -> Option<&HeldBounty> {
        self.held.iter().find(|h| parse_bounty_id(&h.id).is_some_and(|b| b.slot_key == slot_key))
    }

    /// `postingState(ledger, posting)`: "held", "paid", "full" or "open".
    pub fn posting_state(&self, slot_key: &str) -> &'static str {
        if self.held_slot(slot_key).is_some() {
            "held"
        } else if self.paid.iter().any(|s| s == slot_key) {
            "paid"
        } else if self.held.len() >= BOUNTY_ACTIVE_MAX {
            "full"
        } else {
            "open"
        }
    }

    /// `takeBounty(ledger, id, now, { shared, from })`: the row held, or the refusal's reason.
    pub fn take(&mut self, id: &str, now: f64, shared: bool, from: Option<&str>) -> Result<HeldBounty, &'static str> {
        let b = parse_bounty_id(id).ok_or("bad")?;
        if self.held_slot(&b.slot_key).is_some() {
            return Err("held");
        }
        if self.paid.contains(&b.slot_key) {
            return Err("paid");
        }
        if self.held.len() >= BOUNTY_ACTIVE_MAX {
            return Err("full");
        }
        let killed = rec_get(&self.dropped_killed, &b.slot_key).unwrap_or(0).max(0);
        let row = HeldBounty {
            id: id.into(),
            taken_at: now,
            killed,
            shared,
            from: from.filter(|f| !f.is_empty()).map(|f| slice16(f, 24)),
        };
        self.held.push(row.clone());
        self.dropped.retain(|s| *s != b.slot_key);
        rec_del(&mut self.dropped_killed, &b.slot_key);
        Ok(row)
    }

    /// `dropBounty(ledger, id)`.
    pub fn drop_bounty(&mut self, id: &str) -> bool {
        let Some(i) = self.held.iter().position(|h| h.id == id) else { return false };
        let row = self.held.remove(i);
        if let Some(k) = parse_bounty_id(&row.id).map(|b| b.slot_key) {
            if !self.dropped.contains(&k) {
                self.dropped.push(k.clone());
            }
            if row.killed > 0 {
                rec_set(&mut self.dropped_killed, &k, row.killed);
            }
        }
        true
    }

    /// `payBounty(ledger, id, now)`.
    pub fn pay(&mut self, id: &str, now: Option<f64>) -> Option<HeldBounty> {
        let i = self.held.iter().position(|h| h.id == id)?;
        let row = self.held.remove(i);
        if let Some(k) = parse_bounty_id(&row.id).map(|b| b.slot_key) {
            if !self.paid.contains(&k) {
                self.paid.push(k.clone());
            }
            if let Some(n) = now.filter(|n| js::is_safe_integer(*n)) {
                rec_set(&mut self.paid_at, &k, n as i64);
            }
        }
        Some(row)
    }

    /// `lapseBounties(ledger, now)`: the rows whose day ran out, taken out.
    pub fn lapse(&mut self, now: f64) -> Vec<HeldBounty> {
        let (gone, keep): (Vec<_>, Vec<_>) =
            self.held.drain(..).partition(|h| now - h.taken_at >= BOUNTY_LIFETIME_MINUTES);
        self.held = keep;
        gone
    }

    /// `pruneBountyLedger(ledger, today)`: slots older than yesterday forgotten.
    pub fn prune(&mut self, today: f64) {
        let keep = |s: &str| {
            let d = js::number_of_str(s.split('.').next().unwrap_or(""));
            d.is_finite() && d >= today - 1.0
        };
        self.paid.retain(|s| keep(s));
        self.dropped.retain(|s| keep(s));
        self.paid_at.retain(|(s, _)| keep(s));
        self.dropped_killed.retain(|(s, _)| keep(s));
    }

    /// `restampNeverLapsed(ledger, now)`: a ledger from before the version mark runs from now, once.
    pub fn restamp_never_lapsed(&mut self, now: f64) -> Vec<HeldBounty> {
        if self.v >= BOUNTY_LEDGER_VERSION {
            return vec![];
        }
        for h in &mut self.held {
            h.taken_at = now;
        }
        self.v = BOUNTY_LEDGER_VERSION;
        self.held.clone()
    }

    /// The minute a slot was paid.
    pub fn paid_at(&self, slot_key: &str) -> Option<i64> {
        rec_get(&self.paid_at, slot_key)
    }
}

/// `Number(v)` for the values a save may hold where a number is wanted (`| 0` reads them).
fn number_like(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => js::number_of_str(s),
        Some(Value::Array(a)) if a.is_empty() => 0.0,
        Some(Value::Array(a)) if a.len() == 1 => number_like(a.first()),
        Some(_) => f64::NAN,
    }
}

/// `bountyMinutesLeft(row, now)`.
pub fn bounty_minutes_left(taken_at: Option<f64>, now: f64) -> f64 {
    (BOUNTY_LIFETIME_MINUTES - (now - taken_at.unwrap_or(now))).max(0.0)
}

/// `bountyTimeText(minutes)`: "14h 05m" / "38m".
pub fn bounty_time_text(minutes: f64) -> String {
    let m = if minutes.is_nan() { f64::NAN } else { minutes.ceil().max(0.0) };
    if m >= 60.0 {
        format!("{}h {:02}m", (m / 60.0).floor(), m % 60.0)
    } else {
        format!("{}m", js::num_str(m))
    }
}

/// `bountyPoseField(ledger, paidIds, { standing })`: my pose's `bq` (an empty object where I have none).
pub fn bounty_pose_field(
    ledger: &BountyLedger,
    paid_ids: &[(String, String)],
    standing: impl Fn(&str) -> bool,
) -> Value {
    let mut rows: Vec<Value> = ledger
        .held
        .iter()
        .map(|h| {
            let mut r = Map::new();
            r.insert("i".into(), h.id.clone().into());
            if h.shared {
                r.insert("s".into(), 1.into());
            }
            if h.killed > 0 {
                r.insert("k".into(), h.killed.into());
            }
            if standing(&h.id) {
                r.insert("a".into(), 1.into());
            }
            Value::Object(r)
        })
        .collect();
    let mut paid: Vec<(&str, i64)> =
        paid_ids.iter().map(|(slot, id)| (id.as_str(), ledger.paid_at(slot).unwrap_or(-1))).collect();
    paid.sort_by_key(|p| std::cmp::Reverse(p.1));
    for (id, t) in paid {
        if rows.len() < BOUNTY_POSE_MAX {
            let mut r = Map::new();
            r.insert("i".into(), id.into());
            r.insert("c".into(), 1.into());
            if t >= 0 {
                r.insert("t".into(), t.into());
            }
            rows.push(Value::Object(r));
        }
    }
    let mut out = Map::new();
    if !rows.is_empty() {
        rows.truncate(BOUNTY_POSE_MAX);
        out.insert("bq".into(), rows.into());
    }
    Value::Object(out)
}

/// A mate's held row of a hunt (`!r.c && bountyHuntKey(r.i) === huntKey`).
fn row_of<'a>(p: &'a Value, hunt_key: &str) -> Option<&'a Value> {
    items(p.get("bq"))
        .iter()
        .find(|r| !truthy(r.get("c")) && bounty_hunt_key(&string_of(r.get("i"))).as_deref() == Some(hunt_key))
}

/// `bountyPackOwner(me, mates, huntKey, target, inside)`: who of the party stands the pack. `mates` are
/// `{ acct, p, online }` as the poses carry them.
pub fn bounty_pack_owner(
    me: Option<&str>,
    mates: &[Value],
    hunt_key: &str,
    target: (f64, f64),
    inside: f64,
) -> Option<String> {
    let me = me?;
    let live: Vec<&Value> = mates
        .iter()
        .filter(|m| {
            truthy(m.get("acct"))
                && truthy(m.get("p"))
                && m.get("online") != Some(&Value::Bool(false))
                && !js::is_num(m.get("p").and_then(|p| p.get("h")), 0.0)
        })
        .collect();
    let mut standing: Vec<String> = live
        .iter()
        .filter(|m| row_of(&m["p"], hunt_key).is_some_and(|r| js::is_num(r.get("a"), 1.0)))
        .map(|m| string_of(m.get("acct")))
        .collect();
    standing.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    if let Some(s) = standing.into_iter().next() {
        return Some(s);
    }
    let mut owner = me.to_string();
    for m in live {
        let p = &m["p"];
        let at_in = match p.get("in") {
            None | Some(Value::Null) => js::is_num(Some(&Value::from(0)), inside),
            v => js::is_num(v, inside),
        };
        if !js::is_num(p.get("px"), target.0) || !js::is_num(p.get("py"), target.1) || !at_in {
            continue;
        }
        let acct = string_of(m.get("acct"));
        if row_of(p, hunt_key).is_some() && acct.encode_utf16().lt(owner.encode_utf16()) {
            owner = acct;
        }
    }
    Some(owner)
}

/// `bountyPartyKills(mates, huntKey)`: the most kills any holder of the hunt reports.
pub fn bounty_party_kills(mates: &[Value], hunt_key: &str) -> i64 {
    let mut k = 0;
    for m in mates {
        for r in items(m.get("p").and_then(|p| p.get("bq"))) {
            if let Some(n) = safe_int(r.get("k")) {
                if !truthy(r.get("c")) && bounty_hunt_key(&string_of(r.get("i"))).as_deref() == Some(hunt_key) {
                    k = k.max(n);
                }
            }
        }
    }
    k
}

/// `bountyClearPays(r, takenAt)`: a mate's clear pays only a bounty held before it.
pub fn bounty_clear_pays(r: &Value, taken_at: f64) -> bool {
    js::is_num(r.get("c"), 1.0) && safe_int(r.get("t")).is_some_and(|t| taken_at.is_finite() && t as f64 >= taken_at)
}
