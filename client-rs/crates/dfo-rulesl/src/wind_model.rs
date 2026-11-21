//! The wind as a state of its own (src/systems/wind/wind.js `createWindModel`, `frontFactor`, `gustEnvelope`): a day's
//! calm, a front that leads each weather change, and gusts shaped by the strength. Its `vector` is the sky row's wind
//! (src/scenes/shared.js sets `weatherRowNow.wind = windModel.vector()`) and its `gust` the sky's `gustAt`: the two
//! inputs `dfo_hosts::wind_drive::wind_drive` takes (`cloud_wind`, `gust_at`). The classic sky has no model: there the
//! drive takes `None` for both.

use dfo_js::to_uint32;
use dfo_motor::jsmath::{cos, floor, max, min, sin};
use dfo_travel::v8math::pow;
use dfo_travel::weather::SeededRng;
use std::f64::consts::PI;

/// How much wind a weather brings in with it, 0..1 (VIOLENCE).
pub fn violence(word: &str) -> Option<f64> {
    Some(match word {
        "sunny" => 0.1,
        "cloudy" => 0.25,
        "overcast" => 0.3,
        "fog" => 0.08,
        "rain" => 0.55,
        "snow" => 0.45,
        "thunder" => 1.0,
        "sandstorm" => 0.95,
        "ashfall" => 0.3,
        _ => return None,
    })
}

/// A front's shape in game minutes: the lead it rises over, a crossing's short lead, the hold and the tail.
pub const FRONT_LEAD_MIN: f64 = 180.0;
pub const CROSS_LEAD_MIN: f64 = 6.0;
pub const FRONT_HOLD_MIN: f64 = 60.0;
pub const FRONT_TAIL_MIN: f64 = 120.0;
/// How long a new day's calm takes to arrive from yesterday's.
pub const CALM_BLEND_MIN: f64 = 180.0;
/// The row's units: the calm floor and the span to a full front.
pub const WIND_ROW_CALM: f64 = 0.0046;
pub const WIND_ROW_SPAN: f64 = 0.0262;
/// A day's calm roll and its breath over the day.
pub const CALM_MIN: f64 = 0.06;
pub const CALM_SPAN: f64 = 0.5;
pub const DRIFT_MEAN: f64 = 0.85;
pub const DRIFT_SWING: f64 = 0.15;
/// The fair day's strength and its row.
pub const FAIR_STRENGTH: f64 = (CALM_MIN + CALM_SPAN / 2.0) * DRIFT_MEAN;
pub const WIND_ROW_FAIR: f64 = WIND_ROW_CALM + FAIR_STRENGTH * WIND_ROW_SPAN;

/// `seededRng(seed)`: the seed folded to 32 bits as `seed >>> 0`.
fn rng(seed: f64) -> SeededRng {
    SeededRng::new(to_uint32(seed))
}

/// `frontFactor`: 0 before the lead, easing up to 1 at arrival, 1 through the hold, easing back to 0 over the tail.
pub fn front_factor(since_arrival: f64, lead: f64) -> f64 {
    if since_arrival < -lead {
        return 0.0;
    }
    if since_arrival < 0.0 {
        let u = (since_arrival + lead) / lead;
        return u * u * (3.0 - 2.0 * u);
    }
    if since_arrival < FRONT_HOLD_MIN {
        return 1.0;
    }
    let v = (since_arrival - FRONT_HOLD_MIN) / FRONT_TAIL_MIN;
    if v >= 1.0 {
        return 0.0;
    }
    let w = 1.0 - v;
    w * w * (3.0 - 2.0 * w)
}

/// `gustEnvelope`: the gust multiplier about 1 for a wind of `strength` at `tsec` seconds.
pub fn gust_envelope(strength: f64, tsec: f64) -> f64 {
    let s = max(0.0, min(1.0, strength));
    let slow = 0.2 * sin(tsec * (0.2 + 0.25 * s));
    let mid = 0.14 * sin(tsec * (0.7 + 0.9 * s) + 1.7);
    let sharp = (0.06 + 0.22 * s) * pow(max(0.0, sin(tsec * (1.6 + 2.4 * s) + 0.4)), 1.0 + 2.0 * s);
    0.72 + slow + mid + sharp
}

/// A front up: where the sky finishes turning, its lead, its strength and how far it turns the wind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Front {
    pub at: f64,
    pub lead: f64,
    pub strength: f64,
    pub turn: f64,
}

/// `createWindModel`'s state. `tick` once a frame; every read is over the state the last tick left.
#[derive(Clone, Debug, PartialEq)]
pub struct WindModel {
    pub seed: f64,
    pub day: Option<f64>,
    pub calm: f64,
    pub prev_calm: f64,
    pub heading: f64,
    pub last: Option<String>,
    pub front: Option<Front>,
    pub now_min: f64,
    pub jump_pending: bool,
    pub arrive_pending: bool,
    pub approach: f64,
}

impl Default for WindModel {
    fn default() -> Self {
        Self::new(7.0)
    }
}

impl WindModel {
    pub fn new(seed: f64) -> Self {
        WindModel {
            seed,
            day: None,
            calm: 0.2,
            prev_calm: 0.2,
            heading: 0.35,
            last: None,
            front: None,
            now_min: 0.0,
            jump_pending: false,
            arrive_pending: false,
            approach: 0.0,
        }
    }

    fn roll_day(&mut self, d: f64) {
        let mut r = rng(self.seed * 1000003.0 + d);
        self.prev_calm = if self.day.is_none() { CALM_MIN + r.next_f64() * CALM_SPAN } else { self.calm };
        self.day = Some(d);
        self.calm = CALM_MIN + r.next_f64() * CALM_SPAN;
        self.heading = r.next_f64() * PI * 2.0;
    }

    /// `tick(nowMinutes, weather, violenceWord, approachNow)`: `violence_word` None is the weather's own word.
    pub fn tick(&mut self, now_minutes: f64, weather: &str, violence_word: Option<&str>, approach_now: f64) {
        self.now_min = now_minutes;
        // `approachNow || 0`: NaN reads as 0
        let a = if approach_now.is_nan() { 0.0 } else { approach_now };
        self.approach = max(0.0, min(1.0, a));
        let d = floor(now_minutes / 1440.0);
        if self.day != Some(d) {
            self.roll_day(d);
        }
        if self.last.as_deref() != Some(weather) {
            if self.jump_pending {
                self.front = None;
            } else if self.last.is_some() {
                let mut r = rng(self.seed * 7919.0 + floor(now_minutes));
                let v = violence(violence_word.unwrap_or(weather)).or_else(|| violence(weather)).unwrap_or(0.2);
                let lead = if self.arrive_pending { CROSS_LEAD_MIN } else { FRONT_LEAD_MIN };
                let strength = v * (0.6 + r.next_f64() * 0.8);
                let turn = (r.next_f64() - 0.5) * PI * 0.8;
                self.front = Some(Front { at: now_minutes + lead, lead, strength, turn });
            }
            self.last = Some(weather.to_string());
        }
        self.jump_pending = false;
        self.arrive_pending = false;
        if self.front.is_some_and(|f| now_minutes - f.at > FRONT_HOLD_MIN + FRONT_TAIL_MIN) {
            self.front = None;
        }
    }

    /// `arrive()`: the next change of word is a crossing (a front on the short lead).
    pub fn arrive(&mut self) {
        self.arrive_pending = true;
    }

    /// `leadMinutes()`.
    pub fn lead_minutes(&self) -> f64 {
        self.front.map_or(FRONT_LEAD_MIN, |f| f.lead)
    }

    /// `jump()`: the player arrived, not the weather - any front dropped, the next change builds none.
    pub fn jump(&mut self) {
        self.front = None;
        self.jump_pending = true;
    }

    fn factor(&self) -> f64 {
        self.front.map_or(0.0, |f| front_factor(self.now_min - f.at, f.lead))
    }

    /// `strength()`: 0..1, the day's calm with the front (or the storms drawing near) on top.
    pub fn strength(&self) -> f64 {
        let drift = DRIFT_MEAN + DRIFT_SWING * sin((self.now_min / 1440.0) * PI * 4.0 + self.calm * 9.0);
        let into = self.now_min - floor(self.now_min / 1440.0) * 1440.0;
        let u = min(1.0, into / CALM_BLEND_MIN);
        let c = self.prev_calm + (self.calm - self.prev_calm) * u * u * (3.0 - 2.0 * u);
        let f = self.front.map_or(0.0, |fr| front_factor(self.now_min - fr.at, fr.lead) * fr.strength);
        min(1.0, c * drift + max(f, self.approach))
    }

    /// `frontProgress()`.
    pub fn front_progress(&self) -> f64 {
        self.factor()
    }

    /// `arrival()`: how far the incoming weather has arrived; 1 with no front up or past its arrival.
    pub fn arrival(&self) -> f64 {
        match self.front {
            Some(f) if self.now_min < f.at => front_factor(self.now_min - f.at, f.lead),
            _ => 1.0,
        }
    }

    /// `inLead()`.
    pub fn in_lead(&self) -> bool {
        self.front.is_some_and(|f| self.now_min < f.at)
    }

    /// `heading()`: the day's heading turned by the front.
    pub fn heading_now(&self) -> f64 {
        self.heading + self.front.map_or(0.0, |f| f.turn * self.factor())
    }

    /// `vector()`: the sky row's wind.
    pub fn vector(&self) -> [f64; 2] {
        let m = WIND_ROW_CALM + self.strength() * WIND_ROW_SPAN;
        let h = self.heading_now();
        [cos(h) * m, sin(h) * m]
    }

    /// `gust(tsec)`.
    pub fn gust(&self, tsec: f64) -> f64 {
        gust_envelope(self.strength(), tsec)
    }
}
