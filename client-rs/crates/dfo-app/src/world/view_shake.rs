//! The camera's one shaker (src/systems/betterAmbience.js `weaponKick`, `frame`'s CameraShaker.Update and `view`):
//! a kick made elsewhere - the season's tremor (seasonHost.js `shake(tr.kick)`) - is clamped by the shake's ceiling
//! and shaken once, the shakes summed each frame and folded into the eye and the look.
//!
//! Shortcut: the Better Ambience switch and its own shake settings are read as their defaults (on, ShakeSettings);
//! the shake's local offset is added on the world's axes and its euler onto the yaw and pitch.

use dfo_hosts::ambience_view::{CameraShaker, ShakeSettings};
use dfo_render::Camera;

#[derive(Default)]
pub struct ViewShake {
    shaker: CameraShaker,
    seed: u32,
}

impl ViewShake {
    /// weaponKick(magnitude): one shake of `m`, clamped by the ceiling.
    pub fn kick(&mut self, m: f64) {
        let s = ShakeSettings::default();
        let m = m.clamp(0.0, s.max);
        let seed = &mut self.seed;
        // Random.Range(-100, 100)
        let mut r = || {
            *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f64::from(*seed) / f64::from(u32::MAX) * 200.0 - 100.0
        };
        self.shaker.shake_once(m, s.roughness, s.fade_in, s.fade_out, &mut r);
    }

    /// CameraShaker.Update (`paused`: a window holds the game, Time.deltaTime 0).
    pub fn step(&mut self, dt: f64, paused: bool) {
        self.shaker.update(if paused { 0.0 } else { dt.max(0.0) });
    }

    /// view(): the shake on the camera.
    pub fn apply(&self, cam: &mut Camera) {
        let (p, r) = (self.shaker.pos_add_shake, self.shaker.rot_add_shake);
        for (e, d) in cam.eye.iter_mut().zip(p) {
            *e += d as f32;
        }
        cam.pitch += (r[0] as f32).to_radians();
        cam.yaw += (r[1] as f32).to_radians();
    }

    pub fn active(&self) -> bool {
        self.shaker.active()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kick_shakes_the_view_then_fades() {
        let mut v = ViewShake::default();
        v.kick(4.0);
        assert!(v.active());
        let mut moved = false;
        for _ in 0..10 {
            v.step(0.016, false);
            let mut c = Camera::new(1.0);
            v.apply(&mut c);
            moved |= c.eye != Camera::new(1.0).eye;
        }
        assert!(moved);
        for _ in 0..200 {
            v.step(0.05, false);
        }
        assert!(!v.active(), "faded out and let go");
    }
}
