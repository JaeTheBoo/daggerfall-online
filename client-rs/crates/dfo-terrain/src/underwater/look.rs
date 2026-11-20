//! src/world/underwater/underwaterLook.js: the port's own look under the sea, a departure from Iliac Puddle No More, whose distance fog
//! stands under it made thicker. The murk shortens the mod's vision distance; the water body keeps less of a pixel
//! (red first) and adds less light the deeper the eye and the darker the day; the sun's shafts come through the
//! surface refracted (Snell, n = 1.333) and fade with depth, night and cloud. The pass reads these values.

use dfo_mw::jsmath::{hypot, v8math::exp};

fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

/// The JS's `Math.max(0, v)`: NaN stays NaN and -0 becomes 0.
fn max0(v: f64) -> f64 {
    if v.is_nan() || v > 0.0 {
        v
    } else {
        0.0
    }
}

/// The sea's vision distance under the port's look, as a share of the mod's.
pub const UNDERWATER_MURK: f64 = 0.55;
/// Water's index of refraction (air 1).
pub const WATER_REFRACTION: f64 = 1.333;
/// What the water body keeps of a pixel at the surface, and at BODY_DEEP_M under it.
pub const BODY_KEEP: [f64; 3] = [0.66, 0.86, 0.88];
pub const BODY_KEEP_DEEP: [f64; 3] = [0.26, 0.48, 0.55];
pub const BODY_DEEP_M: f64 = 40.0;
/// The light the body adds at full daylight at the surface; NIGHT_BODY_SHARE of it by night.
pub const BODY_COLOR: [f64; 3] = [0.016, 0.075, 0.085];
pub const NIGHT_BODY_SHARE: f64 = 0.2;
pub const SHAFT_STRENGTH: f64 = 0.9;
pub const SHAFT_TINT: [f64; 3] = [0.72, 0.96, 0.92];
pub const SHAFT_FADE_M: f64 = 28.0;
/// How far (m) the shafts are marched along the view.
pub const SHAFT_REACH_M: f64 = 24.0;

/// refractedSun: the direction toward the light under the surface (the sun's, bent at the water), or None when the
/// sun is under the horizon. `to_sun` is unit, toward the sun.
pub fn refracted_sun(to_sun: [f64; 3]) -> Option<[f64; 3]> {
    let y = to_sun[1];
    if y.is_nan() || y <= 0.0 {
        return None;
    }
    let h = hypot(&[to_sun[0], to_sun[2]]);
    let sin_w = h.min(1.0) / WATER_REFRACTION;
    let s = if h > 1e-6 { sin_w / h } else { 0.0 };
    Some([to_sun[0] * s, (1.0 - sin_w * sin_w).sqrt(), to_sun[2] * s])
}

/// A frame's inputs: the eye's depth under the sea (m), the mod's daylight (0..1), the direction toward the sun, the
/// sun's colour (a missing channel reads 1) and the frame's sun scale.
#[derive(Clone, Copy, Debug)]
pub struct LookFrame<'a> {
    pub depth: f64,
    pub daylight: f64,
    pub to_sun: [f64; 3],
    pub sun_color: &'a [f64],
    pub sun_scale: f64,
}

/// underwaterLookUniforms' answer; the shaft colour is 0 when no shaft draws.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LookUniforms {
    pub keep: [f64; 3],
    pub body: [f64; 3],
    pub sun_w: [f64; 3],
    pub shaft: [f64; 3],
}

/// underwaterLookUniforms: the pass's values for a frame.
pub fn underwater_look_uniforms(f: &LookFrame) -> LookUniforms {
    let d = max0(f.depth);
    let deep = clamp01(d / BODY_DEEP_M);
    let day = clamp01(f.daylight);
    let night = NIGHT_BODY_SHARE + (1.0 - NIGHT_BODY_SHARE) * day;
    let sun = refracted_sun(f.to_sun);
    let lit = if sun.is_some() { SHAFT_STRENGTH * max0(f.sun_scale) * day * exp(-d / SHAFT_FADE_M) } else { 0.0 };
    let mut out = LookUniforms { sun_w: sun.unwrap_or([0.0, 1.0, 0.0]), ..Default::default() };
    for i in 0..3 {
        out.keep[i] = (BODY_KEEP[i] + (BODY_KEEP_DEEP[i] - BODY_KEEP[i]) * deep) * (0.85 + 0.15 * day);
        out.body[i] = BODY_COLOR[i] * night * (1.0 - 0.6 * deep);
        out.shaft[i] = f.sun_color.get(i).copied().unwrap_or(1.0) * SHAFT_TINT[i] * lit;
    }
    out
}
