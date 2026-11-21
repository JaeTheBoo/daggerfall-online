//! `src/systems/comeSailAway/csaLoadWind.js`: a loaded wind of all zeros outdoors is stale (the save held no wind), so
//! the boat rolls a fresh one.

/// Whether a loaded wind is stale (`windStaleOutdoors`): outdoors, three components, every one zero.
pub fn wind_stale_outdoors(inside: bool, wind: Option<&[f64]>) -> bool {
    !inside && wind.is_some_and(|w| w.len() == 3 && w.iter().all(|c| *c == 0.0))
}
