//! The scrying (`src/systems/loot/lootScry.js`): for Welkynd Shards and gold, the nearest place of a foe family's
//! dungeon kinds not yet on the map. Rows carry map pixels; the distance is read in whatever pixel frame the rows and
//! `at` share, so a place past the Iliac Bay is measured as one inside it. Discovery and the payment are the caller's.

use crate::rarity::{DUNGEON_FAMILY, FOE_FAMILIES};

/// What a scrying costs: shards, then gold.
pub const SCRY_PRICE_SHARDS: f64 = 3.0;
pub const SCRY_PRICE_GOLD: f64 = 500.0;

/// `familyKinds(family)`: a family's dungeon kinds (DFRegion.DungeonTypes indices).
pub fn family_kinds(family: &str) -> Vec<i64> {
    DUNGEON_FAMILY.iter().enumerate().filter(|(_, f)| **f == Some(family)).map(|(i, _)| i as i64).collect()
}

/// `SCRY_FAMILIES`: the families with a dungeon kind of their own.
pub fn scry_families() -> Vec<&'static str> {
    FOE_FAMILIES.iter().map(|(id, _)| *id).filter(|f| !family_kinds(f).is_empty()).collect()
}

/// `SCRY_FAMILY_WORDS[family]`.
pub fn scry_family_words(family: &str) -> Option<&'static str> {
    Some(match family {
        "undead" => "The undead",
        "daedra" => "The daedra",
        "dragon" => "The dragons",
        "beast" => "The beasts of the wild",
        "brute" => "Orcs and giants",
        "caster" => "Mages and witches",
        "rogue" => "Thieves and assassins",
        "warrior" => "Warriors and knights",
        _ => return None,
    })
}

/// `DUNGEON_KIND_WORDS`, plural, DFRegion.DungeonTypes order.
pub const DUNGEON_KIND_WORDS: [&str; 19] = [
    "crypts",
    "orc strongholds",
    "human strongholds",
    "prisons",
    "desecrated temples",
    "mines",
    "natural caves",
    "covens",
    "vampire haunts",
    "laboratories",
    "harpy nests",
    "ruined castles",
    "spider nests",
    "giant strongholds",
    "dragon's dens",
    "barbarian strongholds",
    "volcanic caves",
    "scorpion nests",
    "cemeteries",
];

/// `familyPlaces(family)`: "crypts, vampire haunts, ruined castles and cemeteries".
pub fn family_places(family: &str) -> String {
    let w: Vec<&str> = family_kinds(family).iter().map(|k| DUNGEON_KIND_WORDS[*k as usize]).collect();
    match w.len() {
        0 => String::new(),
        1 => w[0].to_string(),
        n => format!("{} and {}", w[..n - 1].join(", "), w[n - 1]),
    }
}

/// One place a scrying may name.
#[derive(Clone, Debug, PartialEq)]
pub struct ScryRow {
    pub map_id: f64,
    pub discovered: bool,
    pub dungeon_type: f64,
    pub name: String,
    pub region_name: String,
    pub x: f64,
    pub y: f64,
}

/// `longitudeLatitudeToMapPixel(longitude, latitude)`: the map file's own pixel (BAY-OWN: MapsFile's frame).
pub fn longitude_latitude_to_map_pixel(longitude: f64, latitude: f64) -> (f64, f64) {
    ((longitude / 128.0).trunc(), 499.0 - (latitude / 128.0).trunc())
}

/// `nearestHidden(rows, family, at)`: the nearest place of the family's kinds on no map yet (neither the table's flag
/// nor `known`, the player's own store); ties to the lower map id.
pub fn nearest_hidden<'r>(
    rows: &'r [ScryRow],
    family: &str,
    at: (f64, f64),
    known: &dyn Fn(f64) -> bool,
) -> Option<&'r ScryRow> {
    let kinds = family_kinds(family);
    let mut best: Option<&ScryRow> = None;
    let mut best_d = f64::INFINITY;
    for r in rows {
        if !kinds.iter().any(|k| *k as f64 == r.dungeon_type) || r.discovered || known(r.map_id) {
            continue;
        }
        let d = (r.x - at.0).powi(2) + (r.y - at.1).powi(2);
        if d < best_d || (d == best_d && best.is_some_and(|b| r.map_id < b.map_id)) {
            best = Some(r);
            best_d = d;
        }
    }
    best
}

/// `scryRefusal(player, family, where)`: 'off', 'family', 'nowhere', 'none', 'shards', 'gold', or `None`.
pub fn scry_refusal(
    on: bool,
    family: &str,
    rows: &[ScryRow],
    at: Option<(f64, f64)>,
    known: &dyn Fn(f64) -> bool,
    shards: f64,
    gold: f64,
) -> Option<&'static str> {
    if !on {
        return Some("off");
    }
    if !scry_families().contains(&family) {
        return Some("family");
    }
    let Some(at) = at.filter(|_| !rows.is_empty()) else { return Some("nowhere") };
    if nearest_hidden(rows, family, at, known).is_none() {
        return Some("none");
    }
    if shards < SCRY_PRICE_SHARDS {
        return Some("shards");
    }
    if gold < SCRY_PRICE_GOLD {
        return Some("gold");
    }
    None
}
