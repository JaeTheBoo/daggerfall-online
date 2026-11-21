//! The Overworld's route forecast pass (src/scenes/overworldForecastHost.js createOverworldForecast): the way still to
//! walk cut where the traveller would leave the ground they stand on (`wayAhead`), each stretch's game minutes a metre
//! (`begin`), the pass that reads a few of the way's places a frame until the first change that matters (`line`), and a
//! place's change found to the minute (`changeAt`).
//!
//! The law under it is dfo-travel's: `route::way_still_to_walk`, and `ow_forecast` (`samples_along`, `way_minute_at`,
//! `route_forecast`, `route_line`, `here_line`, `PaceMeter`). The weather read at a place and minute (`weatherAt`'s word)
//! is the caller's `word_at`; when the pass begins and what the line keeps between passes is the host's frame.

use dfo_travel::ow_forecast::{notable, route_forecast, RouteForecast, RouteSample};
use dfo_travel::route::WayOf;

/// How many of the way's places a frame reads.
pub const FORECAST_SLICE: usize = 4;
/// How often a new pass over the way is begun, real ms.
pub const FORECAST_EVERY_MS: f64 = 2000.0;

/// A stretch's pace (Travel Options' `wayPace`): metres forward a second, the clock's rate, whether it is at sea.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    pub fwd: f64,
    pub rate: f64,
    pub sea: bool,
}

/// The way ahead the forecast reads.
#[derive(Clone, Debug, PartialEq)]
pub struct WayAhead {
    pub points: Vec<[f64; 2]>,
    pub paces: Vec<Pace>,
    /// The way runs to the journey's end.
    pub whole: bool,
}

/// `wayAhead`: `way` is `way_still_to_walk`'s (points, of); cut at the first stretch with no pace or another ground.
pub fn way_ahead(
    way: Option<(Vec<[f64; 2]>, Vec<WayOf>)>,
    pace_of: impl Fn(&WayOf) -> Option<Pace>,
    sea: bool,
) -> Option<WayAhead> {
    let (pts, of) = way?;
    let mut points = vec![pts[0]];
    let mut paces = Vec::new();
    let mut whole = true;
    for (i, o) in of.iter().enumerate() {
        match pace_of(o) {
            Some(p) if p.sea == sea => {
                points.push(pts[i + 1]);
                paces.push(p);
            }
            _ => {
                whole = false;
                break;
            }
        }
    }
    Some(WayAhead { points, paces, whole })
}

/// `begin`'s minutes a metre for each stretch: the pace measured now (`mpm_now`, at `now`'s pace) carried to each
/// stretch's pace; online (`shared`) each pace at its clock's rate.
pub fn stretch_mpm(mpm_now: f64, now: Pace, paces: &[Pace], shared: bool, rate_now: f64) -> Vec<f64> {
    let p_now = now.fwd * if shared { rate_now } else { 1.0 };
    paces.iter().map(|p| (mpm_now * p_now) / (p.fwd * if shared { p.rate } else { 1.0 })).collect()
}

/// `changeAt(from, to, word, read)`: the first whole minute in (from, to] whose word is no longer `word`, bisected.
pub fn change_at(from: f64, to: f64, word: &str, read: impl Fn(f64) -> String) -> f64 {
    let (mut lo, mut hi) = (from, to);
    while hi - lo > 1.0 {
        let m = ((lo + hi) / 2.0).floor();
        if read(m) == word {
            lo = m;
        } else {
            hi = m;
        }
    }
    hi
}

/// A pass over the way ahead: its places, the minute it began, the word here then, and how far it has read.
#[derive(Clone, Debug, PartialEq)]
pub struct ForecastPass {
    pub samples: Vec<RouteSample>,
    pub now: f64,
    pub now_word: String,
    pub i: usize,
    pub met: bool,
}

impl ForecastPass {
    pub fn new(samples: Vec<RouteSample>, now: f64, now_word: String) -> Self {
        ForecastPass { samples, now, now_word, i: 0, met: false }
    }

    /// One frame's read: up to FORECAST_SLICE places, each at the minute the traveller reaches it, stopping at the
    /// first that changes what matters. The verdict once met or read through (the host then says `route_line` of it and
    /// drops the pass), else None.
    pub fn frame(
        &mut self,
        minute_at: &dyn Fn(f64) -> f64,
        word_at: &dyn Fn(f64, f64, f64) -> String,
    ) -> Option<RouteForecast> {
        let mut k = 0;
        while k < FORECAST_SLICE && self.i < self.samples.len() && !self.met {
            let s = &mut self.samples[self.i];
            let w = word_at(s.x, s.z, minute_at(s.d));
            self.met = w != self.now_word && (notable(&w) || notable(&self.now_word));
            s.w = Some(w);
            k += 1;
            self.i += 1;
        }
        if !self.met && self.i < self.samples.len() {
            return None;
        }
        Some(route_forecast(&self.samples[..self.i], &self.now_word, self.now, minute_at, word_at))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(d: f64) -> RouteSample {
        RouteSample { x: d, z: 0.0, d, end: false, w: None }
    }

    #[test]
    fn the_pass_stops_at_the_first_change_that_matters() {
        let mut p = ForecastPass::new((1..=10).map(|k| sample(k as f64 * 400.0)).collect(), 100.0, "sunny".into());
        let word = |x: f64, _: f64, _: f64| if x >= 2400.0 { "rain".to_string() } else { "cloudy".to_string() };
        let at = |d: f64| 100.0 + d / 10.0;
        assert_eq!(p.frame(&at, &word), None);
        let f = p.frame(&at, &word).unwrap();
        assert_eq!((f.kind, f.word.as_str(), f.d, f.min), ("ahead", "rain", 2400.0, 240.0));
        assert_eq!(p.i, 6);
    }

    #[test]
    fn change_at_bisects_to_the_minute() {
        assert_eq!(change_at(0.0, 15.0, "sunny", |m| if m >= 7.0 { "rain".into() } else { "sunny".into() }), 7.0);
        assert_eq!(
            stretch_mpm(
                2.0,
                Pace { fwd: 10.0, rate: 1.0, sea: false },
                &[Pace { fwd: 5.0, rate: 2.0, sea: false }],
                true,
                4.0
            ),
            vec![8.0]
        );
    }
}
