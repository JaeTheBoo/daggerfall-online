//! A house the arena took, moved (`src/systems/arena/arenaMove.js`): which house a displaced deed moves to, the new
//! house's crate key, and a dropped light carried as an item. Emptying a scene cache and moving the save's records
//! are the host's (they write the cache and the save), not ported.

use super::ladder::to_i32;
use serde::{Deserialize, Serialize};

/// The arena's cell in Daggerfall city (`src/world/arena/arenaCity.js` ARENA_CELL).
const ARENA_CELL: [i64; 2] = [4, 3];
/// `src/world/buildingNames.js` BUILDING_TYPES.House1 and House4.
const HOUSE1: i64 = 17;
const HOUSE4: i64 = 20;

// shortcut: private copy of src/world/arena/arenaCity.js:inArenaCell (owned by module world), dedupe at merge.
fn in_arena_cell(key: i64) -> bool {
    let k = to_i32(key as f64);
    key > 0 && i64::from(k >> 16) == ARENA_CELL[0] && i64::from((k >> 8) & 0xff) == ARENA_CELL[1]
}
// shortcut: private copy of src/world/buildingNames.js:isResidence (owned by module world), dedupe at merge.
fn is_residence(t: i64) -> bool {
    (HOUSE1..=HOUSE4).contains(&t)
}

/// `pick(n, mapId, oldKey)`: the house market's xorshift32, seeded by what names the move.
pub fn pick(n: usize, map_id: f64, old_key: f64) -> usize {
    let mut seed = (to_i32(map_id * 2_654_435_761.0) ^ to_i32(old_key + 1.0)) as u32;
    if seed == 0 {
        seed = 1;
    }
    for _ in 0..4 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
    }
    ((f64::from(seed) / 4_294_967_296.0) * n as f64).floor() as usize
}

/// A building of the city's list (`src/world/buildingSummaries.js`): its key and type.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingSummary {
    /// The building key.
    pub building_key: i64,
    /// The building type.
    pub building_type: i64,
}

/// `arenaHouseFor({ mapId, oldKey, oldType }, summaries, { held, isActiveQuestBuilding })`: the house a displaced deed
/// moves to - the old type first, any residence when none is free - or `None`.
pub fn arena_house_for<'a>(
    map_id: f64,
    old_key: f64,
    old_type: i64,
    summaries: &'a [BuildingSummary],
    held: &[i64],
    is_active_quest_building: Option<&dyn Fn(&BuildingSummary) -> bool>,
) -> Option<&'a BuildingSummary> {
    let mut free: Vec<&BuildingSummary> = summaries
        .iter()
        .filter(|s| {
            s.building_key > 0
                && !in_arena_cell(s.building_key)
                && !held.contains(&s.building_key)
                && !is_active_quest_building.is_some_and(|f| f(s))
        })
        .collect();
    free.sort_by_key(|s| s.building_key);
    let mut list: Vec<&BuildingSummary> = free.iter().copied().filter(|s| s.building_type == old_type).collect();
    if list.is_empty() {
        list = free.into_iter().filter(|s| is_residence(s.building_type)).collect();
    }
    if list.is_empty() {
        return None;
    }
    list.get(pick(list.len(), map_id, old_key)).copied()
}

/// `ARENA_CRATE_KEY`: the new house's first container in its scene.
pub const ARENA_CRATE_KEY: &str = "container:0";
/// `LIGHT_SECONDS_PER_CONDITION`.
const LIGHT_SECONDS_PER_CONDITION: f64 = 20.0;

/// `droppedLightItem(t)`'s answer: the item picking a dropped light up gives.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LightItem {
    /// The item group.
    pub group: &'static str,
    /// The template.
    pub template_index: i64,
    /// The template's hit points (`src/systems/item/itemTemplates.js` hitPoints).
    pub max_condition: i64,
    /// What burn is left, in 20 s steps, at least 1.
    pub current_condition: f64,
}
/// `droppedLightItem(t)`: a dropped light's saved entry (`itemTemplateIndex`, `time` as JS values) as an item, or
/// `None` for no light.
pub fn dropped_light_item(item_template_index: f64, time: f64) -> Option<LightItem> {
    let template = i64::from(to_i32(item_template_index));
    // LIGHT_GROUPS and the templates' hitPoints (Torch 247, Candle 253, Holy_candle 269).
    let (group, hp) = match template {
        247 => ("UselessItems2", 50),
        253 => ("UselessItems2", 16),
        269 => ("ReligiousItems", 20),
        _ => return None,
    };
    let t = if time.is_nan() { 0.0 } else { time };
    let t = if t == 0.0 { 0.0 } else { t };
    Some(LightItem {
        group,
        template_index: template,
        max_condition: hp,
        current_condition: 1f64.max((t / LIGHT_SECONDS_PER_CONDITION).ceil()),
    })
}
