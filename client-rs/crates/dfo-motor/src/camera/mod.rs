//! The player's camera as pure math, ported from `src/player/` (cameraView, headBobber, cameraRecoiler, lookFilter,
//! lockOn, travelCamera, seaZoom, walkMode, interactionMode) and the motor's render eye (src/player/motor.js eyeAt and its kin).
//!
//! Nothing here draws or reads a setting: where the JS reads a setting or a module-level latch, the Rust takes the
//! value as an argument. `conformance/camera.fixture.mjs` records the JS; `tests/camera.rs` holds these to its bits.

pub mod bob;
pub mod eye;
mod fdpow;
pub mod interaction;
pub mod lock_on;
pub mod look;
pub mod recoil;
pub mod sea_zoom;
pub mod travel;
pub mod view;
pub mod walk_mode;

/// A camera's look in radians, as every host keeps it: yaw 0 looks down +z and turns clockwise seen from above, and
/// pitch is positive up. The forward is `[sin(yaw)cos(pitch), sin(pitch), cos(yaw)cos(pitch)]`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub yaw: f64,
    pub pitch: f64,
}

/// `Math.PI / 180`.
pub(crate) const DEG: f64 = std::f64::consts::PI / 180.0;

/// `Math.asin`. V8 runs FreeBSD's fdlibm e_asin.c, and so does the `libm` crate.
pub fn asin(x: f64) -> f64 {
    libm::asin(x)
}

/// `Math.pow` and `**`. V8 runs fdlibm's e_pow.c (fdpow.rs), except where ECMAScript differs from C: a NaN exponent
/// is always NaN, and so is (+-1) to an infinite power.
pub fn pow(x: f64, y: f64) -> f64 {
    if y.is_nan() || (x.abs() == 1.0 && y.is_infinite()) {
        return f64::NAN;
    }
    fdpow::pow(x, y)
}

/// `Math.round`: halves go up, and -0 and (-0.5, 0) stay -0.
pub fn round(x: f64) -> f64 {
    let r = x.ceil();
    if r - 0.5 > x {
        r - 1.0
    } else {
        r
    }
}

/// `Math.sign`: +-1, or the zero or NaN it was given.
pub fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// src/world/mat4.js wrapAngle: an angle into (-PI, PI].
pub fn wrap_angle(a: f64) -> f64 {
    let two_pi = 2.0 * std::f64::consts::PI;
    let mut r = a % two_pi;
    if r > std::f64::consts::PI {
        r -= two_pi;
    }
    if r <= -std::f64::consts::PI {
        r += two_pi;
    }
    r
}
