//! A caravan's door on the road (src/scenes/caravanHost.js `offers`, `slain`, `caught`): its leader's choice opened
//! before the talk (dfo-ui-world `caravan::caravan_rows`, its ask line), and each press and each deed against the party
//! sent as a request. The living world's law (whether a leader keeps a counter, offers escort work and its pay, a
//! hold-up, the reports and the escort's pay: dfo-society `lw_caravan_door`) is the server's; its answer for a leader
//! comes in as a [`CaravanOffer`].
//!
//! CLIENT-DECIDES in the JS: the counter's roll, the hold-up's yield, the reports charged to a region and the escort's
//! pay, all kept in the character's own records. Here each is the server's, asked by request.
//! The door's choices and the offline journey's clock and set-down are dfo-rulesl `caravan` (`caravan_offer`,
//! `next_stop`, `travel_with`); the journey itself is asked of the server.

use dfo_rulesl::caravan::{caravan_offer, next_stop, travel_with, DoorRead, TravelWith};
use dfo_ui_world::caravan::{ask_line, caravan_rows, CaravanOffer, CaravanPress, CaravanRow};

use super::{ask, HostOut};

/// world.js CANNOT_TRAVEL_ENEMIES_TEXT: the journey refused with foes about.
pub const CANNOT_TRAVEL_ENEMIES_TEXT: &str = "You cannot travel with enemies nearby.";

/// A leader's choice open now: the trip it is for, its line and its rows.
#[derive(Clone, Debug, PartialEq)]
pub struct CaravanChoice {
    pub trip: String,
    pub line: String,
    pub rows: Vec<CaravanRow>,
}

#[derive(Debug, Default)]
pub struct CaravanHost {
    pub open: Option<CaravanChoice>,
}

impl CaravanHost {
    /// `offers(person, talk)`: a trip's leader (`first_name`) asks first when the law's answer gives a row. Answers
    /// whether a choice opened (the talk waits behind it as its Talk row).
    pub fn offers(&mut self, trip: &str, first_name: &str, offer: &CaravanOffer) -> bool {
        let rows = caravan_rows(offer);
        if rows.is_empty() {
            return false;
        }
        self.open = Some(CaravanChoice { trip: trip.to_owned(), line: ask_line(first_name), rows });
        true
    }

    /// `offers` over the door's read: the rules' offer (none when the person leads no trip), then its choice.
    pub fn door(&mut self, first_name: &str, r: &DoorRead) -> bool {
        caravan_offer(r).is_some_and(|o| self.offers(r.trip, first_name, &o))
    }

    /// world.js `travelWith(trip, nextStop(trip, t))`: the journey to the escort's next stop asked of the server (the
    /// minutes the clock moves and the party's minute the player is set down beside), or the refusal said.
    #[allow(clippy::too_many_arguments)] // the door's reads, as the JS takes them
    pub fn travel(
        &mut self,
        trip: &str,
        online: bool,
        enemies: bool,
        sky: f64,
        out_t1: f64,
        enc_t0: Option<f64>,
        out: &mut HostOut,
    ) -> TravelWith {
        let r = travel_with(online, enemies, sky, next_stop(sky, out_t1, enc_t0), out_t1);
        match r {
            TravelWith::Online => {}
            TravelWith::EnemiesNear => out.says.push(CANNOT_TRAVEL_ENEMIES_TEXT.to_owned()),
            TravelWith::Go { advance, at } => {
                out.intents.push(ask("caravan", "journey", vec![trip.to_owned(), advance.to_string(), at.to_string()]))
            }
        }
        r
    }

    /// A row pressed: the choice shut and its request sent (Talk and Goodbye ask nothing of the server). Answers
    /// whether the talk goes on.
    pub fn press(&mut self, press: CaravanPress, out: &mut HostOut) -> bool {
        let Some(c) = self.open.take() else { return false };
        let verb = match press {
            CaravanPress::Take => "take",
            CaravanPress::Buy => "buy",
            CaravanPress::Sell => "sell",
            CaravanPress::Hire => "hire",
            CaravanPress::Travel => "travel",
            CaravanPress::Talk => return true,
            CaravanPress::Goodbye => return false,
        };
        out.intents.push(ask("caravan", verb, vec![c.trip]));
        false
    }

    /// `slain(res)` / `caught(res)`: a traveller of a party struck down or a hand caught in a purse, reported.
    pub fn deed(&mut self, trip: &str, who: &str, murder: bool, out: &mut HostOut) {
        let crime = if murder { "murder" } else { "pickpocketing" };
        out.intents.push(ask("caravan", "report", vec![trip.to_owned(), crime.to_owned(), who.to_owned()]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leader_with_work_opens_a_choice_and_a_hire_is_asked() {
        let mut h = CaravanHost::default();
        assert!(!h.offers("t1", "Ann", &CaravanOffer::default()), "nothing to offer: the talk goes on");
        assert!(h.offers("t1", "Ann", &CaravanOffer { hire_pay: Some(40), ..Default::default() }));
        assert_eq!(h.open.as_ref().unwrap().line, ask_line("Ann"));
        let mut out = HostOut::default();
        assert!(!h.press(CaravanPress::Hire, &mut out));
        assert_eq!(out.intents, vec![ask("caravan", "hire", vec!["t1".into()])]);
        assert!(h.open.is_none());
    }

    #[test]
    fn the_door_reads_the_rules_and_the_journey_goes_to_the_next_stop() {
        let mut h = CaravanHost::default();
        let r = DoorRead {
            leads: true,
            keeps: false,
            robbed: false,
            contract: None,
            trip: "t1",
            offer: true,
            pay: 40.0,
            online: false,
            door: true,
            free: true,
            t: 100.0,
            out_t1: 200.0,
        };
        assert!(h.door("Ann", &r));
        assert!(!h.door("Ann", &DoorRead { leads: false, ..r }), "no leader, no choice");
        let mut out = HostOut::default();
        assert_eq!(h.travel("t1", false, true, 100.0, 200.0, None, &mut out), TravelWith::EnemiesNear);
        assert_eq!(out.says, vec![CANNOT_TRAVEL_ENEMIES_TEXT.to_owned()]);
        let go = h.travel("t1", false, false, 100.0, 200.0, Some(150.0), &mut out);
        assert_eq!(go, TravelWith::Go { advance: 49.0, at: 149.0 }, "the trouble ahead is the stop");
        assert_eq!(out.intents, vec![ask("caravan", "journey", vec!["t1".into(), "49".into(), "149".into()])]);
    }
}
