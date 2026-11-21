//! The Elite Gates' fall between bands: `src/world/eliteGates/egUnderside.js` EG_FALL, egFallDepth, egFallPitch,
//! egFallEye and egFallCamera. The stair's veil plays the fall past the Spire's underside: the eye drops from the
//! hall's edge with drag, drifts out, and pitches from looking down to looking out. The underside's mesh is
//! `super::underside`.

use crate::makers::js::{cos, sin};

/// EG_FALL: the eye's start (d0 out, y0 up), its terminal speed and drag time, its drift out a metre fallen, its
/// pitch from first to last, and the lens.
pub const D0: f64 = 58.0;
pub const Y0: f64 = 1.6;
pub const V: f64 = 44.0;
pub const TAU: f64 = 0.7;
pub const DRIFT: f64 = 0.8;
pub const PITCH0: f64 = -0.2;
pub const PITCH1: f64 = 0.42;
pub const FOV: f64 = std::f64::consts::PI / 3.0;
pub const NEAR: f64 = 0.5;
pub const FAR: f64 = 3000.0;

/// src/world/eliteGates/egLights.js EG_STAIR_VEIL (src/world/eliteGates/egLook.js EG_STAIR.dither each way, the fall's hold): the fall's whole span (s).
pub const FALL_SPAN: f64 = 0.8 + 1.2 + 0.8;

/// egFallDepth: how far the eye has fallen at `t` seconds.
pub fn eg_fall_depth(t: f64) -> f64 {
    let s = t.max(0.0);
    V * (s - TAU * (1.0 - libm::exp(-s / TAU)))
}

/// egFallPitch: the eye's pitch at `t`, eased across the span.
pub fn eg_fall_pitch(t: f64) -> f64 {
    let u = (t / FALL_SPAN).clamp(0.0, 1.0);
    PITCH0 + (PITCH1 - PITCH0) * u * u * (3.0 - 2.0 * u)
}

/// egFallEye: the eye's place at `t`.
pub fn eg_fall_eye(t: f64) -> [f64; 3] {
    let d = eg_fall_depth(t);
    [D0 + DRIFT * d, Y0 - d, 0.0]
}

/// The fall's camera at `t`: its eye, view and projection (column-major, f32 as the JS's Float32Arrays).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FallCamera {
    pub eye: [f32; 3],
    pub view: [f32; 16],
    pub proj: [f32; 16],
}

/// egFallCamera: the view looking out along -x past the underside, pitched, and the lens at `aspect`.
pub fn eg_fall_camera(t: f64, aspect: f64) -> FallCamera {
    // The JS writes the eye into a Float32Array and reads it back for the view.
    let e = eg_fall_eye(t).map(|v| v as f32 as f64);
    let p = eg_fall_pitch(t);
    let (cp, sp) = (cos(p), sin(p));
    let view = [
        0.0,
        sp,
        cp,
        0.0,
        0.0,
        cp,
        -sp,
        0.0,
        -1.0,
        0.0,
        0.0,
        0.0,
        e[2],
        -(sp * e[0] + cp * e[1]),
        -(cp * e[0] - sp * e[1]),
        1.0,
    ];
    let f = 1.0 / libm::tan(FOV / 2.0);
    let (n, fa) = (NEAR, FAR);
    let mut proj = [0.0; 16];
    proj[0] = f / if aspect > 0.0 { aspect } else { 1.0 };
    proj[5] = f;
    proj[10] = (fa + n) / (n - fa);
    proj[11] = -1.0;
    proj[14] = (2.0 * fa * n) / (n - fa);
    FallCamera { eye: e.map(|v| v as f32), view: view.map(|v| v as f32), proj: proj.map(|v| v as f32) }
}
