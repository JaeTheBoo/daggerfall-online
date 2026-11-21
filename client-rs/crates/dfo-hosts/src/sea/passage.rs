//! A booked passage's helm as a passenger holds it (src/scenes/naval/passageHelm.js): while the master sails her on
//! her voyage, the passenger's own keys steer nothing - only the keys a passenger may press (going ashore, the
//! journey's key, the time dial) pass through - and the helm's card shows her passage, her load and the dial.
//! Booking, fares and the voyage are the passage law's.

/// The keys a passenger may press while the master sails.
pub const PASSENGER_KEYS: [&str; 5] =
    ["BoatDisembark", "Transport", "BoatTimeScaleUp", "BoatTimeScaleDown", "BoatTimeScaleReset"];

/// src/systems/naval/passage.js charterRecord's `to`: where the passage goes.
#[derive(Debug, Clone, PartialEq)]
pub struct CharterTo {
    pub name: String,
    pub px: i32,
    pub py: i32,
}

/// The journey's hand: the keys it holds and presses for the master's helm, whether it rows, and whether the voyage is
/// live.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JourneyHand {
    pub held: Vec<String>,
    pub edges: Vec<String>,
    pub row: bool,
    pub live: bool,
}

/// Whether the master holds the helm: a chartered boat on a live voyage.
pub fn masters_helm(charter: Option<&CharterTo>, journey: &JourneyHand) -> bool {
    charter.is_some() && journey.live
}

/// The input as the helm reads it. With the master at the helm a key is held as the journey holds it, a press passes
/// only for the passenger's keys (and the journey's own presses), and the sticks and the autorun are the journey's.
pub struct PassengerInput<'a> {
    pub master: bool,
    pub journey: &'a JourneyHand,
}

impl PassengerInput<'_> {
    pub fn has(&self, action: &str, own: bool) -> bool {
        if self.master {
            self.journey.held.iter().any(|a| a == action)
        } else {
            own
        }
    }
    pub fn started(&self, action: &str, own: bool) -> bool {
        let edge = self.journey.edges.iter().any(|a| a == action);
        if self.master && !PASSENGER_KEYS.contains(&action) {
            edge
        } else {
            own || edge
        }
    }
    pub fn axis(&self, own: f64) -> f64 {
        if self.master {
            0.0
        } else {
            own
        }
    }
    /// The autorun: the journey's rowing while the master sails (the player's own toggle is let go).
    pub fn autorun(&self, own: &mut bool) -> bool {
        if !self.master {
            return *own;
        }
        *own = false;
        self.journey.row
    }
}

/// The helm's time dial as the helm reports it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dial {
    pub time_dial: f64,
    pub time_scale: f64,
    pub time_scale_index: i32,
    pub time_scale_max: i32,
}

/// The passenger's helm card: her hull, her passage (ship, port), her load and the dial.
#[derive(Debug, Clone, PartialEq)]
pub struct PassengerCard {
    pub hull: i64,
    pub ship: Option<String>,
    pub port: String,
    pub heavy: bool,
    pub dial: Option<Dial>,
}

/// The card shown while the master holds the helm, or None.
pub fn passenger_card(
    hull: i64,
    ship: Option<&str>,
    charter: Option<&CharterTo>,
    journey: &JourneyHand,
    helm: Option<(bool, Dial)>,
) -> Option<PassengerCard> {
    let c = charter.filter(|_| journey.live)?;
    Some(PassengerCard {
        hull,
        ship: ship.map(str::to_string),
        port: c.name.clone(),
        heavy: helm.is_some_and(|(h, _)| h),
        dial: helm.map(|(_, d)| d),
    })
}
