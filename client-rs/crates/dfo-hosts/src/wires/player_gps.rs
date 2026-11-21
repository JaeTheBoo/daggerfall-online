//! Port of src/world/playerGps.js: Daggerfall Unity's PlayerGPS events for mod handlers. Each reading of the
//! player's climate index and whether they stand in a location's (widened) rect raises the events its edges are, in
//! PlayerGPS.Update's order; a load or a fast travel resets the rect flag (PlayerGPS.ResetState).

/// An event raised to the listeners, with the climate index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpsEvent {
    ClimateIndexChanged(i64),
    EnterLocationRect(i64),
    ExitLocationRect(i64),
}

/// The trackers where PlayerGPS.Start leaves them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerGps {
    climate: i64,
    in_rect: bool,
}

impl PlayerGps {
    /// `readPlayerGps({ climateIndex, inLocationRect })`: a field the reading lacks raises nothing.
    pub fn read(&mut self, climate_index: Option<i64>, in_location_rect: Option<bool>) -> Vec<GpsEvent> {
        let mut out = Vec::new();
        if let Some(c) = climate_index.filter(|c| *c != self.climate) {
            self.climate = c;
            out.push(GpsEvent::ClimateIndexChanged(c));
        }
        if let Some(r) = in_location_rect.filter(|r| *r != self.in_rect) {
            self.in_rect = r;
            out.push(if r {
                GpsEvent::EnterLocationRect(self.climate)
            } else {
                GpsEvent::ExitLocationRect(self.climate)
            });
        }
        out
    }

    /// `resetPlayerGpsState(jump)`: a load's start and a fast travel's end drop the rect flag, raising nothing; the
    /// climate tracker stays. Any other jump (a Recall, a guild's teleport, a respawn) keeps it.
    pub fn reset_on(&mut self, jump: &str) {
        if jump == "load" || jump == "travel" {
            self.in_rect = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_raise_events_and_a_load_re_enters() {
        let mut g = PlayerGps::default();
        assert_eq!(g.read(Some(0), Some(false)), vec![]);
        assert_eq!(g.read(Some(3), Some(true)), vec![GpsEvent::ClimateIndexChanged(3), GpsEvent::EnterLocationRect(3)]);
        assert_eq!(g.read(None, Some(true)), vec![]);
        g.reset_on("recall");
        assert_eq!(g.read(None, Some(true)), vec![]);
        g.reset_on("load");
        assert_eq!(g.read(None, Some(true)), vec![GpsEvent::EnterLocationRect(3)]);
        assert_eq!(g.read(None, Some(false)), vec![GpsEvent::ExitLocationRect(3)]);
    }
}
