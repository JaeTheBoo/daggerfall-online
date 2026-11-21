//! The Hollow in the world, the side abyss.rs leaves (src/scenes/superDungeon/sdHost.js heard and sayOwed): the hub's
//! record of a Hollow heard at the hello and at every move, and the lines a move owes - found, fallen, faded - said
//! once the Hollow's place is known or SD_LINE_WAIT_MS has run. The records and lines are dfo-scenerules `SdHeard`'s.
//!
//! The hub's record comes through the online driver's social link (`heard`); the world scan that names the Hollow's
//! place (hollowOf) and the region's name are the world host's, not stood in this client yet, so a line waits its
//! SD_LINE_WAIT_MS and is said with the plain words.

use dfo_scenerules::scenes::super_dungeon::sd_host::{HollowRead, SdHeard};
use serde_json::Value;

/// The hub's word on the Hollows, and the lines still owed.
#[derive(Default)]
pub struct HubHost {
    heard: SdHeard,
}

impl HubHost {
    /// A record from the hub at `now` (ms).
    pub fn heard(&mut self, w: &Value, now: f64) {
        self.heard.heard(w, now);
    }

    /// The hub's last record of this lane's Hollow (sdHost.js `record()`), None while unheard.
    pub fn record(&self) -> Option<&Value> {
        self.heard.record()
    }

    /// The lines owed and due at `t`.
    pub fn frame(&mut self, t: f64) -> Vec<String> {
        // shortcut: no world scan answers hollowOf here, so every line waits SD_LINE_WAIT_MS and names no place;
        // feed the scan's answer once the world host stands the Hollows' lanes
        self.heard.say_owed(t, &mut |_| HollowRead::Pending, &|_| String::new(), "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_scenerules::scenes::super_dungeon::sd_host::SD_LINE_WAIT_MS;
    use serde_json::json;

    #[test]
    fn a_found_hollow_is_said_once_its_wait_has_run() {
        let mut h = HubHost::default();
        h.heard(&json!({ "s": 1, "ph": "dormant" }), 0.0);
        h.heard(&json!({ "s": 1, "ph": "found", "fb": "Someone" }), 10.0);
        assert!(h.frame(20.0).is_empty(), "its place not known yet");
        let lines = h.frame(10.0 + SD_LINE_WAIT_MS);
        assert!(!lines.is_empty(), "said with the plain words");
        assert!(h.frame(10.0 + SD_LINE_WAIT_MS + 1.0).is_empty(), "once");
    }
}
