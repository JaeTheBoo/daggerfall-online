//! src/player/lockOn.js: the touch layer's lock-on. While locked the camera faces the foe's chest: each frame the error to it
//! is paid into the look filter, so smoothing and the pitch clamp hold over the lock as over a drag.
//!
//! Full paths of the JS this module ports: `src/player/lockOn.js`.

use super::look::{FrameLook, LookFilter};
use super::{wrap_angle, Look};
use crate::jsmath::{atan2, hypot2, min};

/// Metres: a tap locks what its ray reaches this far.
pub const LOCK_PICK_DISTANCE: f64 = 24.0;
/// Metres: a lock lets go past this.
pub const LOCK_BREAK_DISTANCE: f64 = 32.0;
/// 1/s: the share of the error paid a second (k = min(1, gain * dt)).
pub const LOCK_FACE_GAIN: f64 = 8.0;
/// The facing aims this far up the foe's height.
pub const CHEST_FRACTION: f64 = 0.6;

/// What the lock reads of a foe this frame: `feet` None is a foe with no AI body, `height` None its 1.8 default.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Foe {
    pub dead: bool,
    pub feet: Option<[f64; 3]>,
    pub height: Option<f64>,
}

/// chestPoint: feet plus CHEST_FRACTION of the height.
pub fn chest_point(foe: &Foe) -> Option<[f64; 3]> {
    let feet = foe.feet?;
    let h = foe.height.unwrap_or(1.8);
    Some([feet[0], feet[1] + h * CHEST_FRACTION, feet[2]])
}

/// createLockOn: one per camera. `T` names a foe; the host hands `tick` the locked foe's state.
#[derive(Clone, Debug)]
pub struct LockOn<T> {
    target: Option<T>,
    pub break_distance: f64,
    pub gain: f64,
}

impl<T> Default for LockOn<T> {
    fn default() -> Self {
        LockOn { target: None, break_distance: LOCK_BREAK_DISTANCE, gain: LOCK_FACE_GAIN }
    }
}

impl<T: Clone + PartialEq> LockOn<T> {
    /// The locked foe, if any.
    pub fn target(&self) -> Option<&T> {
        self.target.as_ref()
    }

    pub fn locked(&self) -> bool {
        self.target.is_some()
    }

    pub fn lock(&mut self, foe: Option<T>) {
        self.target = foe;
    }

    pub fn unlock(&mut self) {
        self.target = None;
    }

    /// A tap on the locked foe unlocks; on any other foe re-locks.
    pub fn toggle(&mut self, foe: Option<T>) -> Option<&T> {
        self.target = if self.target == foe { None } else { foe };
        self.target.as_ref()
    }

    /// One frame: pays the facing error into `filter` and answers the chest point, or None (and lets go) when the
    /// foe is dead, has no body, or stands past the break distance. `foe` is the locked foe's state.
    pub fn tick(
        &mut self,
        dt: f64,
        cam: &Look,
        eye: [f64; 3],
        filter: &mut LookFilter,
        frame: &mut FrameLook,
        foe: &Foe,
    ) -> Option<[f64; 3]> {
        self.target.as_ref()?;
        if foe.dead {
            self.target = None;
            return None;
        }
        let Some(chest) = chest_point(foe) else {
            self.target = None;
            return None;
        };
        let (dx, dy, dz) = (chest[0] - eye[0], chest[1] - eye[1], chest[2] - eye[2]);
        let horiz = hypot2(dx, dz);
        if hypot2(horiz, dy) > self.break_distance {
            self.target = None;
            return None;
        }
        let yaw_err = wrap_angle(atan2(dx, dz) - (cam.yaw + filter.residual_yaw));
        let pitch_err = atan2(dy, horiz) - (cam.pitch + filter.residual_pitch);
        let k = min(1.0, self.gain * dt);
        filter.add(yaw_err * k, pitch_err * k, frame);
        Some(chest)
    }
}
