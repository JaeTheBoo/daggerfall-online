//! What falls and how it looks under the weather (src/systems/weather/weatherFront.js, src/systems/weather/wetness.js, src/systems/weather/nightFog.js): the
//! front's drops filling in and thinning out, an episode's peak and its wander, the world's terms blended on the
//! arrival, the ear's word, the ground's soak, and the fog lit by the air's light. The drawing reads these numbers.
//!
//! Full paths of the JS this module ports: `src/systems/weather/wetness.js`.

// `!(a > b)` keeps the JS answer for NaN.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::v8math::{exp, max, min, pow, sin};
use crate::weather::SeededRng;

const PI: f64 = std::f64::consts::PI;
pub const PRECIP_IN: (f64, f64) = (0.55, 0.95);
pub const PRECIP_OUT: (f64, f64) = (0.15, 0.60);
pub const PRECIP_SMOOTH_SECONDS: f64 = 12.0;
pub const WANDER_FLOOR: f64 = 0.6;
pub const SHOWN_FLOOR: f64 = 0.002;
pub const FALL_LOOK: (f64, f64) = (0.05, 0.6);
pub const FALL_FOG_FLOOR: f64 = 0.25;

/// A mode's peak range (PRECIP_PEAK) and its skew (PRECIP_SKEW).
pub fn precip_peak(mode: &str) -> Option<((f64, f64), f64)> {
    match mode {
        "rain" => Some(((0.05, 1.0), 2.0)),
        "storm" => Some(((0.6, 1.0), 1.0)),
        "snow" => Some(((0.05, 0.85), 1.5)),
        "sand" => Some(((0.5, 1.0), 1.0)),
        "ash" => Some(((0.1, 1.0), 1.3)),
        _ => None,
    }
}
/// src/world/weather.js precipitationForWeather: the particles a word draws.
pub fn precipitation_for_weather(w: &str) -> Option<&'static str> {
    match w {
        "rain" => Some("rain"),
        "thunder" => Some("storm"),
        "snow" => Some("snow"),
        "sandstorm" => Some("sand"),
        "ashfall" => Some("ash"),
        _ => None,
    }
}
/// src/world/weather.js isDryFall.
pub fn is_dry_fall(mode: Option<&str>) -> bool {
    matches!(mode, Some("sand") | Some("ash"))
}
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
/// src/systems/mathf.js smoothstep.
pub fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let u = min(1.0, max(0.0, (x - a) / (b - a)));
    u * u * (3.0 - 2.0 * u)
}
/// The look a mode has: storm shares the rain's.
pub fn precip_kind(mode: Option<&str>) -> Option<&str> {
    match mode {
        Some("snow") => Some("snow"),
        Some(m) if is_dry_fall(Some(m)) => Some(m),
        Some("") | None => None,
        Some(_) => Some("rain"),
    }
}
fn fall_of(mode: Option<&str>, law: bool) -> Option<&str> {
    if mode.is_some() && !is_dry_fall(mode) && law {
        Some("wet")
    } else {
        precip_kind(mode)
    }
}
/// A roll `u` placed in the mode's peak range by its skew.
pub fn roll_peak(mode: &str, u: f64) -> f64 {
    let Some(((lo, hi), skew)) = precip_peak(mode) else { return 0.0 };
    let v = pow(min(1.0, max(0.0, u)), skew);
    lo * (1.0 - v) + hi * v
}
/// The intensity's wander under its peak.
pub fn wander(tsec: f64, phase: f64) -> f64 {
    0.80 + 0.12 * sin(tsec * ((2.0 * PI) / 240.0) + phase) + 0.08 * sin(tsec * ((2.0 * PI) / 73.0) + 2.1 * phase)
}

/// A fog row.
#[derive(Clone, Debug, PartialEq)]
pub struct FogRow {
    pub mode: String,
    pub density: f64,
    pub start: f64,
    pub end: f64,
    pub exclude_sky: bool,
}
/// The world's terms: the sun's scale, the grass's dim, the fog.
#[derive(Clone, Debug, PartialEq)]
pub struct Terms {
    pub sun: f64,
    pub dim: Option<f64>,
    pub fog: Option<FogRow>,
}
/// A fog row on the front: the same mode lerps, a change of mode switches at the midpoint.
pub fn blend_fog(from: Option<&FogRow>, to: Option<&FogRow>, t: f64) -> Option<FogRow> {
    let Some(f) = from else { return to.cloned() };
    if t >= 1.0 {
        return to.cloned();
    }
    if t <= 0.0 {
        return Some(f.clone());
    }
    let to = to?;
    if f.mode != to.mode {
        return Some(if t < 0.5 { f.clone() } else { to.clone() });
    }
    Some(FogRow {
        mode: to.mode.clone(),
        density: lerp(f.density, to.density, t),
        start: lerp(f.start, to.start, t),
        end: lerp(f.end, to.end, t),
        exclude_sky: if t < 0.5 { f.exclude_sky } else { to.exclude_sky },
    })
}
/// The world's terms on the front.
pub fn blend_terms(from: Option<&Terms>, to: &Terms, t: f64) -> Terms {
    let Some(f) = from else { return to.clone() };
    if t >= 1.0 {
        return to.clone();
    }
    if t <= 0.0 {
        return f.clone();
    }
    Terms {
        sun: lerp(f.sun, to.sun, t),
        dim: Some(lerp(f.dim.unwrap_or(1.0), to.dim.unwrap_or(1.0), t)),
        fog: blend_fog(f.fog.as_ref(), to.fog.as_ref(), t),
    }
}
/// The world's terms under what is falling: a sprinkle's sun and fog come up to an overcast's `light` (sun, dim).
pub fn fall_terms(terms: &Terms, intensity: f64, weather: &str, light: (f64, f64)) -> Terms {
    if !matches!(precipitation_for_weather(weather), Some("rain" | "storm" | "snow" | "ash")) {
        return terms.clone();
    }
    let k = smoothstep(FALL_LOOK.0, FALL_LOOK.1, intensity);
    if k >= 1.0 {
        return terms.clone();
    }
    let dim = terms.dim.unwrap_or(1.0);
    Terms {
        sun: max(terms.sun, lerp(light.0, terms.sun, k)),
        dim: Some(max(dim, lerp(light.1, dim, k))),
        fog: terms.fog.as_ref().map(|f| {
            if f.mode == "exp" {
                FogRow { density: f.density * lerp(FALL_FOG_FLOOR, 1.0, k), ..f.clone() }
            } else {
                f.clone()
            }
        }),
    }
}
fn is_wet_word(w: &str) -> bool {
    matches!(w, "rain" | "thunder" | "snow")
}
/// The terms under a fall of two phases on the air's lane: the deck's light, the fall's fog walked by its snow share.
/// `law` whether the air decides what falls, `sys` the word's system (src/systems/weather/weatherSim.js systemWordOf).
pub fn phase_terms(
    own: &Terms,
    word: &str,
    row_of: &dyn Fn(&str) -> Terms,
    share: Option<f64>,
    law: bool,
    sys: &str,
) -> Terms {
    let Some(share) = share else { return own.clone() };
    if !law || !is_wet_word(word) || !is_wet_word(sys) {
        return own.clone();
    }
    let deck = row_of(sys);
    let wet_side = row_of(if sys == "snow" { "rain" } else { sys });
    let snow_row = row_of("snow");
    Terms {
        sun: deck.sun,
        dim: deck.dim,
        fog: blend_fog(wet_side.fog.as_ref(), snow_row.fog.as_ref(), min(1.0, max(0.0, share))),
    }
}
fn quiet_word(w: &str) -> &str {
    if matches!(w, "rain" | "thunder" | "sandstorm" | "ashfall") {
        "cloudy"
    } else {
        w
    }
}
/// The weather the ambience hears: what is falling, not the sim's word.
pub fn sound_weather<'a>(rain: Option<f64>, shown: Option<&str>, weather: &'a str) -> &'a str {
    if let Some(r) = rain {
        if r >= SHOWN_FLOOR && !is_dry_fall(shown) {
            return if shown == Some("storm") { "thunder" } else { "rain" };
        }
        if is_dry_fall(shown) {
            return "cloudy";
        }
        return quiet_word(weather);
    }
    match shown {
        Some("storm") => "thunder",
        Some("rain") => "rain",
        s if is_dry_fall(s) => "cloudy",
        _ => quiet_word(weather),
    }
}

/// An episode: its mode, its peak, its wander's phase; an outgoing one keeps the share it fell at.
#[derive(Clone, Debug, PartialEq)]
pub struct Episode {
    pub mode: &'static str,
    pub peak: f64,
    pub phase: f64,
    pub snow: f64,
}
/// One frame's inputs: `system` the word's system (systemWordOf), `law` whether the air decides, `share` the
/// player's snow share (currentSnowShare), `peak` the map's intensity at the player.
#[derive(Clone, Debug, PartialEq)]
pub struct FrontTick<'a> {
    pub dt: f64,
    pub weather: &'a str,
    pub system: &'a str,
    pub arrival: f64,
    pub now_minutes: f64,
    pub tsec: f64,
    pub jump: bool,
    pub peak: Option<f64>,
    pub law: bool,
    pub share: f64,
}
/// A frame's answer.
#[derive(Clone, Debug, PartialEq)]
pub struct FrontSample {
    pub changed: bool,
    pub from: Option<String>,
    pub to: Option<String>,
    pub t: f64,
    pub shown: Option<&'static str>,
    pub kind: Option<&'static str>,
    pub intensity: f64,
    pub peak: f64,
    pub snow: Option<f64>,
    pub rain: Option<f64>,
    pub flakes: Option<f64>,
}
/// The front (createWeatherFront).
#[derive(Clone, Debug, Default)]
pub struct WeatherFront {
    pub seed: f64,
    pub last: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub episode: Option<Episode>,
    pub outgoing: Option<Episode>,
    pub intensity: f64,
    pub shown: Option<&'static str>,
    drawn_snow: f64,
}
fn mode_static(m: &str) -> Option<&'static str> {
    ["rain", "storm", "snow", "sand", "ash"].into_iter().find(|&s| s == m)
}
impl WeatherFront {
    pub fn new(seed: f64) -> Self {
        WeatherFront { seed, ..Default::default() }
    }
    pub fn tick(&mut self, f: &FrontTick) -> FrontSample {
        let first = self.last.is_none();
        let law = f.law;
        let id = f.system;
        let whole = first || (f.jump && self.last.as_deref() != Some(id));
        let mut changed = false;
        if self.last.as_deref() != Some(id) {
            changed = !whole;
            self.from = Some(if whole {
                f.weather.to_string()
            } else {
                self.to.clone().or(self.last.clone()).unwrap_or_default()
            });
            self.to = Some(f.weather.to_string());
            self.last = Some(id.to_string());
            self.outgoing =
                if whole { None } else { self.episode.clone().map(|e| Episode { snow: self.drawn_snow, ..e }) };
            self.episode = precipitation_for_weather(id).map(|mode| {
                let mut r = SeededRng::new(crate::js::to_uint32(self.seed * 104_729.0 + f.now_minutes.floor()));
                let peak = roll_peak(mode, r.next_f64());
                Episode { mode, peak, phase: r.next_f64() * PI * 2.0, snow: 0.0 }
            });
        } else {
            self.to = Some(f.weather.to_string());
        }
        if let (Some(e), Some(p)) = (self.episode.as_mut(), f.peak) {
            e.peak = roll_peak(e.mode, p);
        }
        let a = if whole && f.jump { 1.0 } else { min(1.0, max(0.0, f.arrival)) };
        let in_mode = self.episode.as_ref().map(|e| e.mode);
        let out_mode = self.outgoing.as_ref().map(|e| e.mode);
        let live = if law { f.share } else { 0.0 };
        let (mut mode, mut target, mut snow) = (None, 0.0, live);
        match (&self.episode, &self.outgoing) {
            (Some(e), Some(o)) if fall_of(in_mode, law) == fall_of(out_mode, law) => {
                mode = Some(if a >= 0.5 { e.mode } else { o.mode });
                let k = smoothstep(PRECIP_IN.0, PRECIP_IN.1, a);
                target = lerp(o.peak, e.peak, k) * wander(f.tsec, e.phase);
                snow = lerp(o.snow, live, k);
            }
            (_, Some(o)) if a < PRECIP_OUT.1 => {
                mode = Some(o.mode);
                target = o.peak * wander(f.tsec, o.phase) * (1.0 - smoothstep(PRECIP_OUT.0, PRECIP_OUT.1, a));
                snow = o.snow;
            }
            (Some(e), _) => {
                mode = Some(e.mode);
                target = e.peak * wander(f.tsec, e.phase) * smoothstep(PRECIP_IN.0, PRECIP_IN.1, a);
            }
            (None, Some(o)) => {
                mode = Some(o.mode);
                snow = o.snow;
            }
            (None, None) => {}
        }
        if self.shown.is_some() && mode.is_some() && fall_of(self.shown, law) != fall_of(mode, law) {
            self.intensity = 0.0;
        }
        if whole {
            self.intensity = target;
        } else {
            self.intensity += (target - self.intensity) * (1.0 - exp(-max(0.0, f.dt) / PRECIP_SMOOTH_SECONDS));
        }
        if self.intensity < SHOWN_FLOOR && target == 0.0 {
            self.intensity = 0.0;
        }
        self.shown = if self.intensity >= SHOWN_FLOOR { mode.and_then(mode_static) } else { None };
        self.drawn_snow = snow;
        let wet = law && !is_dry_fall(self.shown) && self.shown.is_some();
        let i = self.intensity;
        FrontSample {
            changed,
            from: self.from.clone(),
            to: self.to.clone(),
            t: a,
            shown: self.shown,
            kind: precip_kind(self.shown).and_then(|k| ["rain", "snow", "sand", "ash"].into_iter().find(|&s| s == k)),
            intensity: i,
            peak: self.episode.as_ref().map_or(0.0, |e| e.peak),
            snow: law.then_some(snow),
            rain: law.then_some(if wet { i * (1.0 - snow) } else { 0.0 }),
            flakes: law.then_some(if wet { i * snow } else { 0.0 }),
        }
    }
}

// ---- src/systems/weather/wetness.js: the ground soaks and dries on the game's clock ----

pub const WET_SOAK_MIN: f64 = 10.0;
pub const PUDDLE_FILL_MIN: f64 = 45.0;
pub const WET_DRY_MIN: f64 = 120.0;
pub const PUDDLE_DRY_MIN: f64 = 240.0;
pub const WET_FULL_RAIN: f64 = 0.25;
pub const PUDDLE_RAIN: (f64, f64) = (0.3, 0.8);

/// The rain falling now, 0..1: the front's shown fall and intensity, less its snow.
pub fn rain_of(shown: Option<&str>, intensity: f64, snow_share: f64) -> f64 {
    if shown != Some("rain") && shown != Some("storm") {
        return 0.0;
    }
    crate::air::clamp01(crate::air::or0(intensity)) * (1.0 - crate::air::clamp01(crate::air::or0(snow_share)))
}
fn toward(val: f64, target: f64, dt: f64, up: f64, down: f64) -> f64 {
    if val < target {
        min(target, val + dt / up)
    } else {
        max(target, val - dt / down)
    }
}
/// One step of the ground under `rain` for `dt_min` game minutes: (wet, puddle).
pub fn wet_step(state: Option<(f64, f64)>, rain: f64, dt_min: f64) -> (f64, f64) {
    let wet_to = crate::air::clamp01(rain / WET_FULL_RAIN);
    let puddle_to = crate::air::clamp01((rain - PUDDLE_RAIN.0) / (PUDDLE_RAIN.1 - PUDDLE_RAIN.0));
    match state {
        Some((w, p)) if dt_min >= 0.0 => (
            toward(w, wet_to, dt_min, WET_SOAK_MIN, WET_DRY_MIN),
            toward(p, puddle_to, dt_min, PUDDLE_FILL_MIN, PUDDLE_DRY_MIN),
        ),
        _ => (wet_to, puddle_to),
    }
}
/// The host's ground (createWetness): `tick` once a frame; its answer is the frame's uWet as a Float32Array holds it.
#[derive(Clone, Debug, Default)]
pub struct Wetness {
    state: Option<(f64, f64)>,
    minutes: Option<f64>,
}
impl Wetness {
    pub fn tick(
        &mut self,
        on: bool,
        now: f64,
        shown: Option<&str>,
        intensity: f64,
        snow: Option<f64>,
        tsec: f64,
    ) -> [f32; 4] {
        let rain = if on { rain_of(shown, intensity, snow.unwrap_or(0.0)) } else { 0.0 };
        let s = if on { wet_step(self.state, rain, self.minutes.map_or(f64::NAN, |m| now - m)) } else { (0.0, 0.0) };
        self.state = Some(s);
        self.minutes = Some(now);
        [s.0 as f32, s.1 as f32, (tsec % 1000.0) as f32, rain as f32]
    }
}

// ---- src/systems/weather/nightFog.js: the fog lit by the light the land is lit by ----

pub const NIGHT_AIR_ALBEDO: f64 = 0.5;
pub const NIGHT_AIR_MOON: f64 = 0.5;
pub const NIGHT_AIR_TINT: [f64; 3] = [0.86, 0.95, 1.14];
const LUM: [f64; 3] = [0.299, 0.587, 0.114];
fn lum(c: &[f64; 3]) -> f64 {
    LUM[0] * c[0] + LUM[1] * c[1] + LUM[2] * c[2]
}
/// The air's colour under a light (as a Float32Array holds it).
pub fn air_color(light: [f64; 3]) -> [f32; 3] {
    let tint_lum = lum(&NIGHT_AIR_TINT);
    std::array::from_fn(|c| min(1.0, NIGHT_AIR_ALBEDO * light[c] * (NIGHT_AIR_TINT[c] / tint_lum)) as f32)
}
/// The fog, lit: what its luminance lacks of the air's made up in the air's colour; the fog itself where it is as
/// bright already (None).
pub fn lit_fog(fog: [f64; 3], air: [f64; 3]) -> Option<[f32; 3]> {
    let la = lum(&air);
    let lack = la - lum(&fog);
    if !(lack > 0.0) {
        return None;
    }
    let k = lack / la;
    Some(std::array::from_fn(|c| min(1.0, max(0.0, fog[c] + air[c] * k)) as f32))
}
