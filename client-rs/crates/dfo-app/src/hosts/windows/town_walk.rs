//! The town walk (src/scenes/townWalkHost.js): a journey's pace through a town (the Imperial City's own wide pace,
//! every other town's), and the way through its walk grid. The grids are the streamed ground's (world/stream) and
//! the way is found on them there; this host keeps the pace and the bounds the JS keeps.

use dfo_rulesc::systems::travel::town_walk::{IMPERIAL_PACE_MAX, TOWN_PACE_MAX};

/// How many search steps one ask of a town way runs before it answers "pending".
pub const WAY_STEPS_AN_ASK: usize = 6;
/// How many towns' journey grids are kept.
pub const JOURNEY_GRIDS_MAX: usize = 4;

pub const UNPORTED: &[(&str, &str)] = &[
    ("townWalk", "src/scenes/townWalkHost.js:townPace, townWay (the town's walk grid: world/stream's)"),
    ("townWalk", "src/systems/travel/townWalk.js:carveNav, gatePassage (a journey grid's open gates)"),
];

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_imperial_city_walks_at_its_own_pace() {
        assert_eq!(TownWalk::pace_at(Some("imperial-city")), IMPERIAL_PACE_MAX);
        assert_eq!(TownWalk::pace_at(None), TOWN_PACE_MAX);
    }
}
