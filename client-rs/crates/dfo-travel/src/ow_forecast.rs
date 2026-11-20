//! The weather ahead on the overworld (src/systems/weather/owForecast.js): the way ahead sampled at the minute the
//! traveller reaches each place, the hours here, and the lines that say them (English: the text core's fallback).

// `!(a > b)` keeps the JS answer for NaN.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::js::{grouped, num_str, round};
use crate::v8math::{exp, hypot, max};
use crate::weather_map::{word_name, Forecast};

pub const ROUTE_STEP_M: f64 = 400.0;
pub const ROUTE_AHEAD_M: f64 = 40000.0;
pub const ROUTE_SAMPLES_MAX: usize = 101;
pub const HERE_HOURS: f64 = 6.0;
pub const HERE_STEP_MIN: f64 = 15.0;
pub const PACE_TAU_S: f64 = 3.0;
pub const PACE_MIN_MPS: f64 = 0.5;
pub const PACE_JUMP_MPS: f64 = 20000.0;
pub const PACE_GAP_S: f64 = 1.0;
pub const PACE_CLOCK_STEP_MIN: f64 = 2.0;

/// The words a traveller is told of, and how each is said after another.
pub fn forecast_word(w: &str) -> Option<&'static str> {
    Some(match w {
        "fog" => "Fog",
        "rain" => "Rain",
        "thunder" => "Thunderstorm",
        "snow" => "Snow",
        "sandstorm" => "Sandstorm",
        "ashfall" => "Ashfall",
        _ => return None,
    })
}
fn forecast_turn(w: &str) -> String {
    match w {
        "thunder" => "thunderstorm".into(),
        "fog" | "rain" | "snow" | "sandstorm" | "ashfall" => w.into(),
        _ => "undefined".into(),
    }
}
fn say(w: &str) -> String {
    forecast_word(w).map_or_else(|| w.to_string(), str::to_string)
}
pub fn notable(w: &str) -> bool {
    forecast_word(w).is_some()
}

/// Game minutes as a traveller says them.
pub fn eta_words(min: f64) -> String {
    if !(min > 0.0) {
        return "now".into();
    }
    if min < 57.5 {
        return format!("in {} min", num_str(max(5.0, round(min / 5.0) * 5.0)));
    }
    format!("in about {} h", num_str(round(min / 60.0)))
}
/// Field metres as a distance: tenths of a kilometre under ten, whole ones past (English figures).
pub fn km_words(m: f64) -> String {
    let tenths = m < 9950.0;
    let n = if tenths { round(m / 100.0) / 10.0 } else { round(m / 1000.0) };
    let text = if n.is_nan() {
        "NaN".to_string()
    } else if n.is_infinite() {
        if n > 0.0 { "∞" } else { "-∞" }.to_string()
    } else if tenths {
        let s = format!("{:.1}", n.abs());
        let (int, frac) = s.split_once('.').unwrap_or((&s, "0"));
        let int = grouped(int.parse::<f64>().unwrap_or(0.0));
        format!("{}{int}.{frac}", if n.is_sign_negative() { "-" } else { "" })
    } else {
        format!("{}{}", if n.is_sign_negative() && n == 0.0 { "-" } else { "" }, grouped(n))
    };
    format!("{text} km")
}

/// A place the way ahead is asked at: its point, its metres along, and whether it is the journey's end.
#[derive(Clone, Debug, PartialEq)]
pub struct RouteSample {
    pub x: f64,
    pub z: f64,
    pub d: f64,
    pub end: bool,
    pub w: Option<String>,
}
/// The places along a line of points the way ahead is asked at.
pub fn samples_along(points: &[(f64, f64)], step: f64, ahead: f64, most: usize, whole: bool) -> Vec<RouteSample> {
    let mut out = Vec::new();
    if points.len() < 2 {
        return out;
    }
    let (mut walked, mut next) = (0.0, step);
    let mut i = 1;
    while i < points.len() && out.len() < most {
        let ((ax, az), (bx, bz)) = (points[i - 1], points[i]);
        let len = hypot(bx - ax, bz - az);
        while next <= walked + len && next <= ahead && out.len() < most {
            let t = if len > 0.0 { (next - walked) / len } else { 1.0 };
            out.push(RouteSample { x: ax + (bx - ax) * t, z: az + (bz - az) * t, d: next, end: false, w: None });
            next += step;
        }
        walked += len;
        if walked > ahead {
            return out;
        }
        i += 1;
    }
    let (ex, ez) = points[points.len() - 1];
    if walked <= ahead && out.len() < most {
        out.push(RouteSample { x: ex, z: ez, d: walked, end: whole, w: None });
    }
    out
}
/// The game minutes from the first point to `d` metres along, each stretch at its own minutes a metre.
pub fn way_minute_at(points: &[(f64, f64)], mpm: &[f64], d: f64) -> f64 {
    let mut cum = vec![0.0];
    for i in 1..points.len() {
        cum.push(cum[i - 1] + hypot(points[i].0 - points[i - 1].0, points[i].1 - points[i - 1].1));
    }
    let mut m = 0.0;
    let mut i = 0;
    while i + 1 < cum.len() && d > cum[i] {
        m += (crate::v8math::min(d, cum[i + 1]) - cum[i]) * mpm.get(i).copied().unwrap_or(0.0);
        i += 1;
    }
    let last = cum[cum.len() - 1];
    if d > last {
        m += (d - last) * mpm.last().copied().unwrap_or(0.0);
    }
    m
}
/// The way ahead's verdict.
#[derive(Clone, Debug, PartialEq)]
pub struct RouteForecast {
    pub kind: &'static str,
    pub word: String,
    pub d: f64,
    pub min: f64,
    pub all: bool,
}
/// The first change that matters along the samples, else the same the whole way read.
pub fn route_forecast(
    samples: &[RouteSample],
    now_word: &str,
    now: f64,
    minute_at: &dyn Fn(f64) -> f64,
    word_at: &dyn Fn(f64, f64, f64) -> String,
) -> RouteForecast {
    let mut last: Option<&RouteSample> = None;
    for s in samples {
        let at = minute_at(s.d);
        let w = s.w.clone().unwrap_or_else(|| word_at(s.x, s.z, at));
        last = Some(s);
        if w != now_word && (notable(&w) || notable(now_word)) {
            let ahead = notable(&w);
            return RouteForecast {
                kind: if ahead { "ahead" } else { "clearing" },
                word: if ahead { w } else { now_word.to_string() },
                d: s.d,
                min: at - now,
                all: false,
            };
        }
    }
    RouteForecast {
        kind: "steady",
        word: now_word.to_string(),
        d: last.map_or(0.0, |s| s.d),
        min: 0.0,
        all: last.is_some_and(|s| s.end),
    }
}
/// The way ahead in words.
pub fn route_line(f: &RouteForecast, dest: Option<&str>) -> String {
    let (word, km) = (say(&f.word), km_words(f.d));
    match f.kind {
        "ahead" => return format!("{word} ahead - {km}, {}", eta_words(f.min)),
        "clearing" => return format!("{word} clears {km} ahead"),
        _ => {}
    }
    if notable(&f.word) {
        if !f.all {
            return format!("{word} for the next {km}");
        }
        return match dest {
            Some(d) => format!("{word} all the way to {d}"),
            None => format!("{word} all the way"),
        };
    }
    if !f.all {
        return "Fair weather ahead".into();
    }
    match dest {
        Some(d) => format!("Fair weather all the way to {d}"),
        None => "Fair weather all the way".into(),
    }
}
/// Here in words, from forecastAt's answer.
pub fn here_line(fc: &Forecast, hours: f64) -> String {
    let now_word = word_name(fc.now.word);
    let h = num_str(hours);
    if notable(now_word) {
        let word = say(now_word);
        let Some(clear) = fc.steps.iter().find(|s| s.word != fc.now.word) else {
            return format!("{word} for the next {h} h");
        };
        let eta = eta_words(clear.at - fc.at);
        let cw = word_name(clear.word);
        return if notable(cw) {
            format!("{word} - {} {eta}", forecast_turn(cw))
        } else {
            format!("{word} - clearing {eta}")
        };
    }
    match fc.steps.iter().find(|s| notable(word_name(s.word))) {
        Some(c) => format!("{} {}", say(word_name(c.word)), eta_words(c.at - fc.at)),
        None => format!("Fair for the next {h} h"),
    }
}

/// The pace, measured (paceMeter): field metres a real second and game minutes a real second, exponential means.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaceMeter {
    pub tau: f64,
    last: Option<(f64, f64, f64, f64)>,
    pub v: f64,
    pub r: f64,
    warm: f64,
}
impl PaceMeter {
    pub fn new(tau: f64) -> Self {
        PaceMeter { tau, ..Default::default() }
    }
    pub fn step(&mut self, t: f64, x: f64, z: f64, minute: f64) {
        if let Some((lt, lx, lz, lm)) = self.last.filter(|l| t > l.0) {
            let dt = t - lt;
            let sp = hypot(x - lx, z - lz) / dt;
            let clock_jump = minute < lm || (self.warm > 0.0 && minute - lm > PACE_CLOCK_STEP_MIN + 4.0 * self.r * dt);
            if sp > PACE_JUMP_MPS || clock_jump || dt > PACE_GAP_S {
                self.v = 0.0;
                self.r = 0.0;
                self.warm = 0.0;
            } else {
                let k = if self.warm > 0.0 { 1.0 - exp(-dt / self.tau) } else { 1.0 };
                self.v += (sp - self.v) * k;
                self.r += ((minute - lm) / dt - self.r) * k;
                self.warm += dt;
            }
        }
        self.last = Some((t, x, z, minute));
    }
    pub fn minutes_for(&self, d: f64) -> Option<f64> {
        (self.warm >= self.tau / 2.0 && self.v >= PACE_MIN_MPS).then(|| (d / self.v) * self.r)
    }
    pub fn reset(&mut self) {
        *self = PaceMeter::new(self.tau);
    }
}
