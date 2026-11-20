//! `src/systems/frontWords.js` frontCardLine: the travel map card's line for a place in a front province. The timers'
//! rows and the day clock are dfo-events `board::timers`. The words are the JS's English defaults.

use dfo_events::board::timers::{front_day_at, front_day_start_ms};
use dfo_events::gate::clock::{front_stands, FRONT_PROVINCES};
use dfo_events::super_dungeon::front::front_next_day;

/// `frontCardLine(now, lane, whenText)`: its turn now, or when it comes (`when_text` a relay instant to words); None
/// outside the fronts.
pub fn front_card_line(now: f64, lane: f64, when_text: &dyn Fn(f64) -> String) -> Option<String> {
    if !now.is_finite() || !FRONT_PROVINCES.iter().any(|p| *p as f64 == lane) {
        return None;
    }
    let day = front_day_at(now);
    if front_stands(day, lane) {
        return Some("Gates, raids, stars and Abyss Dungeons start here now".into());
    }
    let when = when_text(front_day_start_ms(front_next_day(day, lane)));
    Some(format!("Gates, raids, stars and Abyss Dungeons start here from {when}"))
}
