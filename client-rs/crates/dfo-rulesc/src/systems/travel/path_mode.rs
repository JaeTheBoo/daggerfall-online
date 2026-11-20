//! src/systems/travel/travelPathMode.js: the journey's path switch - 'roads' (follow the roads to a town) or 'free' (straight
//! across country) - kept on the device, and whether a ground click on a town is the town's journey.
//!
//! Already elsewhere: `pickNearPlaceMiddle`, `PLACE_MIDDLE_SHARE`, `PLACE_MIDDLE_MIN` (dfo-travel options). The host
//! keeps the store and its listeners (`onTravelPathMode`).
//!
//! Full paths of the JS this module ports: `src/systems/travel/travelPathMode.js`.

/// The two modes.
pub const TRAVEL_PATH_MODES: [&str; 2] = ["roads", "free"];
/// The mode with nothing stored.
pub const TRAVEL_PATH_DEFAULT: &str = "roads";
/// The device's key.
pub const TRAVEL_PATH_STORE_KEY: &str = "dfjs.overworld.pathMode";

/// `TRAVEL_PATH_TEXT`: the switch's words.
pub fn travel_path_text(key: &str) -> Option<&'static str> {
    Some(match key {
        "roads" => "Roads",
        "free" => "Free",
        "label" => "Path",
        "tipRoads" => "Follow roads to reach towns. Shift-click to walk to an exact spot.",
        "tipFree" => "Walk straight across country. Clicks near a town go to the exact spot.",
        "fellBack" => "There is no open way there, so you take the roads.",
        _ => return None,
    })
}

/// The mode, read once from the device's word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathMode(pub &'static str);

impl PathMode {
    /// `travelPathMode()`: the stored word when it is a mode, else roads.
    pub fn read(stored: Option<&str>) -> Self {
        PathMode(TRAVEL_PATH_MODES.into_iter().find(|m| Some(*m) == stored).unwrap_or(TRAVEL_PATH_DEFAULT))
    }

    /// `setTravelPathMode(next)`: an unknown word is refused. Answers the mode now and whether it changed (the word to
    /// store and tell).
    pub fn set(&mut self, next: &str) -> (&'static str, bool) {
        match TRAVEL_PATH_MODES.into_iter().find(|m| *m == next) {
            Some(m) if m != self.0 => {
                self.0 = m;
                (m, true)
            }
            _ => (self.0, false),
        }
    }

    /// `toggleTravelPathMode()`: the other mode.
    pub fn toggle(&mut self) -> (&'static str, bool) {
        let next = if self.0 == "roads" { "free" } else { "roads" };
        self.set(next)
    }
}

/// `travelPathUsesRoads(mode)`: a journey in this mode takes the roads.
pub fn travel_path_uses_roads(mode: &str) -> bool {
    mode != "free"
}

/// `pickTakesPlace({ hit, nearby, fine, mode })`: a click on a town is the town's journey only in roads mode, from
/// outside its neighbourhood, without the fine-move modifier.
pub fn pick_takes_place(hit: bool, nearby: bool, fine: bool, mode: &str) -> bool {
    hit && travel_path_uses_roads(mode) && !nearby && !fine
}

/// `fineMoveHeld(e)`: Shift or Alt held.
pub fn fine_move_held(shift: bool, alt: bool) -> bool {
    shift || alt
}
