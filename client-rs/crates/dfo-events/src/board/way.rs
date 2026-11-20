//! The way to an event and the board's own words (`src/systems/eventBoard.js` eventWay, EVENT_BOARD_TEXT,
//! EVENT_PARTY_TEXT), in the default locale's English.

use dfo_motor::jsmath::{atan2, hypot2};
use serde::Serialize;

use crate::js::{grouped, num_str, round};

/// A map pixel's side in metres (`net/gate/gateLaw.js` PIXEL_M).
pub const PIXEL_M: f64 = 819.2;

/// The eight ways, clockwise from north.
const DIRS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];

/// The way from the player's pixel to an event's: metres between the pixels' hearts, the compass word and the words.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Way {
    pub m: f64,
    pub dir: String,
    pub text: String,
}

/// `eventWay(from, to)`: `from` is the player's pixel (x east, y south), `to` the event's. None where either is not a
/// finite pair. Tenths under 10 km, whole kilometres past it, by the rounded value.
pub fn event_way(from: Option<(f64, f64)>, to: Option<(f64, f64)>) -> Option<Way> {
    let (fx, fy) = from?;
    let (tx, ty) = to?;
    if !(fx.is_finite() && fy.is_finite() && tx.is_finite() && ty.is_finite()) {
        return None;
    }
    let dx = (tx - fx) * PIXEL_M;
    let dy = (ty - fy) * PIXEL_M;
    let m = hypot2(dx, dy);
    if m < 1.0 {
        return Some(Way { m: 0.0, dir: String::new(), text: board_text::here().into() });
    }
    let deg = ((atan2(dx, -dy) * 180.0) / std::f64::consts::PI + 360.0) % 360.0;
    let dir = DIRS[(round(deg / 45.0) % 8.0) as usize];
    let tenths = round(m / 100.0) / 10.0;
    let km = if tenths < 10.0 { tenths } else { round(m / 1000.0) };
    Some(Way { m, dir: dir.into(), text: board_text::way(km, dir) })
}

/// `EVENT_PARTY_TEXT`: a raiding party's name, for the three the board knows.
pub fn party_text(kind: &str) -> Option<&'static str> {
    match kind {
        "orcs" => Some("Orcs"),
        "bandits" => Some("Bandits"),
        "knights" => Some("Knights"),
        _ => None,
    }
}

/// `EVENT_BOARD_TEXT`: the board's and the cards' own words.
pub mod board_text {
    use super::{grouped, num_str};

    pub fn title() -> &'static str {
        "World Events"
    }
    /// `{n, plural, one {1 more in Timers} other {# more in Timers}}`.
    pub fn more(n: f64) -> String {
        if n == 1.0 {
            "1 more in Timers".into()
        } else {
            format!("{} more in Timers", num_str(n))
        }
    }
    pub fn left(time: &str) -> String {
        format!("{time} left")
    }
    pub fn starts(time: &str) -> String {
        format!("in {time}")
    }
    pub fn soon() -> &'static str {
        "Starting soon"
    }
    pub fn begun() -> &'static str {
        "Under way"
    }
    pub fn here() -> &'static str {
        "Nearby"
    }
    /// `{km, number} km {dir}`: the number in English grouping.
    pub fn way(km: f64, dir: &str) -> String {
        let n = if km.is_finite() { grouped(km) } else { num_str(km) };
        format!("{n} km {dir}")
    }
    pub fn near(place: &str) -> String {
        format!("Near {place}")
    }
    pub fn off(place: &str) -> String {
        format!("Off {place}")
    }
    pub fn gate_opens() -> &'static str {
        "Dagon's Breach opens"
    }
    pub fn gate_open() -> &'static str {
        "Dagon's Breach is open"
    }
    pub fn gate_soon() -> &'static str {
        "Its omen burns in the sky"
    }
    pub fn gate_live() -> &'static str {
        "It seals when this runs out"
    }
    pub fn serpent_rises(boss: &str) -> String {
        format!("{boss} rises")
    }
    pub fn serpent_hunts(boss: &str) -> String {
        format!("{boss} hunts")
    }
    pub fn serpent_soon() -> &'static str {
        "The harbor bells are ringing"
    }
    pub fn serpent_live() -> &'static str {
        "It dives when this runs out"
    }
    pub fn super_stands(name: &str) -> String {
        format!("{name} stands")
    }
    pub fn super_live() -> &'static str {
        "It fades away unbeaten when this runs out"
    }
    pub fn raid(town: &str) -> String {
        format!("Raid on {town}")
    }
    pub fn raid_kind(kind: &str, town: &str) -> String {
        format!("{kind}: {town}")
    }
    pub fn raid_coming(party: &str) -> String {
        format!("{party} gather to attack")
    }
    pub fn raid_live(party: &str) -> String {
        format!("{party} attacking")
    }
    pub fn raid_count(n: f64, of: f64) -> String {
        format!("Raiders down: {} of {}", num_str(n), num_str(of))
    }
    pub fn alone(kind: &str, title: &str, clock: &str) -> String {
        format!("{kind}: {title}, {clock}")
    }
}
