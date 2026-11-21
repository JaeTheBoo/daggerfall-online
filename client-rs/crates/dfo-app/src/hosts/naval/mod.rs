//! The naval host (src/scenes/naval/navalHost.js `createNavalHost`), stood as far as the client's sea needs it: the
//! sea's ships about the captain (the treasure fleet's sailing, stood, steered and let go), drawn as the world's
//! boats, and the storm's strikes the sea's ventures read.

pub mod sea;
pub mod strikes;

use crate::world::boats::SeaBoat;
use crate::world::treasure_fleet::{FleetList, TreasureFleet};

/// The naval host's state, stepped from the client's frame.
#[derive(Default)]
pub struct NavalHost {
    /// world.js `lightning`: the storm overhead's strikes (`seaVentures.step(lightning?.strikes ?? 0)`).
    pub strikes: strikes::Strikes,
    pub sea: sea::Sea,
    pub fleet: TreasureFleet,
    /// The ships were handed to the world's boats last frame (so an emptied sea clears them once).
    shown: bool,
}

/// What a naval frame hands back: the flagship's ends for the ventures' book, lines to say.
#[derive(Default)]
pub struct NavalOut {
    pub ended: Vec<(f64, String)>,
    pub said: Vec<String>,
}

impl NavalHost {
    /// One frame on open ground (`at`): the fleet's feed when the ventures gave one (`naval.fleet(list, { sunk })`),
    /// then the sea sailed.
    pub fn step(&mut self, dt: f64, fleet: Option<&(Option<FleetList>, bool)>, at: &sea::SeaAt) -> NavalOut {
        let mut doors = sea::FleetDoors { sea: &mut self.sea, at, ended: Vec::new(), said: Vec::new() };
        if let Some((list, sunk)) = fleet {
            self.fleet.step(&mut doors, list.as_ref(), *sunk);
        }
        let out = NavalOut { ended: std::mem::take(&mut doors.ended), said: std::mem::take(&mut doors.said) };
        self.sea.step(dt, at.water);
        out
    }

    /// Off the open ground (in a building, a dungeon, or no ground streamed): the sea is let go.
    pub fn stand_down(&mut self) {
        self.sea.clear();
    }

    /// The boats to hand the world this frame: the sea's ships, or none once when it emptied; `None` leaves the
    /// world's own (an offline scene's) untouched.
    pub fn boats(&mut self) -> Option<Vec<SeaBoat>> {
        let shown = !self.sea.entries.is_empty();
        let was = std::mem::replace(&mut self.shown, shown);
        (shown || was).then(|| self.sea.boats())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::treasure_fleet::ListShip;

    #[test]
    fn the_fleet_fed_stands_its_ships_and_they_are_drawn() {
        let mut h = NavalHost::default();
        let water = |_: f64, _: f64, _: i64| true;
        let at = sea::SeaAt { feet: [0.0; 3], sea_y: 0.0, water: &water, launches: true };
        let ship = |seed, x: f64| ListShip {
            seed,
            class_id: "merchantGalleon".into(),
            flag: seed == 1,
            pos: [x, 0.0, 0.0],
            yaw: 0.0,
            ahead: [x, 0.0, 600.0],
        };
        let list = FleetList { n: 3.0, band: "deep".into(), ships: vec![ship(1, 100.0), ship(2, 5000.0)] };
        h.step(0.1, Some(&(Some(list), false)), &at);
        assert_eq!(h.sea.entries.len(), 1, "only the ship within FLEET_STAND_M stands");
        assert_eq!(h.sea.entries[0].course, Some([100.0, 600.0]));
        assert_eq!(h.boats().map(|b| b.len()), Some(1));
        h.stand_down();
        assert_eq!(h.boats(), Some(vec![]), "the emptied sea clears the world's boats once");
        assert_eq!(h.boats(), None);
    }
}
