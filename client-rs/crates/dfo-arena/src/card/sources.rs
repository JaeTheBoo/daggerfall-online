//! Where cards come from (`src/systems/card/cardSources.js`): a foe's own card at its death, a guild quest's card, and
//! a pack's five. The pack's purchase and opening into an inventory, the foe's body door and the boss hoards' cards
//! (`src/systems/bossCards.js`) belong to the item and loot ports.
//!
//! CLIENT-DECIDES: each roll here runs on the device wherever no realm home judges the act (offline, or a home's claims
//! not on) - a foe's card, a guild quest's card, an opened pack's cards.

use std::collections::BTreeMap;

use serde_json::Value;

use super::js::{is_integer, truthy};
use super::worth::card_tier;

/// `src/systems/card/cardSources.js` `FOE_CARD_PER_MILLE`: a foe's card per mille of its deaths, by its card's tier.
pub const FOE_CARD_PER_MILLE: [(&str, f64); 4] = [("common", 16.0), ("magic", 11.0), ("rare", 7.0), ("legendary", 3.0)];
/// `src/systems/card/cardSources.js` `TITLED_FOE_CARD_MULT`.
pub const TITLED_FOE_CARD_MULT: f64 = 2.0;
/// `src/systems/card/cardSources.js` `GUILD_CARD_PER_MILLE`.
pub const GUILD_CARD_PER_MILLE: f64 = 334.0;
/// `src/systems/card/cardSources.js` `CARD_PACK_SIZE`.
pub const CARD_PACK_SIZE: usize = 5;
/// `src/systems/card/cardSources.js` `CARD_PACK_BASE_PRICE`.
pub const CARD_PACK_BASE_PRICE: f64 = 40.0;
/// `src/systems/card/cardSources.js` `PACK_SLOT_TIERS`: a pack's first four, per mille by tier.
pub const PACK_SLOT_TIERS: [(&str, f64); 2] = [("common", 720.0), ("magic", 280.0)];
/// `src/systems/card/cardSources.js` `PACK_TOP_TIERS`: a pack's last, rare or better, per mille by tier.
pub const PACK_TOP_TIERS: [(&str, f64); 4] =
    [("rare", 850.0), ("legendary", 130.0), ("aetheric", 15.0), ("artifact", 5.0)];

// CLIENT-DECIDES: whether a slain foe drops its card (loot).
/// `src/systems/card/cardSources.js` `foeCardRoll`: a foe's card at its death - ONE draw, the card's id when it lands.
/// `entity` is the body's loose record (`mobileType`, the titles' flags).
pub fn foe_card_roll(entity: &Value, rolls: &mut impl FnMut() -> f64) -> Option<&'static str> {
    if !truthy(Some(entity)) || truthy(entity.get("revenant")) || truthy(entity.get("worldBoss")) {
        return None;
    }
    let mt = match entity.get("mobileType") {
        Some(Value::Number(n)) => n.as_f64().filter(|x| is_integer(*x)),
        Some(Value::String(s)) => s.parse::<i64>().ok().filter(|n| n.to_string() == *s).map(|n| n as f64),
        _ => None,
    }?;
    let id = FOE_CARDS.iter().find(|f| f.0 as f64 == mt).map(|f| f.1)?;
    let tier = card_tier(id)?;
    let titled = truthy(entity.get("eliteFoe")) || truthy(entity.get("champion")) || truthy(entity.get("properName"));
    let per = FOE_CARD_PER_MILLE.iter().find(|p| p.0 == tier).map_or(0.0, |p| p.1);
    let chance = per * if titled { TITLED_FOE_CARD_MULT } else { 1.0 };
    (rolls() * 1000.0 < chance).then_some(id)
}

// shortcut: private copy of src/systems/guild/guildVariants.js:getDivine and getOrder with src/systems/guild/guildFactions.js DIVINES and
// ORDERS (owned by the guild port), dedupe at merge.
/// `src/systems/card/cardSources.js` `guildNameOfFaction`: the guild a quest's faction id names. `faction_parents` is
/// the faction table's walk (`factionDict`: a faction's parent), for a templar order's hall.
pub fn guild_name_of_faction(faction_id: i64, faction_parents: Option<&BTreeMap<i64, i64>>) -> Option<String> {
    let fixed = match faction_id {
        40 => Some("MagesGuild"),
        41 => Some("FightersGuild"),
        42 => Some("ThievesGuild"),
        108 => Some("DarkBrotherhood"),
        _ => None,
    };
    if let Some(f) = fixed {
        return Some(f.into());
    }
    let divine_of = |id: i64| DIVINES.iter().find(|d| d.1 == id).map(|d| d.0);
    let divine =
        divine_of(faction_id).or_else(|| faction_parents.and_then(|m| m.get(&faction_id)).and_then(|p| divine_of(*p)));
    if let Some(d) = divine {
        return Some(format!("Temple:{d}"));
    }
    ORDERS.iter().find(|o| o.1 == faction_id).map(|o| format!("Order:{}", o.0))
}

// CLIENT-DECIDES: whether a guild quest pays a card, and which (reward).
/// `src/systems/card/cardSources.js` `guildCardRoll`: a guild quest's card - ONE draw for whether it pays, the best of
/// its guild's cards the quester's `rank` reaches.
pub fn guild_card_roll(
    faction_id: i64,
    rank: f64,
    rolls: &mut impl FnMut() -> f64,
    faction_parents: Option<&BTreeMap<i64, i64>>,
) -> Option<&'static str> {
    let name = guild_name_of_faction(faction_id, faction_parents).unwrap_or_default();
    let ladder = GUILD_CARDS.iter().find(|g| g.0 == name)?.1;
    let roll = rolls() * 1000.0;
    if roll.is_nan() || roll >= GUILD_CARD_PER_MILLE {
        return None;
    }
    let r = if is_integer(rank) { rank } else { 0.0 };
    let mut id = ladder.first()?.1;
    for &(at, card) in ladder {
        if r >= at as f64 {
            id = card;
        }
    }
    Some(id)
}

/// `src/systems/card/cardSources.js` `PACK_POOL`: every card a pack may hold, by tier.
pub fn pack_pool(tier: &str) -> &'static [&'static str] {
    match tier {
        "common" => &POOL_COMMON,
        "magic" => &POOL_MAGIC,
        "rare" => &POOL_RARE,
        "legendary" => &POOL_LEGENDARY,
        "aetheric" => &POOL_AETHERIC,
        "artifact" => &POOL_ARTIFACT,
        _ => &[],
    }
}

/// `tierOf`: a tier drawn by its per-mille table (the last takes what is left).
fn tier_of(table: &[(&'static str, f64)], r: f64) -> &'static str {
    let mut acc = 0.0;
    for &(t, w) in table {
        acc += w;
        if r * 1000.0 < acc {
            return t;
        }
    }
    table.last().map_or("common", |t| t.0)
}

// CLIENT-DECIDES: an opened pack's five cards where no realm home judges the opening (loot).
/// `src/systems/card/cardSources.js` `rollPackCards`: a pack opened - five ids, two draws a card, the last rare or better.
pub fn roll_pack_cards(rolls: &mut impl FnMut() -> f64) -> Vec<&'static str> {
    (0..CARD_PACK_SIZE)
        .filter_map(|k| {
            let table: &[(&str, f64)] = if k == CARD_PACK_SIZE - 1 { &PACK_TOP_TIERS } else { &PACK_SLOT_TIERS };
            let pool = pack_pool(tier_of(table, rolls()));
            let i = ((rolls() * pool.len() as f64).floor() as usize).min(pool.len().saturating_sub(1));
            pool.get(i).copied()
        })
        .collect()
}

/// `src/systems/card/cardSources.js` `FOE_CARDS`: each foe's card by its mobile type.
pub const FOE_CARDS: [(i64, &str); 57] = [
    (0, "rat"),
    (1, "imp"),
    (2, "spriggan"),
    (3, "giant-bat"),
    (4, "grizzly-bear"),
    (5, "sabretooth-tiger"),
    (6, "spider"),
    (7, "orc"),
    (8, "centaur"),
    (9, "werewolf"),
    (10, "nymph"),
    (11, "slaughterfish"),
    (12, "orc-sergeant"),
    (13, "harpy"),
    (14, "wereboar"),
    (15, "skeletal-warrior"),
    (16, "giant"),
    (17, "zombie"),
    (18, "ghost"),
    (19, "mummy"),
    (20, "giant-scorpion"),
    (21, "orc-shaman"),
    (22, "gargoyle"),
    (23, "wraith"),
    (24, "orc-warlord"),
    (25, "frost-daedra"),
    (26, "fire-daedra"),
    (27, "daedroth"),
    (28, "vampire"),
    (29, "daedra-seducer"),
    (30, "ancient-vampire"),
    (31, "daedra-lord"),
    (32, "lich"),
    (33, "ancient-lich"),
    (34, "dragonling"),
    (35, "fire-atronach"),
    (36, "iron-atronach"),
    (37, "flesh-atronach"),
    (38, "ice-atronach"),
    (40, "dragonling"),
    (41, "dreugh"),
    (42, "lamia"),
    (128, "mages-guild-apprentice"),
    (129, "knight-of-the-dragon"),
    (130, "mages-guild-battlemage"),
    (131, "mages-guild-battlemage"),
    (132, "priest-of-arkay"),
    (133, "nightblade"),
    (135, "thieves-guild-filcher"),
    (136, "thieves-guild-crook"),
    (138, "thieves-guild-filcher"),
    (139, "dark-brotherhood-assassin"),
    (141, "archer"),
    (142, "ranger"),
    (143, "fighters-guild-swordsman"),
    (144, "fighters-guild-swordsman"),
    (145, "knight-of-the-wheel"),
];
const POOL_COMMON: [&str; 31] = [
    "rat",
    "giant-bat",
    "giant-scorpion",
    "spriggan",
    "harpy",
    "dreugh",
    "grizzly-bear",
    "sabretooth-tiger",
    "spider",
    "slaughterfish",
    "skeletal-warrior",
    "zombie",
    "imp",
    "flesh-atronach",
    "orc",
    "orc-sergeant",
    "mages-guild-apprentice",
    "fighters-guild-swordsman",
    "thieves-guild-filcher",
    "priest-of-arkay",
    "priest-of-stendarr",
    "priest-of-dibella",
    "priest-of-julianos",
    "priest-of-kynareth",
    "priest-of-zenithar",
    "knight-of-the-wheel",
    "archer",
    "frostbite",
    "shock",
    "heal",
    "turn-undead",
];
const POOL_MAGIC: [&str; 25] = [
    "nymph",
    "centaur",
    "lamia",
    "gargoyle",
    "werewolf",
    "ghost",
    "wraith",
    "mummy",
    "daedra-seducer",
    "fire-atronach",
    "ice-atronach",
    "orc-shaman",
    "mages-guild-battlemage",
    "thieves-guild-crook",
    "nightblade",
    "priest-of-mara",
    "priest-of-akatosh",
    "knight-of-the-dragon",
    "host-of-the-horn",
    "knight-of-the-rose",
    "ranger",
    "fireball",
    "recall",
    "banish-daedra",
    "animate-dead",
];
const POOL_RARE: [&str; 15] = [
    "wereboar",
    "dragonling",
    "giant",
    "vampire",
    "lich",
    "daedroth",
    "daedra-lord",
    "iron-atronach",
    "frost-daedra",
    "fire-daedra",
    "orc-warlord",
    "mages-guild-archmage",
    "fighters-guild-champion",
    "dark-brotherhood-assassin",
    "knight-of-the-flame",
];
const POOL_LEGENDARY: [&str; 12] = [
    "ancient-vampire",
    "ancient-lich",
    "king-gothryd",
    "sanguine",
    "hircine",
    "nocturnal",
    "clavicus-vile",
    "namira",
    "boethiah",
    "azura",
    "malacath",
    "meridia",
];
const POOL_AETHERIC: [&str; 2] = ["mehrunes-dagon", "molag-bal"];
const POOL_ARTIFACT: [&str; 6] =
    ["mehrunes-razor", "wabbajack", "azuras-star", "oghma-infinium", "chrysamere", "sanguine-rose"];
/// `src/systems/card/cardSources.js` `GUILD_CARDS`: each guild's cards by the rank they come at.
pub const GUILD_CARDS: [(&str, &[(i64, &str)]); 17] = [
    ("MagesGuild", &[(0, "mages-guild-apprentice"), (4, "mages-guild-battlemage"), (7, "mages-guild-archmage")]),
    ("FightersGuild", &[(0, "fighters-guild-swordsman"), (7, "fighters-guild-champion")]),
    ("ThievesGuild", &[(0, "thieves-guild-filcher"), (5, "thieves-guild-crook")]),
    ("DarkBrotherhood", &[(0, "nightblade"), (6, "dark-brotherhood-assassin")]),
    ("Temple:Akatosh", &[(0, "priest-of-akatosh")]),
    ("Temple:Arkay", &[(0, "priest-of-arkay")]),
    ("Temple:Dibella", &[(0, "priest-of-dibella")]),
    ("Temple:Julianos", &[(0, "priest-of-julianos")]),
    ("Temple:Kynareth", &[(0, "priest-of-kynareth")]),
    ("Temple:Mara", &[(0, "priest-of-mara")]),
    ("Temple:Stendarr", &[(0, "priest-of-stendarr")]),
    ("Temple:Zenithar", &[(0, "priest-of-zenithar")]),
    ("Order:Dragon", &[(0, "knight-of-the-dragon")]),
    ("Order:Wheel", &[(0, "knight-of-the-wheel")]),
    ("Order:Horn", &[(0, "host-of-the-horn")]),
    ("Order:Rose", &[(0, "knight-of-the-rose")]),
    ("Order:Flame", &[(0, "knight-of-the-flame")]),
];
const DIVINES: [(&str, i64); 8] = [
    ("Akatosh", 26),
    ("Arkay", 21),
    ("Dibella", 29),
    ("Julianos", 27),
    ("Kynareth", 35),
    ("Mara", 24),
    ("Stendarr", 33),
    ("Zenithar", 22),
];
const ORDERS: [(&str, i64); 10] = [
    ("Horn", 411),
    ("Dragon", 368),
    ("Flame", 410),
    ("Hawk", 417),
    ("Owl", 413),
    ("Rose", 409),
    ("Wheel", 415),
    ("Candle", 408),
    ("Raven", 414),
    ("Scarab", 416),
];
