//! lookFilter.js: DFU's mouse-look smoothing (PlayerMouseLook.ApplySmoothing), kept as the residual still owed to
//! the camera and paid a frame-rate-scaled fraction of each frame, under the pitch clamp.
//!
//! The JS reads three things off module state: the smoothing setting, the controller latch and the pitch-floor
//! provider. Here each is an argument to `tick`. The frame's look latch the weapon widget reads is a `FrameLook`
//! handed to `add`.

use super::Look;
use crate::jsmath::{max, min};
use std::f64::consts::PI;

/// PlayerMouseLook.SmoothingMax.
pub const SMOOTHING_MAX: f64 = 0.9;
/// mwCamera.js PITCH_LIMIT: the ceiling, the reference's.
pub const PITCH_LIMIT: f64 = PI / 2.0 - 0.000001;
/// The floor below the horizon: the owner's 75 degrees.
pub const PITCH_FLOOR: f64 = (75.0 * PI) / 180.0;

/// pitchFloor: a riding mod's limit in degrees, down-positive (`provider`), or the owner's floor when it answers
/// nothing finite.
pub fn pitch_floor(provider: Option<f64>) -> f64 {
    match provider {
        Some(d) if d.is_finite() => min((max(d, -90.0) * PI) / 180.0, PITCH_FLOOR),
        _ => PITCH_FLOOR,
    }
}

/// GetFrameRateScaledFractionOfProgression, with a frame of no time making no progress.
pub fn frame_rate_scaled_fraction(fraction_at_60fps: f64, dt: f64) -> f64 {
    if fraction_at_60fps >= 1.0 {
        return 1.0;
    }
    if !(dt > 0.0) {
        return 0.0;
    }
    let frames = dt * 60.0;
    let c = (1.0 - fraction_at_60fps) / fraction_at_60fps;
    1.0 - c / (frames + c)
}

/// ApplySmoothing's per-frame factor: the setting clamped as its setter clamps it, scaled for `dt`.
pub fn frame_smoothing(smoothing: f64, dt: f64) -> f64 {
    let s = min(max(smoothing, 0.0), SMOOTHING_MAX);
    1.0 - frame_rate_scaled_fraction(1.0 - s, dt)
}

/// swingSuppressesLook: a held swing freezes the look in gesture mode (Controls/WeaponSwingMode 0) unless the
/// weapon is a bow.
pub fn swing_suppresses_look(swing_held: bool, weapon_is_bow: bool, swing_mode: i32) -> bool {
    swing_held && swing_mode == 0 && !weapon_is_bow
}

/// The frame's look as `add` was handed it (camera radians, pitch already inverted), for the weapon widget.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameLook {
    pub yaw: f64,
    pub pitch: f64,
}

impl FrameLook {
    /// takeFrameLook: the sum since the last take, then zero.
    pub fn take(&mut self) -> [f64; 2] {
        let v = [self.yaw, self.pitch];
        *self = FrameLook::default();
        v
    }
}

/// What `tick` reads that the JS takes from settings and latches.
#[derive(Clone, Copy, Debug)]
pub struct LookSettings {
    /// Controls/MouseLookSmoothingFactor (ships 0.5).
    pub smoothing: f64,
    /// The pad is the live device: the smoothing never drops under 0.5.
    pub controller: bool,
    /// The pitch-floor provider's answer (degrees, down-positive), if one is registered.
    pub floor_provider: Option<f64>,
}

impl Default for LookSettings {
    fn default() -> Self {
        LookSettings {
            smoothing: 0.5,
            controller: false,
            floor_provider: None,
        }
    }
}

/// LookFilter: what is still owed to the camera.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LookFilter {
    pub residual_yaw: f64,
    pub residual_pitch: f64,
    /// The game's turns, owed apart from the mouse's and paid whole.
    pub turn_yaw: f64,
}

impl LookFilter {
    /// SetFacing: the owed look dropped.
    pub fn settle(&mut self) {
        self.residual_yaw = 0.0;
        self.residual_pitch = 0.0;
    }

    /// CenterView: the owed pitch replaced by the one that levels the view (`cam` None reads as pitch 0).
    pub fn center_pitch(&mut self, cam: Option<&Look>) {
        self.residual_pitch = -cam.map_or(0.0, |c| c.pitch);
    }

    /// A turn the game asks of the view: owed, never latched as the frame's look.
    pub fn turn(&mut self, dyaw: f64, dpitch: f64) {
        self.turn_yaw += dyaw;
        self.residual_pitch += dpitch;
    }

    /// ApplyLook's `lookTarget += delta`, latched into the frame's look too.
    pub fn add(&mut self, dyaw: f64, dpitch: f64, frame: &mut FrameLook) {
        self.residual_yaw += dyaw;
        self.residual_pitch += dpitch;
        frame.yaw += dyaw;
        frame.pitch += dpitch;
    }

    /// ApplySmoothing and the pitch clamp on the target, applied to `cam`; once per frame on the host's dt.
    pub fn tick(&mut self, dt: f64, cam: &mut Look, s: &LookSettings) {
        let target_pitch = max(
            -pitch_floor(s.floor_provider),
            min(PITCH_LIMIT, cam.pitch + self.residual_pitch),
        );
        self.residual_pitch = target_pitch - cam.pitch;
        let smoothing = if s.controller && s.smoothing < 0.5 {
            0.5
        } else {
            s.smoothing
        };
        let k = frame_smoothing(smoothing, dt);
        let step_yaw = self.residual_yaw * (1.0 - k);
        let step_pitch = self.residual_pitch * (1.0 - k);
        cam.yaw += step_yaw + self.turn_yaw;
        self.turn_yaw = 0.0;
        cam.pitch += step_pitch;
        self.residual_yaw -= step_yaw;
        self.residual_pitch -= step_pitch;
    }
}
