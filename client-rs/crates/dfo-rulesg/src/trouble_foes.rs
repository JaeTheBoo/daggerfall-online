//! The foes a party on the road meets (`// src/scenes/livingWorld/troubleFoes.js`): on the land the campers' themed
//! group at the place the trouble falls (past the Bay, on that pixel's own wild), at the party's level and size;
//! inside a dive's dungeon its type's own table.
//!
//! CLIENT-DECIDES: src/scenes/livingWorld/troubleFoes.js:26 `troubleFoesOf`: the page rolls the foes the living
//! world's trouble meets on its own dice. Server: the game server would roll them, given the trouble's place.

use dfo_rulesd::systems::camp_encounters::{classic_table, roll_group_composition};
use dfo_sysa::encounters::{choose_random_enemy, EncounterCtx};

/// A trouble's ask (`{ climateIndex, px, py, dungeonType, minute, level, size }`).
#[derive(Clone, Debug, PartialEq)]
pub struct TroubleAsk {
    pub climate_index: f64,
    /// Where it falls; None off the map.
    pub px: Option<f64>,
    pub py: Option<f64>,
    /// Inside a dive's dungeon, its type.
    pub dungeon_type: Option<f64>,
    pub minute: f64,
    pub level: f64,
    pub size: f64,
}

/// The trouble's foes (`troubleFoesOf(...)(q)`): mobile types, or None where nothing spawns. `fauna_at(px, py)` the
/// pixel's zone's band (None on the Bay and at sea).
pub fn trouble_foes(
    q: &TroubleAsk,
    fauna_at: impl Fn(f64, f64) -> Option<[i64; 3]>,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<Vec<i64>> {
    if let Some(dungeon_type) = q.dungeon_type {
        let ctx = EncounterCtx { dungeon_type: Some(dungeon_type), player_level: Some(q.level), ..Default::default() };
        let n = if q.size.is_finite() && q.size > 0.0 { q.size as usize } else { 0 };
        return Some((0..n).map(|_| choose_random_enemy(&ctx, rolls)).filter(|m| *m >= 0).collect());
    }
    let fauna = match (q.px, q.py) {
        (Some(px), Some(py)) => fauna_at(px, py),
        _ => None,
    };
    let ctx = EncounterCtx {
        climate_index: Some(q.climate_index),
        fauna,
        sky_minutes: Some(q.minute),
        game_minutes: f64::NAN,
        in_location_rect: false,
        player_level: Some(q.level),
        ..Default::default()
    };
    roll_group_composition(&ctx, Some(q.size), &classic_table, rolls).map(|g| g.mobile_types)
}
