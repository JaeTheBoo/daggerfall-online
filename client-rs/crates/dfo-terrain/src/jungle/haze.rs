//! The jungle's haze (`src/world/jungle/jungleHaze.js`): how thick, how high, what colour, and what it hides. Pure: the
//! host hands it the frame's eye, clock and weather, and hands its answer (eight uniforms) to the renderer.
//!
//! **Departure:** fogColorWith takes the weather's fog factor at JUNGLE_HAZE.weighAt (src/world/weather.js fogFactor, which lives
//! with the weather's host) already read, instead of the weather's row.

use super::region::{eco_hash, smoothstep};
use crate::surface::hypot;

/// The share across the jungle's line (m of depth): [out, in].
pub const EDGE: [f64; 2] = [320.0, 760.0];
/// Extinction at the floor (1/m) at full share.
pub const DENSITY: f64 = 0.0055;
/// The floor over the ground (m), and the falloff above it (m).
pub const LAYER: f64 = 28.0;
pub const FALLOFF: f64 = 90.0;
/// The clear space about the eye (m).
pub const START: f64 = 8.0;
/// The density's factor through the day: [hour, factor].
pub const DAY: [[f64; 2]; 9] = [
    [0.0, 1.25],
    [4.5, 1.35],
    [6.5, 1.65],
    [9.0, 1.15],
    [13.0, 0.82],
    [16.0, 0.9],
    [18.5, 1.08],
    [21.0, 1.2],
    [24.0, 1.25],
];
/// The density's factor by the weather's name.
pub const WEATHER: [(&str, f64); 9] = [
    ("sunny", 1.0),
    ("cloudy", 1.05),
    ("overcast", 1.12),
    ("fog", 1.4),
    ("rain", 1.3),
    ("thunder", 1.42),
    ("snow", 1.15),
    ("sandstorm", 1.0),
    ("ashfall", 1.12),
];
/// The drifting banks: cell (m), amp, speed (m/s), still (m/s), salt.
pub const DRIFT_CELL: f64 = 540.0;
pub const DRIFT_AMP: f64 = 0.24;
pub const DRIFT_SPEED: f64 = 1.6;
pub const DRIFT_STILL: f64 = 0.35;
pub const DRIFT_SALT: i32 = 811;
/// How slowly each follows its target (s): share, density, floor.
pub const LAG: [f64; 3] = [1.4, 2.5, 3.5];
/// An eye that moved this far (m) in one frame jumped.
pub const JUMP: f64 = 250.0;
/// The colour: leaned this far to its grey, then tinted.
pub const GREY: f64 = 0.42;
pub const TINT: [f64; 3] = [0.88, 1.0, 0.85];
/// The distance (m) the weather's fog and the haze are weighed at.
pub const WEIGH_AT: f64 = 300.0;
/// A box sending less than this share of its light is not drawn.
pub const CULL: f64 = 1.0 / 512.0;

/// The haze's share at a depth into the jungle (m).
pub fn haze_share(depth: f64) -> f64 {
    smoothstep(-EDGE[0], EDGE[1], depth)
}

/// The day's factor at an hour (0-24, fractional).
pub fn haze_day_factor(hour: f64) -> f64 {
    let h = ((hour % 24.0) + 24.0) % 24.0;
    for i in 1..DAY.len() {
        if h <= DAY[i][0] {
            let t = (h - DAY[i - 1][0]) / (DAY[i][0] - DAY[i - 1][0]);
            return DAY[i - 1][1] + (DAY[i][1] - DAY[i - 1][1]) * t;
        }
    }
    DAY[DAY.len() - 1][1]
}

/// The weather's factor (its name; anything else fair).
pub fn haze_weather_factor(weather: &str) -> f64 {
    WEATHER.iter().find(|w| w.0 == weather).map_or(1.0, |w| w.1)
}

/// The drifting banks' factor at a world point (m) and a time (s), blown along `wind` ([x, z], its way alone).
pub fn haze_drift(x: f64, z: f64, t: f64, wind: Option<[f64; 2]>) -> f64 {
    let wl = wind.map_or(0.0, |w| hypot(&w));
    let (wx, wz) = match wind {
        Some(w) if wl > 1e-6 => ((w[0] / wl) * DRIFT_SPEED, (w[1] / wl) * DRIFT_SPEED),
        _ => (DRIFT_STILL, 0.0),
    };
    let (qx, qz) = ((x - wx * t) / DRIFT_CELL, (z - wz * t) / DRIFT_CELL);
    let (ix, iz) = (qx.floor(), qz.floor());
    let (fx, fz) = (qx - ix, qz - iz);
    let (ux, uz) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
    let a = eco_hash(ix, iz, DRIFT_SALT);
    let b = eco_hash(ix + 1.0, iz, DRIFT_SALT);
    let c = eco_hash(ix, iz + 1.0, DRIFT_SALT);
    let e = eco_hash(ix + 1.0, iz + 1.0, DRIFT_SALT);
    let n = a + (b - a) * ux + (c + (e - c) * ux - (a + (b - a) * ux)) * uz;
    1.0 + DRIFT_AMP * (2.0 * n - 1.0)
}

/// The mean density along a ray from height `a` to `b` (each in falloffs over the floor), a share of the floor's.
pub fn haze_mean(a: f64, b: f64) -> f64 {
    let (lo, hi) = (a.min(b), a.max(b));
    if hi <= 0.0 {
        return 1.0;
    }
    let span = hi - lo;
    if span < 1e-4 {
        return libm::exp(-lo.max(0.0));
    }
    let lo0 = lo.max(0.0);
    (lo0 - lo + (libm::exp(-lo0) - libm::exp(-hi))) / span
}

fn on(u: &[f32; 8]) -> bool {
    u[4] as f64 >= 0.5
}

/// The share of a point's light that reaches the eye through the haze (1 clear, 0 all haze).
pub fn haze_transmittance(u: &[f32; 8], eye: [f64; 3], p: [f64; 3]) -> f64 {
    if !on(u) {
        return 1.0;
    }
    let u: [f64; 8] = u.map(|v| v as f64);
    let run = hypot(&[p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]]) - u[3];
    if run <= 0.0 {
        return 1.0;
    }
    libm::exp(-u[0] * run * haze_mean((eye[1] - u[1]) * u[2], (p[1] - u[1]) * u[2]))
}

/// A haze's live state, eased frame to frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HazeState {
    pub share: f64,
    pub density: f64,
    pub floor: f64,
    pub eye: Option<[f64; 3]>,
    pub primed: bool,
}

fn eased(jumped: bool, from: f64, to: f64, dt: f64, lag: f64) -> f64 {
    if jumped {
        to
    } else {
        from + (to - from) * (1.0 - libm::exp(-dt.max(0.0) / lag))
    }
}

/// The frame's step: share, density and floor eased toward their targets; snapped on the first frame and on a jump.
pub fn step_haze(s: &mut HazeState, dt: f64, eye: [f64; 3], share: f64, density: f64, floor: f64) {
    let jumped = !s.primed || s.eye.is_none_or(|e| hypot(&[eye[0] - e[0], eye[2] - e[2]]) > JUMP);
    s.share = eased(jumped, s.share, share, dt, LAG[0]);
    s.density = eased(jumped, s.density, density, dt, LAG[1]);
    s.floor = eased(jumped, s.floor, floor, dt, LAG[2]);
    s.eye = Some(eye);
    s.primed = true;
}

/// The eight uniforms: [extinction at the floor, the floor's height, 1 / falloff, the clear start, on, 0, 0, 0].
pub fn haze_uniforms(s: &HazeState) -> [f32; 8] {
    let k = s.share * s.density;
    [k as f32, s.floor as f32, (1.0 / FALLOFF) as f32, START as f32, if k > 1e-7 { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0]
}

/// The extinction (1/m) at a height, under the uniforms.
pub fn haze_density_at(u: &[f32; 8], y: f64) -> f64 {
    if on(u) {
        u[0] as f64 * libm::exp(-(0f64.max((y - u[1] as f64) * u[2] as f64)))
    } else {
        0.0
    }
}

/// The optical depth straight up from an eye at `y`.
pub fn haze_column(u: &[f32; 8], y: f64) -> f64 {
    if !on(u) {
        return 0.0;
    }
    let (u0, u1, u2) = (u[0] as f64, u[1] as f64, u[2] as f64);
    let under = 0f64.max(u1 - y);
    u0 * (under + libm::exp(-(0f64.max((y - u1) * u2))) / u2)
}

/// The haze's own colour from the weather's fog colour: leaned to its grey and tinted, its brightness kept.
pub fn haze_color_of(fog: [f64; 3]) -> [f32; 3] {
    let lum = 0.299 * fog[0] + 0.587 * fog[1] + 0.114 * fog[2];
    let tl = 0.299 * TINT[0] + 0.587 * TINT[1] + 0.114 * TINT[2];
    std::array::from_fn(|c| 1f64.min(0f64.max((fog[c] + (lum - fog[c]) * GREY) * (TINT[c] / tl))) as f32)
}

/// The frame's one fog colour: the weather's and the haze's own, weighed by their optical depths at WEIGH_AT from an
/// eye at `eye_y`. `fog_factor` the weather's fog factor at WEIGH_AT (None: no fog row, 1).
pub fn fog_color_with(fog_color: [f64; 3], fog_factor: Option<f64>, u: &[f32; 8], eye_y: f64) -> [f32; 3] {
    let th = haze_density_at(u, eye_y) * 0f64.max(WEIGH_AT - u[3] as f64);
    if th.is_nan() || th <= 0.0 {
        return fog_color.map(|v| v as f32);
    }
    let fw = fog_factor.unwrap_or(1.0);
    let tw = -libm::log(1e-4f64.max(1f64.min(fw)));
    let h = haze_color_of(fog_color);
    let w = th / (th + tw);
    std::array::from_fn(|c| (fog_color[c] + (h[c] as f64 - fog_color[c]) * w) as f32)
}

/// The sky's uniform: the frame's fog colour and the depth straight up from the eye.
pub fn haze_sky_uniform(color: [f64; 3], u: &[f32; 8], eye_y: f64) -> [f32; 4] {
    [color[0] as f32, color[1] as f32, color[2] as f32, haze_column(u, eye_y) as f32]
}

/// Whether the haze hides a box ([x0, y0, z0, x1, y1, z1] moved by `t`): a bound from its nearest point at its highest.
pub fn haze_hides(u: &[f32; 8], eye: [f64; 3], b: [f64; 6], t: [f64; 3]) -> bool {
    if !on(u) {
        return false;
    }
    let near = |i: usize| (b[i] + t[i] - eye[i]).max(0.0).max(eye[i] - (b[i + 3] + t[i]));
    let d = hypot(&[near(0), near(1), near(2)]);
    let u: [f64; 8] = u.map(|v| v as f64);
    let run = d - u[3];
    if run <= 0.0 {
        return false;
    }
    libm::exp(-u[0] * run * haze_mean((eye[1] - u[1]) * u[2], (b[4] + t[1] - u[1]) * u[2])) < CULL
}
