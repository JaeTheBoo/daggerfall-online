//! src/systems/travel/travelMapState.js: the travel map's filters, its popup's three choices and the middle-click mark, and their
//! save envelope (DaggerfallTravelMapWindow GetTravelMapSaveData / SetTravelMapFromSaveData). Module state becomes
//! [`TravelMapState`].
//!
//! Full paths of the JS this module ports (in part): `src/systems/travel/travelMapState.js`.

use serde_json::{json, Value};

use crate::js::truthy;

/// The map's filters: each true hides that kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapFilters {
    pub dungeons: bool,
    pub temples: bool,
    pub homes: bool,
    pub towns: bool,
    pub roads: bool,
    pub tracks: bool,
    pub rivers: bool,
    pub streams: bool,
    pub witnessed: bool,
}

/// The popup's three choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PopUp {
    pub speed_cautious: bool,
    pub sleep_mode_inn: bool,
    pub travel_ship: bool,
}

impl Default for PopUp {
    /// A new popup's: Cautious, By ship, At inns.
    fn default() -> Self {
        PopUp { speed_cautious: true, sleep_mode_inn: true, travel_ship: true }
    }
}

/// The travel map's state between windows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TravelMapState {
    pub filters: MapFilters,
    pub pop_up: PopUp,
    /// The middle-click mark, -1 for none.
    pub marked_map_id: f64,
}

impl Default for TravelMapState {
    fn default() -> Self {
        TravelMapState { filters: MapFilters::default(), pop_up: PopUp::default(), marked_map_id: -1.0 }
    }
}

impl TravelMapState {
    /// `setTravelMapMarkedMapId(id)`: a finite id, else -1.
    pub fn set_marked_map_id(&mut self, id: Option<f64>) {
        self.marked_map_id = id.filter(|i| i.is_finite()).unwrap_or(-1.0);
    }

    /// `travelMapSaveData(live)`: the envelope; `live` the open popup's choices when one is up.
    pub fn save_data(&self, live: Option<PopUp>) -> Value {
        let f = self.filters;
        let p = live.unwrap_or(self.pop_up);
        json!({
            "filterDungeons": f.dungeons, "filterTemples": f.temples, "filterHomes": f.homes, "filterTowns": f.towns,
            "filterRoads": f.roads, "filterTracks": f.tracks, "filterRivers": f.rivers, "filterStreams": f.streams,
            "filterWitnessed": f.witnessed, "sleepInn": p.sleep_mode_inn, "speedCautious": p.speed_cautious,
            "travelShip": p.travel_ship,
        })
    }

    /// `restoreTravelMapSaveData(data)`: a missing envelope restores the struct's defaults; a filter is its field's
    /// truthiness, a popup choice its field unless null or missing. The popup's fields keep the save's own value (any
    /// JSON) as the JS does: `restore_pop_up` answers them raw.
    pub fn restore(&mut self, data: &Value) -> [Value; 3] {
        let b = |k: &str| truthy(data.get(k));
        self.filters = MapFilters {
            dungeons: b("filterDungeons"),
            temples: b("filterTemples"),
            homes: b("filterHomes"),
            towns: b("filterTowns"),
            roads: b("filterRoads"),
            tracks: b("filterTracks"),
            rivers: b("filterRivers"),
            streams: b("filterStreams"),
            witnessed: b("filterWitnessed"),
        };
        let raw = |k: &str| match data.get(k) {
            None | Some(Value::Null) => Value::Bool(true),
            Some(v) => v.clone(),
        };
        let (sc, si, ts) = (raw("speedCautious"), raw("sleepInn"), raw("travelShip"));
        self.pop_up = PopUp {
            speed_cautious: truthy(Some(&sc)),
            sleep_mode_inn: truthy(Some(&si)),
            travel_ship: truthy(Some(&ts)),
        };
        [sc, si, ts]
    }

    /// `setTravelMapPopUpState`: each choice's truthiness.
    pub fn set_pop_up(&mut self, speed_cautious: bool, sleep_mode_inn: bool, travel_ship: bool) {
        self.pop_up = PopUp { speed_cautious, sleep_mode_inn, travel_ship };
    }

    /// `resetTravelMapState()`: DFU's defaults.
    pub fn reset(&mut self) {
        *self = TravelMapState::default();
    }
}
