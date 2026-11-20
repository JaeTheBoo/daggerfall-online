//! src/scenes/travelView.js's rules the overworld shows: a wheel's zoom notches, the ship passage's rows, the trip's line, the
//! walk's time rate and a route dot's size class.

use crate::js::{jsmath, number_to_string};

/// `TV_WHEEL_PX` / `TV_WHEEL_MAX`: a notch's pixels, and the most notches one wheel event turns.
pub const TV_WHEEL_PX: f64 = 100.0;
pub const TV_WHEEL_MAX: f64 = 3.0;

/// `wheelNotches`: a wheel event (`delta_y`, `delta_mode` 0 pixels, 1 lines, 2 pages) as zoom notches.
pub fn wheel_notches(delta_y: f64, delta_mode: f64, page_height: f64) -> f64 {
    let d = if delta_y.is_nan() { 0.0 } else { delta_y };
    let page = if page_height == 0.0 || page_height.is_nan() { 800.0 } else { page_height };
    let px = if delta_mode == 1.0 {
        d * 16.0
    } else if delta_mode == 2.0 {
        d * page
    } else {
        d
    };
    jsmath::max(-TV_WHEEL_MAX, jsmath::min(TV_WHEEL_MAX, -px / TV_WHEEL_PX))
}

/// `shipPassageRows`: the passage box's rows - the question, the fare's row, the voyage's days (`own` on the traveller's
/// clock) and the unwell warning.
pub fn ship_passage_rows(name: &str, fare_row: &str, days: f64, unwell: bool, own: bool) -> Vec<String> {
    let to = if name.is_empty() { "there" } else { name };
    let mut rows = vec![format!("There is no way to {to} by land. Sail there by ship?"), fare_row.to_string()];
    if days > 0.0 {
        let unit = if days == 1.0 { "day" } else { "days" };
        let mine = if own { " of your time" } else { "" };
        rows.push(format!("The voyage takes {} {unit}{mine}.", number_to_string(days)));
    }
    if unwell {
        rows.push("You are diseased or poisoned.".into());
    }
    rows
}

/// `travelTripLine`: the trip's line - to a marked spot, by sea, by the road (half or more of it on road) or across
/// country.
pub fn travel_trip_line(name: &str, share: f64, spot: bool, sea: bool) -> String {
    match (spot, sea) {
        (true, true) => "To the marked spot, by sea".into(),
        (true, false) => "To the marked spot".into(),
        (false, true) => format!("To {name}, by sea"),
        _ if share >= 0.5 => format!("To {name}, by the road"),
        _ => format!("To {name}, across country"),
    }
}

/// The overworld's state as `travelWalkRate` reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WalkState {
    pub view_up: bool,
    pub journey: bool,
    pub moving: bool,
    pub on_foot: bool,
    pub paused: bool,
    pub travels: bool,
    pub on_road: bool,
}

/// `travelWalkRate`: the clock's rate while the keys walk the overworld (`rate_of` the travel pace's rate on its
/// ground, src/systems/timeScale.js travelRateOf), 0 when they do not.
pub fn travel_walk_rate(s: WalkState, rate_of: impl Fn(bool) -> f64) -> f64 {
    if !s.view_up || s.journey || !s.moving || !s.on_foot || s.paused || !s.travels {
        return 0.0;
    }
    rate_of(s.on_road)
}

/// `ROUTE_DOT_SIZES`: the route dots' size classes.
pub const ROUTE_DOT_SIZES: [f64; 6] = [1.0, 0.85, 0.72, 0.6, 0.5, 0.42];

/// `routeDotClass`: the size class nearest `r` (a dot's ground scale over the feet's).
pub fn route_dot_class(r: f64) -> usize {
    let mut best = 0;
    for (i, size) in ROUTE_DOT_SIZES.iter().enumerate().skip(1) {
        if (size - r).abs() < (ROUTE_DOT_SIZES[best] - r).abs() {
            best = i;
        }
    }
    best
}
