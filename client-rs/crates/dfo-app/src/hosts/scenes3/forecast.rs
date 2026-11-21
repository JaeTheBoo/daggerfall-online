//! The Overworld's forecast line (src/scenes/overworldForecastHost.js `createOverworldForecast`): the weather here
//! for the next hours, read again every FORECAST_EVERY_MS of real time, the pace being made measured while something
//! drives, and a place's own card kept a minute of the weather's clock. The words and the pace are dfo-travel
//! `ow_forecast`; the weather map's reads are dfo-travel `weather_map::WeatherMap::forecast_at`, which the caller hands
//! in as `forecast_at` (the map is the world's).
//!
//! The way-ahead pass (routeForecast over the journey's line, a few places a frame) is dfo-rulesl `route_ahead`
//! (`way_ahead`, `stretch_mpm`, `ForecastPass`); the journey it reads comes in as a [`Journey`], None while none drives.

use std::collections::VecDeque;

use dfo_rulesl::route_ahead::{stretch_mpm, way_ahead, ForecastPass, Pace};
use dfo_travel::ow_forecast::{
    here_line, route_line, samples_along, way_minute_at, PaceMeter, HERE_HOURS, PACE_TAU_S, ROUTE_AHEAD_M,
    ROUTE_SAMPLES_MAX, ROUTE_STEP_M,
};
use dfo_travel::route::WayOf;
use dfo_travel::weather_map::Forecast;

/// overworldForecastHost.js FORECAST_EVERY_MS and FORECAST_CARDS_MAX.
pub const FORECAST_EVERY_MS: f64 = 2000.0;
pub const FORECAST_CARDS_MAX: usize = 64;

/// The weather map's forecast at field (x, z) and the weather's minute, None where the map is off.
pub type ForecastAt<'a> = &'a dyn Fn(f64, f64, f64) -> Option<Forecast>;
/// `wordAt`: the weather's word at field (x, z) and minute.
pub type WordAt<'a> = &'a dyn Fn(f64, f64, f64) -> String;

/// The Travel Options journey the pass reads: its plan, the way still to walk (`way_still_to_walk`, its points in
/// field metres), each stretch's pace, the pace now, the clock and the journey's end's name.
pub struct Journey<'a> {
    pub plan: u64,
    pub way: Option<(Vec<[f64; 2]>, Vec<WayOf>)>,
    pub pace_of: &'a dyn Fn(&WayOf) -> Option<Pace>,
    pub now: Pace,
    /// Online, where the shared clock does not run with the journey, and the clock's rate now.
    pub shared: bool,
    pub rate_now: f64,
    pub dest: Option<String>,
}

/// A pass begun: its plan, the way's points and minutes a metre, and where it ends.
struct Pass {
    plan: u64,
    pass: ForecastPass,
    points: Vec<(f64, f64)>,
    mpm: Vec<f64>,
    dest: Option<String>,
}

pub struct ForecastHost {
    pub pace: PaceMeter,
    pass: Option<Pass>,
    kept_at: f64,
    kept: String,
    kept_plan: Option<u64>,
    kept_route: bool,
    cards: VecDeque<(String, i64, String)>,
}

impl Default for ForecastHost {
    fn default() -> Self {
        ForecastHost {
            pace: PaceMeter::new(PACE_TAU_S),
            pass: None,
            kept_at: f64::NEG_INFINITY,
            kept: String::new(),
            kept_plan: None,
            kept_route: false,
            cards: VecDeque::new(),
        }
    }
}

impl ForecastHost {
    /// `begin`: a pass over the way ahead, None where the way cannot be read (no way, no pace measured yet).
    fn begin(&self, j: &Journey, minute: f64, field: [f64; 2], word_at: WordAt) -> Option<Pass> {
        let w = way_ahead(j.way.clone(), j.pace_of, j.now.sea)?;
        let mpm_now = self.pace.minutes_for(1.0)?;
        if w.points.len() < 2 {
            return None;
        }
        let mpm = stretch_mpm(mpm_now, j.now, &w.paces, j.shared, j.rate_now);
        let points: Vec<(f64, f64)> = w.points.iter().map(|p| (p[0], p[1])).collect();
        let samples = samples_along(&points, ROUTE_STEP_M, ROUTE_AHEAD_M, ROUTE_SAMPLES_MAX, w.whole);
        if samples.is_empty() {
            return None;
        }
        let now_word = word_at(field[0], field[1], minute);
        Some(Pass {
            plan: j.plan,
            pass: ForecastPass::new(samples, minute, now_word),
            points,
            mpm,
            dest: j.dest.clone(),
        })
    }

    /// `line(nowMs)`: `field` the traveller's field point, `minute` the weather's minute, `driving` whether a journey
    /// or a mount moves them, `journey` the Travel Options trip (None while none is live).
    #[allow(clippy::too_many_arguments)] // the host's reads, as the JS's deps hand them
    pub fn line(
        &mut self,
        now_ms: f64,
        field: [f64; 2],
        minute: f64,
        driving: bool,
        forecast_at: ForecastAt,
        journey: Option<&Journey>,
        word_at: WordAt,
    ) -> String {
        if driving {
            self.pace.step(now_ms / 1000.0, field[0], field[1], minute);
        } else {
            self.pace.reset();
            self.pass = None;
        }
        let plan = journey.map(|j| j.plan);
        if self.pass.as_ref().is_some_and(|p| Some(p.plan) != plan) {
            self.pass = None;
        }
        if self.pass.is_none()
            && (now_ms - self.kept_at >= FORECAST_EVERY_MS || self.kept_plan != plan || (!driving && self.kept_route))
        {
            let changed = self.kept_plan != plan;
            self.pass = if driving { journey.and_then(|j| self.begin(j, minute, field, word_at)) } else { None };
            if self.pass.is_none() || changed {
                self.kept_at = now_ms;
                self.kept =
                    forecast_at(field[0], field[1], minute).map(|f| here_line(&f, HERE_HOURS)).unwrap_or_default();
                self.kept_plan = plan;
                self.kept_route = false;
            }
        }
        if let Some(p) = self.pass.as_mut() {
            let (points, mpm, now) = (&p.points, &p.mpm, p.pass.now);
            let minute_at = |d: f64| now + way_minute_at(points, mpm, d);
            if let Some(f) = p.pass.frame(&minute_at, word_at) {
                self.kept_at = now_ms;
                self.kept = route_line(&f, p.dest.as_deref());
                self.kept_plan = Some(p.plan);
                self.kept_route = true;
                self.pass = None;
            }
        }
        self.kept.clone()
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
        let word = |_: f64, _: f64, _: f64| String::new();
        let mut h = ForecastHost::default();
        h.line(0.0, [0.0, 0.0], 60.0, false, &at, None, &word);
        h.line(1000.0, [0.0, 0.0], 60.0, false, &at, None, &word);
        assert_eq!(reads.get(), 1);
        h.line(2000.0, [0.0, 0.0], 60.0, false, &at, None, &word);
        assert_eq!(reads.get(), 2);
        h.place_line([10.2, 3.0], 60.4, &at);
        h.place_line([10.0, 3.0], 60.9, &at);
        assert_eq!(reads.get(), 3, "the same place in the same minute");
    }

    #[test]
    fn a_driven_journey_reads_the_way_ahead() {
        let at = |_: f64, _: f64, _: f64| None;
        let word = |x: f64, _: f64, _: f64| if x >= 2000.0 { "rain".to_string() } else { "sunny".to_string() };
        let pace = Pace { fwd: 10.0, rate: 1.0, sea: false };
        let pace_of = |_: &WayOf| Some(pace);
        let j = Journey {
            plan: 1,
            way: Some((vec![[0.0, 0.0], [8000.0, 0.0]], vec![WayOf::Street])),
            pace_of: &pace_of,
            now: pace,
            shared: false,
            rate_now: 1.0,
            dest: None,
        };
        let mut h = ForecastHost::default();
        let mut line = String::new();
        // ten metres and a minute a second, a frame each 100 ms
        for k in 0..200 {
            let t = f64::from(k) * 100.0;
            line = h.line(t, [t / 100.0, 0.0], t / 1000.0, true, &at, Some(&j), &word);
        }
        assert!(line.contains("ahead"), "{line}");
    }
}
