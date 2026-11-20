//! The land's own wild (src/systems/bounty/bountyQuarry.js): every monster a pixel's wild-by-day and wild-by-night tables
//! hold, with its level, for a bounty's quarry. The encounter tables, the monsters' rows and their levels as the game
//! loaded them (Daggerfall Enemy Expansion, Meaner Monsters) are the host's: [`Wild`] hands them in. The host's
//! per-pixel memo (`bountyLandWild`) is glue and stays with it.

use dfo_sysa::encounters::{resolve_encounter_table_index, EncounterCtx};

/// What the land's wild reads of the loaded game.
pub trait Wild {
    /// `encounterTableChoices(index)`: the tables a table index draws from.
    fn tables(&self, index: i64) -> Vec<Vec<i64>>;
    /// `ENEMY_BASICS[id]?.behaviour === 'Aquatic'`.
    fn aquatic(&self, id: i64) -> bool;
    /// The monster's level as the game loaded it (`faunaLevelIn`), None where it has none.
    fn level(&self, id: i64) -> Option<f64>;
}

/// A monster's id: Daggerfall's (under 128) or Enemy Expansion's (256 to 383), never a person's.
pub fn is_monster(id: i64) -> bool {
    (0..128).contains(&id) || (256..384).contains(&id)
}

/// `landWildOf(climateIndex, fauna)`: `[id, level]` for every monster of the pixel's day and night tables, by id.
/// `fauna` is a zone's band past the Bay (None on the Bay).
pub fn land_wild_of(w: &dyn Wild, climate_index: f64, fauna: Option<[i64; 3]>) -> Vec<(i64, f64)> {
    let mut ids: Vec<i64> = Vec::new();
    for is_day in [true, false] {
        let ctx = EncounterCtx {
            climate_index: Some(climate_index),
            fauna,
            in_location_rect: false,
            is_day,
            ..Default::default()
        };
        let Some(index) = resolve_encounter_table_index(&ctx) else { continue };
        for table in w.tables(index) {
            for id in table {
                if is_monster(id) && !w.aquatic(id) && !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
    }
    ids.sort_unstable();
    ids.into_iter().filter_map(|id| w.level(id).filter(|l| l.is_finite()).map(|l| (id, l))).collect()
}
