//! The caravan's door, hosted (src/scenes/caravanHost.js createCaravanHost `offers` and `nextStop`), and the offline
//! journey with it (src/scenes/world.js's `travelWith` door): which choices a party's leader opens to the player, the
//! minute "travel on with them" goes to, and how that journey moves the clock and where it sets the player down.
//!
//! The law the door reads is dfo-society's (`lw_caravan_door`: `keeps_counter`, `escort_offer`, `escort_pay`); the rows'
//! words are dfo-ui-world's (`caravan::caravan_rows`). `offers` answers whether a choice was opened: `caravan_rows` of
//! this offer is empty when it was not.

use dfo_motor::jsmath::{floor, max, min};
use dfo_society::lw_trips::WALK_TO_H;
use dfo_ui_world::caravan::CaravanOffer;

/// What `offers` reads of the party and the character at the door's minute.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorRead<'a> {
    /// The person at the door leads the trip found for them.
    pub leads: bool,
    /// `keepsCounter(trip, res, t)`.
    pub keeps: bool,
    /// The character robbed this trip.
    pub robbed: bool,
    /// The character's escort contract's trip, if any.
    pub contract: Option<&'a str>,
    pub trip: &'a str,
    /// `escortOffer(trip, t)` and `escortPay(trip, level, 0, t)`.
    pub offer: bool,
    pub pay: f64,
    pub online: bool,
    /// The host wires a journey with the party (`travelWith`), and one may go from where the player stands (`travelFree`).
    pub door: bool,
    pub free: bool,
    pub t: f64,
    /// The trip's minute in at its town (`outT1`).
    pub out_t1: f64,
}

/// `offers`: the rules' answers the door's rows are built from, or None (no leader of a trip at the door).
pub fn caravan_offer(r: &DoorRead) -> Option<CaravanOffer> {
    if !r.leads {
        return None;
    }
    let mine = r.contract == Some(r.trip);
    Some(CaravanOffer {
        keeps_counter: r.keeps,
        robbed: r.robbed,
        // a contract of any trip shuts the hire; never the road of a party the character robbed
        hire_pay: (r.contract.is_none() && !r.robbed && r.offer).then_some(r.pay as i64),
        may_travel: mine && !r.online && r.door && r.free && r.t < r.out_t1,
    })
}

/// `nextStop(trip, t)`: the escort's next stop - the trouble ahead (`enc_t0`), the night's camp, the town.
pub fn next_stop(t: f64, out_t1: f64, enc_t0: Option<f64>) -> f64 {
    let mut stop = out_t1;
    if let Some(e) = enc_t0.filter(|&e| e > t && e < out_t1) {
        stop = min(stop, e - 1.0);
    }
    let dusk = floor(t / 1440.0) * 1440.0 + WALK_TO_H * 60.0;
    min(stop, if dusk > t { dusk } else { dusk + 1440.0 })
}

/// The offline journey with the party (world.js `travelWith`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TravelWith {
    /// Online the world's clock is everyone's: no journey.
    Online,
    /// Enemies near: refused with the travel map's line (`cannotTravelWithEnemiesNearby`).
    EnemiesNear,
    /// The clock moved `advance` minutes; the player set down 120 native units east of the party at minute `at`
    /// (`partyAt(trip, at)`), out to the open world first.
    Go { advance: f64, at: f64 },
}

/// world.js `travelWith(trip, until)` at sky minute `sky`.
pub fn travel_with(online: bool, enemies: bool, sky: f64, until: f64, out_t1: f64) -> TravelWith {
    if online {
        return TravelWith::Online;
    }
    if enemies {
        return TravelWith::EnemiesNear;
    }
    TravelWith::Go { advance: max(0.0, until - sky), at: min(until, out_t1 - 1.0) }
}

/// The party's set-down point: `partyAt`'s x and z, 120 native units east.
pub const SET_DOWN_EAST: f64 = 120.0;

/// `travel`: the contract's last minute beside the party after the journey (`near`, None for none kept).
pub fn escort_near_after(near: Option<f64>, until: f64) -> f64 {
    max(near.unwrap_or(until), until)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn travel_with_moves_the_clock_to_the_stop() {
        assert_eq!(travel_with(true, false, 0.0, 10.0, 20.0), TravelWith::Online);
        assert_eq!(travel_with(false, true, 0.0, 10.0, 20.0), TravelWith::EnemiesNear);
        assert_eq!(travel_with(false, false, 15.0, 10.0, 20.0), TravelWith::Go { advance: 0.0, at: 10.0 });
        assert_eq!(travel_with(false, false, 5.0, 30.0, 20.0), TravelWith::Go { advance: 25.0, at: 19.0 });
        assert_eq!(escort_near_after(None, 7.0), 7.0);
        assert_eq!(escort_near_after(Some(9.0), 7.0), 9.0);
    }
}
