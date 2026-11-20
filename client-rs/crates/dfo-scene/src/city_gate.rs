//! Port of src/world/city/cityGate.js (Daggerfall Unity's DaggerfallCityGate): a standalone town gate, open by day
//! and closed at night, swapped between its two models. With the shared clock on (online) a gate stands open.

/// `CITY_GATE_OPEN_MODEL_ID` (src/world/rmbLayout.js).
pub const CITY_GATE_OPEN_MODEL_ID: u32 = 446;
/// `CITY_GATE_CLOSED_MODEL_ID` (src/world/rmbLayout.js).
pub const CITY_GATE_CLOSED_MODEL_ID: u32 = 447;

/// `makeCityGate`'s record: placed open, wearing the model it was placed with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CityGate {
    pub is_open: bool,
    pub model_id: u32,
}

impl CityGate {
    /// `makeCityGate`.
    pub fn new(placed_model_id: u32) -> Self {
        CityGate { is_open: true, model_id: placed_model_id }
    }

    /// `updateCityGate`: open or close for `night`; `online` is the shared clock's switch (`sharedClockOn`). Answers
    /// whether the model changed, so the host rebuilds the placement.
    pub fn update(&mut self, night: bool, online: bool) -> bool {
        if online {
            if self.is_open && self.model_id == CITY_GATE_OPEN_MODEL_ID {
                return false;
            }
            *self = CityGate { is_open: true, model_id: CITY_GATE_OPEN_MODEL_ID };
            return true;
        }
        if night != self.is_open {
            return false;
        }
        self.is_open = !self.is_open;
        self.model_id = if self.is_open { CITY_GATE_OPEN_MODEL_ID } else { CITY_GATE_CLOSED_MODEL_ID };
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closes_at_night_and_opens_by_day() {
        let mut g = CityGate::new(446);
        assert!(g.update(true, false));
        assert_eq!(g, CityGate { is_open: false, model_id: 447 });
        assert!(!g.update(true, false));
        assert!(g.update(false, false));
        assert_eq!(g, CityGate { is_open: true, model_id: 446 });
        assert!(!g.update(false, false));
    }

    #[test]
    fn online_stands_open() {
        let mut g = CityGate::new(446);
        assert!(g.update(true, false));
        assert!(g.update(true, true));
        assert_eq!(g, CityGate { is_open: true, model_id: 446 });
        assert!(!g.update(true, true));
        // A gate placed with the closed model is flagged open but wears 447 until its first update.
        let mut h = CityGate::new(447);
        assert!(h.update(false, true));
        assert_eq!(h.model_id, 446);
    }
}
