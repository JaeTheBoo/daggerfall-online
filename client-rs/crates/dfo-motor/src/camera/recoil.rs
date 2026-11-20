//! cameraRecoiler.js: DFU's CameraRecoiler. A hit worth more than 2% of health sways the look about a random axis,
//! dying out over a few turns; the sway is a per-frame offset on the look, never an accumulation.

use super::{Look, DEG};
use crate::jsmath::{cos, floor, max, min, sin};
use std::f64::consts::PI;

pub const BASE_MAX_RECOIL_SEVERITY: f64 = 50.0;
pub const MIN_PERCENT_THRESHOLD: f64 = 0.02;
pub const TIMER_SPEED: f64 = 2.0 * PI;
/// The Controls/CameraRecoilStrength setting's fraction, by its value 0..4.
pub const RECOIL_FRACTION: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// CalculateTimerStart.
pub fn recoil_timer_start(percent_health_lost: f64) -> f64 {
    let pi_scalar = 5.0 + floor(percent_health_lost * 5.0);
    pi_scalar * PI
}

/// CalculateRotationScalar. A setting outside 0..4 has no fraction (0).
pub fn recoil_rotation_scalar(setting: i32, health_lost: f64, timer: f64, timer_start: f64) -> f64 {
    let fraction = usize::try_from(setting)
        .ok()
        .and_then(|i| RECOIL_FRACTION.get(i))
        .copied()
        .unwrap_or(0.0);
    let max_rotation_scalar = BASE_MAX_RECOIL_SEVERITY * fraction;
    let health_lost_factor = min(max(health_lost * 0.015, 0.015), 1.0);
    max_rotation_scalar * (timer / timer_start) * health_lost_factor
}

/// One frame's inputs. `setting` is Controls/CameraRecoilStrength (0..4) and `roll` stands in for Unity's random
/// stream: it is drawn only when a hit starts a sway.
#[derive(Clone, Copy, Debug, Default)]
pub struct RecoilFrame {
    pub health_lost: f64,
    pub health_lost_percent: f64,
    pub paused: bool,
    pub setting: i32,
}

/// CameraRecoiler.
#[derive(Clone, Debug, Default)]
pub struct CameraRecoiler {
    pub swaying: bool,
    pub sway_axis: [f64; 2],
    pub timer_start: f64,
    pub timer: f64,
    /// Last frame's rotation [xDeg, yDeg], taken back first.
    pub applied: [f64; 2],
}

impl CameraRecoiler {
    /// ResetRecoil. The offset still on the look comes off on the next update.
    pub fn reset(&mut self) {
        self.swaying = false;
    }

    /// Update: answers whether the look was rotated this frame.
    pub fn update(
        &mut self,
        dt: f64,
        cam: &mut Look,
        f: &RecoilFrame,
        roll: &mut dyn FnMut() -> f64,
    ) -> bool {
        cam.pitch += self.applied[0] * DEG;
        cam.yaw -= self.applied[1] * DEG;
        self.applied = [0.0, 0.0];
        if f.setting == 0 || f.paused {
            return false;
        }
        if f.health_lost > 0.0 && f.health_lost_percent > MIN_PERCENT_THRESHOLD {
            self.swaying = true;
            self.timer_start = recoil_timer_start(f.health_lost_percent);
            self.timer = self.timer_start;
            let a = roll() * 2.0 * PI;
            self.sway_axis = [cos(a), sin(a)];
        }
        if !self.swaying {
            return false;
        }
        self.timer -= dt * TIMER_SPEED;
        let scalar = recoil_rotation_scalar(f.setting, f.health_lost, self.timer, self.timer_start);
        let x_angle = sin(self.timer) * scalar * self.sway_axis[0];
        let y_angle = sin(self.timer) * scalar * self.sway_axis[1];
        cam.pitch -= x_angle * DEG;
        cam.yaw += y_angle * DEG;
        self.applied = [x_angle, y_angle];
        self.swaying = self.timer > 0.0;
        true
    }
}
