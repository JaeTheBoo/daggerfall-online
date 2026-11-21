//! The sea ventures' asks (dfo-app hosts/combat/sea.rs, src/scenes/seaVenturesHost.js): each is a step the JS takes
//! on its own page, so each routes to [`UiRoute::Local`].

use super::args::Args;
use super::UiRoute;

/// The route for a sea ventures ask, or None when `screen` is not the sea's.
pub fn route(screen: &str, verb: &str, _a: &Args) -> Option<UiRoute> {
    let r = match (screen, verb) {
        // seaVenturesHost.js step: stormStrikeOf() rolled and handed to the naval host's stormStrike
        // (navalHost.js, seaEvents.js strikeShip), which harms my own ship on this page; nothing is sent.
        ("sea", "storm-strike") => UiRoute::Local("seaVenturesHost.js step: stormStrikeOf -> navalHost.js stormStrike"),
        // seaVenturesHost.js fleetEnded: the purse said on the page; the hub is told by tellHub (OnlineWorld
        // tell_fleet_down), not by this ask.
        ("sea", "fleet-ended") => UiRoute::Local("seaVenturesHost.js fleetEnded: the purse said, the hub told apart"),
        ("sea", _) => UiRoute::Refused,
        _ => return None,
    };
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_storm_strike_is_the_pages_own_step() {
        let v: Vec<String> = Vec::new();
        let a = Args::new(&v);
        assert!(matches!(route("sea", "storm-strike", &a), Some(UiRoute::Local(_))));
        assert!(matches!(route("sea", "fleet-ended", &a), Some(UiRoute::Local(_))));
        assert_eq!(route("sea", "nope", &a), Some(UiRoute::Refused));
        assert_eq!(route("bank", "storm-strike", &a), None);
    }
}
