//! The Overworld's forecast line (src/scenes/overworldForecastHost.js `createOverworldForecast`): the weather here
//! for the next hours, read again every FORECAST_EVERY_MS of real time, the pace being made measured while something
//! drives, and a place's own card kept a minute of the weather's clock. The words and the pace are dfo-travel
//! `ow_forecast`; the weather map's reads are dfo-travel `weather_map::WeatherMap::forecast_at`, which the caller hands
//! in as `forecast_at` (the map is the world's).
//!
//! Seam: the way-ahead pass (routeForecast over the journey's line, a few places a frame) waits for the Travel Options
//! journey's route in the app; until then a driven trip says here's hours too.

use std::collections::VecDeque;

use dfo_travel::ow_forecast::{here_line, PaceMeter, HERE_HOURS, PACE_TAU_S};
use dfo_travel::weather_map::Forecast;

/// overworldForecastHost.js FORECAST_EVERY_MS and FORECAST_CARDS_MAX.
pub const FORECAST_EVERY_MS: f64 = 2000.0;
pub const FORECAST_CARDS_MAX: usize = 64;

/// The weather map's forecast at field (x, z) and the weather's minute, None where the map is off.
pub type ForecastAt<'a> = &'a dyn Fn(f64, f64, f64) -> Option<Forecast>;

pub struct ForecastHost {
    pub pace: PaceMeter,
    kept: Option<(f64, String)>,
    cards: VecDeque<(String, i64, String)>,
}

impl Default for ForecastHost {
    fn default() -> Self {
        ForecastHost { pace: PaceMeter::new(PACE_TAU_S), kept: None, cards: VecDeque::new() }
    }
}

impl ForecastHost {
    /// `line(nowMs)`: `field` the traveller's field point, `minute` the weather's minute, `driving` whether a journey
    /// or a mount moves them.
    pub fn line(
        &mut self,
        now_ms: f64,
        field: [f64; 2],
        minute: f64,
        driving: bool,
        forecast_at: ForecastAt,
    ) -> String {
        if driving {
            self.pace.step(now_ms / 1000.0, field[0], field[1], minute);
        } else {
            self.pace.reset();
        }
        if self.kept.as_ref().is_none_or(|(at, _)| now_ms - at >= FORECAST_EVERY_MS) {
            let line = forecast_at(field[0], field[1], minute).map(|f| here_line(&f, HERE_HOURS)).unwrap_or_default();
            self.kept = Some((now_ms, line));
        }
        self.kept.as_ref().map(|k| k.1.clone()).unwrap_or_default()
    }

    /// `placeLine(n)`: a place's own next hours, kept a minute of the weather's clock.
    pub fn place_line(&mut self, at: [f64; 2], minute: f64, forecast_at: ForecastAt) -> String {
        let (key, m) = (format!("{},{}", at[0].round(), at[1].round()), minute.floor() as i64);
        if let Some(c) = self.cards.iter().find(|c| c.0 == key && c.1 == m) {
            return c.2.clone();
        }
        let line = forecast_at(at[0], at[1], minute).map(|f| here_line(&f, HERE_HOURS)).unwrap_or_default();
        self.cards.retain(|c| c.0 != key);
        if self.cards.len() >= FORECAST_CARDS_MAX {
            self.cards.pop_front();
        }
        self.cards.push_back((key, m, line.clone()));
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn the_line_is_read_every_two_seconds_and_a_card_once_a_minute() {
        let reads = Cell::new(0);
        let at = |_: f64, _: f64, _: f64| {
            reads.set(reads.get() + 1);
            None
        };
        let mut h = ForecastHost::default();
        h.line(0.0, [0.0, 0.0], 60.0, false, &at);
        h.line(1000.0, [0.0, 0.0], 60.0, false, &at);
        assert_eq!(reads.get(), 1);
        h.line(2000.0, [0.0, 0.0], 60.0, false, &at);
        assert_eq!(reads.get(), 2);
        h.place_line([10.2, 3.0], 60.4, &at);
        h.place_line([10.0, 3.0], 60.9, &at);
        assert_eq!(reads.get(), 3, "the same place in the same minute");
    }
}
