//! The travel popup between the map's pick and the journey (src/ui/travel/travelPopUp.js `TravelPopUpWindow`, opened by
//! src/scenes/world.js buildTravelMapWindow's onTravel): a place picked on the map is held here, the popup prices it
//! for each choice (travel.js `calculateTravelTime`, `calculateTripCost`, `travelDays` through dfo-travel) with the
//! fare the map opened with (travelFareHost.js `travelFareDeps`, [`super::travel_fare`]), and Begin sends the trip.
//! The quote is shown only: the server prices and decides the journey.

use dfo_intent::{Intent, Player};
use dfo_travel::travel::{
    calculate_travel_time, calculate_trip_cost, climate, travel_days, FareOptions, Pixel, TripOptions,
};
use dfo_ui_world::travel::popup::{Choice, PopupState, Quote, ShipRefusal};

use super::travel_fare::FareDeps;
use crate::panels::PanelId;

/// A place picked on the map, waiting on the popup.
#[derive(Clone, Debug, PartialEq)]
pub struct Trip {
    pub from: (i32, i32),
    pub to: (i32, i32),
    pub fare: FareDeps,
    /// The popup is not opened yet.
    pub fresh: bool,
}

/// Items.Contains(Transportation, Horse / Small_cart) (DaggerfallTravelPopUp.cs:216, world.js `hasTransport`).
/// shortcut: the seam's items carry no template index, so the transport is known by its name; read
/// `templateIndex` 94 / 93 (itemTemplates.js TRANSPORT_HORSE / TRANSPORT_SMALL_CART) once Item carries it.
pub fn owned_transport(p: Option<&Player>) -> (bool, bool) {
    let has = |n: &str| p.is_some_and(|p| p.items.iter().any(|i| i.name.eq_ignore_ascii_case(n)));
    (has("Horse"), has("Small cart"))
}

/// The map's pick held for the popup, and the popup's Begin sent as the journey. `from` is the player's Bay pixel;
/// with none (past the Bay) the pick goes straight on, as before.
pub fn route(
    intents: Vec<Intent>,
    trip: &mut Option<Trip>,
    from: Option<(i32, i32)>,
    fare: Option<&FareDeps>,
) -> Vec<Intent> {
    let mut out = Vec::with_capacity(intents.len());
    for i in intents {
        match i {
            Intent::Travel { px, py } if from.is_some() && trip.is_none() => {
                *trip = Some(Trip {
                    from: from.unwrap_or_default(),
                    to: (px, py),
                    fare: fare.cloned().unwrap_or_default(),
                    fresh: true,
                });
            }
            Intent::Ui(a) if a.screen == PanelId::TravelPopup.name() && a.verb == "Travel" => {
                let to = trip.take().map(|t| t.to);
                // The choice rides as the window's ask, then the journey follows it. No server reads the ask yet, and online
                // land travel is refused (online/driver.rs ONLINE_LAND_TRAVEL_REFUSAL), so the choice counts offline only.
                out.push(Intent::Ui(a));
                if let Some((px, py)) = to {
                    out.push(Intent::Travel { px, py });
                }
            }
            i => out.push(i),
        }
    }
    out
}

/// BAY-OWN: the travel popup prices Bay picks only (the map's pages are the Bay's).
/// CLIMATE.PAK's Bay, read once (travelPopUp.js `deps.getClimateIndex`).
fn climate_at(x: i64, y: i64) -> i64 {
    use std::sync::OnceLock;
    static BAY: OnceLock<Option<Vec<i32>>> = OnceLock::new();
    const W: i32 = 1000;
    let bay = BAY.get_or_init(|| {
        let a = dfo_assets::arena2_path()?;
        let [m, c, p] = crate::places::maps_bytes(&a).ok()?;
        let maps = dfo_assets::maps::MapsFile::new(&m, &c, &p).ok()?;
        Some((0..500).flat_map(|y| (0..W).map(move |x| (x, y))).map(|(x, y)| maps.climate_index(x, y)).collect())
    });
    let (x, y) = (x as i32, y as i32);
    // shortcut: without ARENA2 every pixel reads as woodland; the server's own quote stands either way.
    match bay {
        Some(b) if (0..W).contains(&x) && (0..500).contains(&y) => i64::from(b[(y * W + x) as usize]),
        Some(_) => climate::OCEAN,
        None => climate::WOODLANDS,
    }
}

/// The popup's reads of a held trip.
pub struct TripState {
    pub trip: Trip,
    pub climate: fn(i64, i64) -> i64,
}

impl TripState {
    pub fn new(trip: Trip) -> TripState {
        TripState { trip, climate: climate_at }
    }
}

impl PopupState for TripState {
    /// travelPopUp.js `updateTravelTimes` (calculateTravelTime, then calculateTripCost, then travelDays).
    /// shortcut: no Akatosh fast travel (guildFastTravel), dragon or storm sea; the seam carries none of them.
    fn quote(&self, c: Choice) -> Quote {
        let f = &self.trip.fare;
        let o = TripOptions {
            speed_cautious: c.speed_cautious,
            sleep_mode_inn: c.sleep_mode_inn,
            travel_ship: c.travel_ship,
            has_horse: f.has_horse,
            has_cart: f.has_cart,
            has_dragon: false,
        };
        let px = |p: (i32, i32)| Pixel { x: i64::from(p.0), y: i64::from(p.1) };
        let t = calculate_travel_time(px(self.trip.from), px(self.trip.to), &o, 1.0, self.climate);
        let cost = calculate_trip_cost(
            t.minutes as f64,
            t.ocean_pixels as f64,
            &FareOptions {
                sleep_mode_inn: c.sleep_mode_inn,
                has_ship: f.has_ship,
                travel_ship: c.travel_ship,
                free_tavern_rooms: f.free_tavern_rooms,
                has_dragon: false,
            },
        );
        Quote {
            total_cost: cost.total_cost as i64,
            days: travel_days(t.minutes as f64) as i64,
            minutes: t.minutes,
            walked: false,
        }
    }
    fn gold_pieces(&self) -> i64 {
        self.trip.fare.gold_pieces
    }
    /// travelPopUp.js Begin's gold check. CLIENT-DECIDES: shown only; the server charges and refuses.
    fn affordable(&self, q: &Quote) -> bool {
        q.total_cost <= self.trip.fare.gold
    }
    /// shortcut: no disease or poison count reaches the client; the server warns. Feed diseaseCount when it does.
    fn diseased(&self) -> bool {
        false
    }
    /// Travel Options is off here (the popup is made with its refusals the server's).
    fn ship_refusal(&self, _c: Choice) -> Option<ShipRefusal> {
        None
    }
    fn no_world_time(&self) -> bool {
        self.trip.fare.no_world_time
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::UiAsk;

    fn begin() -> Intent {
        Intent::Ui(UiAsk { screen: PanelId::TravelPopup.name().into(), verb: "Travel".into(), args: vec![] })
    }

    #[test]
    fn a_pick_waits_on_the_popup_and_begin_sends_the_journey() {
        let mut trip = None;
        let fare = FareDeps { gold: 50, has_horse: true, ..Default::default() };
        let out = route(vec![Intent::Travel { px: 200, py: 150 }], &mut trip, Some((100, 150)), Some(&fare));
        assert!(out.is_empty(), "the pick is held");
        let t = trip.clone().unwrap();
        assert!(t.fresh && t.fare.has_horse && t.to == (200, 150));
        let out = route(vec![begin()], &mut trip, Some((100, 150)), None);
        assert!(matches!(out.as_slice(), [Intent::Ui(_), Intent::Travel { px: 200, py: 150 }]));
        assert!(trip.is_none());
    }

    #[test]
    fn past_the_bay_the_pick_goes_straight_on() {
        let mut trip = None;
        let out = route(vec![Intent::Travel { px: 1, py: 2 }], &mut trip, None, None);
        assert_eq!(out, vec![Intent::Travel { px: 1, py: 2 }]);
    }

    #[test]
    fn the_quote_follows_the_choice_and_the_horse() {
        let trip = |horse| Trip {
            from: (100, 100),
            to: (140, 100),
            fare: FareDeps { gold: 3, has_horse: horse, ..Default::default() },
            fresh: false,
        };
        let land = |_: i64, _: i64| climate::WOODLANDS;
        let s = TripState { trip: trip(false), climate: land };
        let cautious = s.quote(Choice::default());
        let reckless = s.quote(Choice { speed_cautious: false, ..Choice::default() });
        assert!(reckless.minutes < cautious.minutes);
        // inns: 5 pieces a day past the first night's 5
        assert!(cautious.total_cost >= 5 && !s.affordable(&cautious));
        let horse = TripState { trip: trip(true), climate: land }.quote(Choice::default());
        assert!(horse.minutes < cautious.minutes);
        let camp = s.quote(Choice { sleep_mode_inn: false, ..Choice::default() });
        assert_eq!(camp.total_cost, 0);
    }

    #[test]
    fn a_horse_and_a_cart_are_read_off_the_pack() {
        let mut p = Player::default();
        p.items.push(dfo_intent::Item { name: "Horse".into(), ..Default::default() });
        assert_eq!(owned_transport(Some(&p)), (true, false));
    }
}
