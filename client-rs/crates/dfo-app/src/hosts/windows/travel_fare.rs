//! The travel map's fare doors (src/scenes/travelFareHost.js `travelFareDeps`): what the fare reads of the player,
//! gathered, a knightly order's free passage and rooms among them (src/systems/guild/guildServices.js
//! `freeShipTravel`, `freeTavernRooms`, through dfo-travel). The trip's price is the popup's (ui/travel/travelPopUp.js).

use dfo_travel::journey::{free_ship_travel, free_tavern_rooms, Knight};

pub const UNPORTED: &[(&str, &str)] = &[];

/// The player's knightly order membership (`joinedGuildOfGroup(.., KnightlyOrder)`): its guild name (`Order:<name>`)
/// and rank; with the region the player stands in (0 in the wild) and the order's home region.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrderRead {
    pub guild: String,
    pub rank: f64,
    pub region_index: f64,
    pub order_region: Option<f64>,
}

impl OrderRead {
    fn knight(&self) -> Option<Knight> {
        self.guild.strip_prefix("Order:").and_then(|o| Knight::of(o, self.rank))
    }
}

/// What the fare reads (`travelFareDeps()`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FareDeps {
    /// Coins and letters of credit (`totalGoldAmount`), and coins alone (`goldAmount`).
    pub gold: i64,
    pub gold_pieces: i64,
    pub has_horse: bool,
    pub has_cart: bool,
    pub has_ship: bool,
    /// A knight's free inn nights (`freeTavernRooms`).
    pub free_tavern_rooms: bool,
    /// Online the trip takes no world time, and the popup says so (`sharedClockOn`).
    pub no_world_time: bool,
    pub current_map_id: Option<f64>,
}

#[derive(Default)]
pub struct TravelFare;

impl TravelFare {
    /// The deps as the player stands: `owned` the transport window's (horse, cart, ship sailed), `online` the shared
    /// clock, `order` the knightly membership (`hasShip`: a sailed ship or rank 6's free passage).
    pub fn deps(
        p: Option<&dfo_intent::Player>,
        owned: (bool, bool, bool),
        online: bool,
        map: Option<f64>,
        order: Option<&OrderRead>,
    ) -> FareDeps {
        let gold = p.map_or(0, |p| p.gold);
        let knight = order.and_then(|o| o.knight().map(|k| (k, o)));
        FareDeps {
            gold,
            gold_pieces: gold,
            has_horse: owned.0,
            has_cart: owned.1,
            has_ship: owned.2 || knight.as_ref().is_some_and(|(k, _)| free_ship_travel(k)),
            free_tavern_rooms: knight
                .as_ref()
                .is_some_and(|(k, o)| free_tavern_rooms(k, Some(o.region_index), o.order_region)),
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
        let d = TravelFare::deps(Some(&p), (true, false, false), true, Some(3.0), None);
        assert!(d.no_world_time && d.has_horse && !d.has_ship && !d.free_tavern_rooms);
        assert_eq!(d.gold, 40);
    }

    #[test]
    fn a_knight_sails_free_from_rank_6_and_sleeps_free_from_rank_4_or_at_home() {
        // guildServices.js: freeShipTravel rank >= 6; freeTavernRooms rank >= 4 or the order's own region.
        let o = |rank: f64, region: f64| OrderRead {
            guild: "Order:Rose".into(),
            rank,
            region_index: region,
            order_region: Some(17.0),
        };
        let d = |o: &OrderRead| TravelFare::deps(None, (false, false, false), false, None, Some(o));
        assert!(d(&o(6.0, 0.0)).has_ship && d(&o(6.0, 0.0)).free_tavern_rooms);
        assert!(!d(&o(5.0, 0.0)).has_ship && d(&o(4.0, 0.0)).free_tavern_rooms);
        assert!(!d(&o(3.0, 0.0)).free_tavern_rooms && d(&o(3.0, 17.0)).free_tavern_rooms);
        let not_order = OrderRead { guild: "Mages".into(), rank: 9.0, ..o(9.0, 0.0) };
        assert!(!d(&not_order).has_ship);
    }
}
