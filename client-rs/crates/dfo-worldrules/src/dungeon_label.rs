//! src/world/dungeon/dungeonLabel.js: what a surface says of a dungeon online - its tier and its size - and the places the
//! port made as dungeons, which carry no label.
//!
//! The online size asks the size law for the built dungeon (src/world/smallerDungeons.js dungeonLocationFor), which the scene
//! owns; the caller hands in that built dungeon's block count.

use serde_json::Value;

/// A dungeon of this many blocks or fewer reads Small (src/world/smallerDungeons.js SMALLER_DUNGEON_THRESHOLD).
pub const SMALLER_DUNGEON_THRESHOLD: usize = 5;
/// ... and Medium up to this many (MEDIUM_DUNGEON_THRESHOLD).
pub const MEDIUM_DUNGEON_THRESHOLD: usize = 8;

/// The made places' dungeon location ids: the Burning Court, the arena floor, the Shattered Hour, an Elite Breach's
/// hall, the Sky-Ketch; and the arena's undercroft.
pub const GATE_ARENA_LOCATION_ID: f64 = 2147479552.0;
pub const ARENA_FLOOR_LOCATION_ID: f64 = 2147479808.0;
pub const SD_REALM_LOCATION_ID: f64 = 2147480064.0;
pub const EG_HALL_LOCATION_ID: f64 = 2147480320.0;
pub const KT_SHIP_LOCATION_ID: f64 = 2147480576.0;
pub const UNDERCROFT_LOCATION_ID: f64 = 55398.0;

fn location_id(loc: &Value) -> Option<f64> {
    loc.pointer("/dungeon/recordElement/header/locationId").and_then(Value::as_f64)
}

fn safe_int(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64).is_some_and(|x| x == x.trunc() && x.abs() <= 9007199254740991.0)
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// Is this a place the port made, standing in the dungeon host: no dungeon to tier?
pub fn made_dungeon(loc: &Value) -> bool {
    let id = location_id(loc);
    let is = |want: f64| id == Some(want);
    (safe_int(loc.get("gate")) && is(GATE_ARENA_LOCATION_ID))
        || (loc.get("arenaFloor").is_some_and(Value::is_string) && is(ARENA_FLOOR_LOCATION_ID))
        || (truthy(loc.get("arenaUndercroft")) && is(UNDERCROFT_LOCATION_ID))
        || (safe_int(loc.get("sdRealm")) && is(SD_REALM_LOCATION_ID))
        || (loc.get("egBreach").is_some_and(Value::is_string)
            && safe_int(loc.get("egCircle"))
            && is(EG_HALL_LOCATION_ID))
        || (loc.pointer("/ketch/key").is_some_and(Value::is_string) && is(KT_SHIP_LOCATION_ID))
}

/// A built dungeon's size class by its block count: small, medium or large; `None` with no blocks.
pub fn dungeon_size_class(blocks: usize) -> Option<&'static str> {
    match blocks {
        0 => None,
        n if n <= SMALLER_DUNGEON_THRESHOLD => Some("small"),
        n if n <= MEDIUM_DUNGEON_THRESHOLD => Some("medium"),
        _ => Some("large"),
    }
}

/// A dungeon label: the tier's key and words, and the size's word when known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DungeonLabel {
    pub tier: &'static str,
    pub text: &'static str,
    pub size: Option<&'static str>,
}

/// What the surfaces draw for a dungeon online: `None` for a place with no dungeon or one the port made.
/// `built_blocks` is the online-built dungeon's block count, or `None` when the place has no blocks of its own.
pub fn dungeon_tier_label(loc: &Value, built_blocks: Option<usize>) -> Option<DungeonLabel> {
    let tier = dfo_realm_tier(loc)?;
    if made_dungeon(loc) {
        return None;
    }
    let text = match tier {
        "super" => "Abyss Dungeon",
        "elite" => "Elite Dungeon",
        _ => "Regular Dungeon",
    };
    let has_blocks = loc.pointer("/dungeon/blocks").and_then(Value::as_array).is_some_and(|b| !b.is_empty());
    let size =
        if truthy(loc.get("hasDungeon")) && has_blocks { built_blocks.and_then(dungeon_size_class) } else { None };
    let size = size.map(|s| match s {
        "small" => "Small",
        "medium" => "Medium",
        _ => "Large",
    });
    Some(DungeonLabel { tier, text, size })
}

/// src/systems/dungeon/dungeonTier.js dungeonTier over a location.
fn dfo_realm_tier(loc: &Value) -> Option<&'static str> {
    if !truthy(loc.get("hasDungeon")) {
        return None;
    }
    if loc.get("superTier") == Some(&Value::Bool(true)) {
        return Some("super");
    }
    Some(if loc.get("elite") == Some(&Value::Bool(true)) { "elite" } else { "regular" })
}
