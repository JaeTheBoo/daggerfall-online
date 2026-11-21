//! The travel map's fare doors (src/scenes/travelFareHost.js `travelFareDeps`): what the fare reads of the player,
//! gathered. The fare itself and a knightly order's free passage are rules nobody has ported: the popup shows the
//! fare the world sends.

pub const UNPORTED: &[(&str, &str)] = &[
    (
        "travelFare",
        "src/systems/guild/guildServices.js:freeShipTravel, freeTavernRooms (an order's free passage and rooms)",
    ),
    ("travelFare", "src/systems/travel/travelFare.js:travelFare (the trip's price: the world's)"),
];

/// What the fare reads (`travelFareDeps()`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FareDeps {
    /// Coins and letters of credit (`totalGoldAmount`), and coins alone (`goldAmount`).
    pub gold: i64,
    pub gold_pieces: i64,
    pub has_horse: bool,
    pub has_cart: bool,
    pub has_ship: bool,
    /// Online the trip takes no world time, and the popup says so (`sharedClockOn`).
    pub no_world_time: bool,
    pub current_map_id: Option<f64>,
}

#[derive(Default)]
pub struct TravelFare;

impl TravelFare {
    /// The deps as the player stands: `owned` the transport window's (horse, cart, ship), `online` the shared clock.
    pub fn deps(p: Option<&dfo_intent::Player>, owned: (bool, bool, bool), online: bool, map: Option<f64>) -> FareDeps {
        let gold = p.map_or(0, |p| p.gold);
        FareDeps {
            gold,
            gold_pieces: gold,
            has_horse: owned.0,
            has_cart: owned.1,
            has_ship: owned.2,
            no_world_time: online,
            current_map_id: map,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn online_the_trip_takes_no_world_time() {
        let p = dfo_intent::Player { gold: 40, ..Default::default() };
        let d = TravelFare::deps(Some(&p), (true, false, false), true, Some(3.0));
        assert!(d.no_world_time && d.has_horse && !d.has_ship);
        assert_eq!(d.gold, 40);
    }
}
