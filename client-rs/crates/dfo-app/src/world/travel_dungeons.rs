//! The dungeons the travel view marks (src/scenes/travelViewDungeonsHost.js `travelViewDungeons`): TV6's law
//! (dfo-rulesc `near_dungeons`) over the map's dungeon rows about the traveller, kept until the pixel, the finds, the
//! grid or the index move. The lairs past the Bay (travelLairs.js), the Veil's isles and the filed spawns are not read
//! here yet; dfo-app has no travel view of its own to step this from, so the view's frame calls it once it stands.

use dfo_rulesc::systems::travel::dungeons::{near_dungeons, DungeonRow, NearAsk, NearDungeon};
use dfo_rulesc::systems::travel::far_places::TV_FAR_RANGE;
use serde_json::Value;

/// src/systems/travel/travelDungeons.js TV_DUNGEON_MAX: the most the view marks past its grid.
pub const TV_DUNGEON_MAX: usize = 12;

/// What the list was read for: the traveller's pixel, the finds' generation, the grid and the index's.
type Kept = ((f64, f64), u64, f64, u64);

/// The travel view's dungeon list.
#[derive(Default)]
pub struct TravelDungeons {
    kept: Option<Kept>,
    list: Vec<NearDungeon>,
}

impl TravelDungeons {
    /// The list at the traveller's pixel `at`: `found_gen` moves with the finds and charts, `index_gen` with the pixel
    /// index; `loc_at(x, y)` the place standing on a pixel, `is_found(x, y)` whether the player found it.
    #[allow(clippy::too_many_arguments)]
    pub fn list(
        &mut self,
        at: (f64, f64),
        found_gen: u64,
        grid: f64,
        index_gen: u64,
        rows: &[DungeonRow],
        loc_at: &dyn Fn(f64, f64) -> Value,
        is_found: &dyn Fn(f64, f64) -> bool,
    ) -> &[NearDungeon] {
        let key = (at, found_gen, grid.max(1.0), index_gen);
        if self.kept != Some(key) {
            let none = |_: &_| false;
            self.list = near_dungeons(&NearAsk {
                at,
                dungeons: rows,
                loc_at,
                is_found,
                spawns: &[],
                spawn_known: &none,
                spawn_found: &none,
                spawn_gone: &none,
                grid: key.2,
                range: TV_FAR_RANGE,
                max: TV_DUNGEON_MAX,
            });
            self.kept = Some(key);
        }
        &self.list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::cell::Cell;

    #[test]
    fn the_list_is_read_again_only_when_the_traveller_or_the_finds_move() {
        let rows = vec![
            DungeonRow { x: 10.0, y: 10.0, row: json!({ "mapID": 1 }) },
            DungeonRow { x: 100.0, y: 10.0, row: json!({ "mapID": 2 }) },
        ];
        let asked = Cell::new(0);
        let loc_at = |_: f64, _: f64| {
            asked.set(asked.get() + 1);
            json!({ "name": "Hold" })
        };
        let mut tv = TravelDungeons::default();
        let n = tv.list((12.0, 10.0), 0, 3.0, 0, &rows, &loc_at, &|_, _| false).len();
        assert_eq!(n, 1, "the far one is past the range");
        tv.list((12.0, 10.0), 0, 3.0, 0, &rows, &loc_at, &|_, _| false);
        assert_eq!(asked.get(), 1, "kept");
        tv.list((12.0, 10.0), 1, 3.0, 0, &rows, &loc_at, &|_, _| false);
        assert_eq!(asked.get(), 2, "a find reads it again");
    }
}
