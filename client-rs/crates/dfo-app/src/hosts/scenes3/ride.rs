//! The view's riding state: the transport the player is on (src/player/motor.js `transportMode`, which
//! src/player/mountRig.js `setMode` sets from the transport window). The mode is the client's own in the JS too: the
//! save keeps it (`pose.transport`) and the pose's `rd` shows it to the peers; the server holds none.
//!
//! The saddle panel and the dragon's view read it here. The motor's ride math (`PlayerMotor::set_transport_mode`) is
//! not fed from here: the motors live in the online and walk hosts.
//!
//! Online, the view carries the mode (`WorldView::transport`, set by the driver's mount toggle): `Ride::follow`
//! takes it on its change. Offline, the transport window's ask calls `pick` from the client.

use dfo_motor::ride::TransportMode;

#[derive(Debug, Default)]
pub struct Ride {
    pub mode: TransportMode,
    /// The view's mode word last seen, so a window pick holds until the view's word changes.
    seen: String,
}

impl Ride {
    /// The transport window's pick (mountRig.js `onMode`, then `setMode`): a ship opens the passage and keeps the
    /// mode; the dragon with none held is the foot (DRAGON5).
    pub fn pick(&mut self, word: &str, has_dragon: bool) {
        self.mode = match word {
            "Foot" => TransportMode::Foot,
            "Horse" => TransportMode::Horse,
            "Cart" => TransportMode::Cart,
            "Dragon" if has_dragon => TransportMode::Dragon,
            "Dragon" => TransportMode::Foot,
            _ => return,
        };
    }

    /// The view's mode (`WorldView::transport`) on its change; empty is on foot. The view's word names a dragon only
    /// when one is held, so it is taken as held.
    pub fn follow(&mut self, word: &str) {
        if word != self.seen {
            self.seen = word.to_owned();
            self.pick(if word.is_empty() { "Foot" } else { word }, true);
        }
    }

    /// src/systems/transport.js `dismountOnTransition`: a building or a dungeon puts the rider on foot.
    pub fn place(&mut self, outdoors: bool) {
        if !outdoors {
            self.mode = TransportMode::Foot;
        }
    }

    /// The mode's word (`TRANSPORT_MODES`), as the saddle panel reads it.
    pub fn word(&self) -> &'static str {
        match self.mode {
            TransportMode::Foot => "Foot",
            TransportMode::Horse => "Horse",
            TransportMode::Cart => "Cart",
            TransportMode::Ship => "Ship",
            TransportMode::Dragon => "Dragon",
        }
    }

    /// src/net/wire.js `POSE_RIDE`: the pose's `rd` (a ship is no ride).
    pub fn pose_ride(&self) -> u8 {
        match self.mode {
            TransportMode::Foot | TransportMode::Ship => 0,
            TransportMode::Horse => 1,
            TransportMode::Cart => 2,
            TransportMode::Dragon => 3,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_sets_the_mode_and_a_door_puts_the_rider_on_foot() {
        let mut r = Ride::default();
        assert_eq!((r.word(), r.pose_ride()), ("Foot", 0));
        r.pick("Horse", false);
        assert_eq!((r.word(), r.pose_ride()), ("Horse", 1));
        r.pick("Ship", false);
        assert_eq!(r.word(), "Horse", "a ship is the passage, not a mode");
        r.pick("Cart", false);
        assert_eq!(r.pose_ride(), 2);
        r.place(true);
        assert_eq!(r.word(), "Cart");
        r.place(false);
        assert_eq!(r.word(), "Foot");
        r.pick("Dragon", false);
        assert_eq!(r.word(), "Foot", "no dragon held, none ridden");
        r.follow("Horse");
        r.pick("Cart", false);
        r.follow("Horse");
        assert_eq!(r.word(), "Cart", "the view's word unchanged holds the window's pick");
        r.follow("");
        assert_eq!(r.word(), "Foot");
        r.pick("Dragon", true);
        assert_eq!((r.word(), r.pose_ride()), ("Dragon", 3));
    }
}
