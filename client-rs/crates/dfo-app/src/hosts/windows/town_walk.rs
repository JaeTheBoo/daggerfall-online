//! The town walk (src/scenes/townWalkHost.js): a journey's pace through a town (the Imperial City's own wide pace,
//! every other town's), and the way through its walk grid. The grids are the streamed ground's (world/stream) and
//! the way is found on them there; this host keeps the pace and the bounds the JS keeps.

use dfo_rulesc::systems::travel::town_walk::{
    carve_nav, gate_passage, CarvedNav, Cell, GATE_REACH_CELLS, IMPERIAL_PACE_MAX, TOWN_PACE_MAX,
};
use dfo_society::lw_town_paths::NavGrid;

/// How many search steps one ask of a town way runs before it answers "pending".
pub const WAY_STEPS_AN_ASK: usize = 6;
/// How many towns' journey grids are kept.
pub const JOURNEY_GRIDS_MAX: usize = 4;

pub const UNPORTED: &[(&str, &str)] =
    &[("townWalk", "src/scenes/townWalkHost.js:townPace, townWay (the town's walk grid: world/stream's)")];

#[derive(Default)]
pub struct TownWalk;

impl TownWalk {
    /// `paceAt(x, y)`: the pace through the town whose capital (if any) is `capital`.
    pub fn pace_at(capital: Option<&str>) -> f64 {
        if capital == Some("imperial-city") {
            IMPERIAL_PACE_MAX
        } else {
            TOWN_PACE_MAX
        }
    }
}

impl TownWalk {
    /// src/scenes/townWalkHost.js `journeyGrid`: the town's grid with a passage carved through each open gate (the
    /// gates' nav cells, `open` or shut). None where nothing is carved.
    // shortcut: no caller yet; the streamed ground keeps no town nav grid in Rust. Call it from world/stream once it does.
    #[allow(dead_code)]
    pub fn journey_grid(nav: &dyn NavGrid, gates: &[(Cell, bool)]) -> Option<CarvedNav> {
        let passages: Vec<Vec<Cell>> =
            gates.iter().filter(|g| g.1).filter_map(|g| gate_passage(nav, g.0, GATE_REACH_CELLS)).collect();
        carve_nav(nav, &passages)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_imperial_city_walks_at_its_own_pace() {
        assert_eq!(TownWalk::pace_at(Some("imperial-city")), IMPERIAL_PACE_MAX);
        assert_eq!(TownWalk::pace_at(None), TOWN_PACE_MAX);
    }
}
