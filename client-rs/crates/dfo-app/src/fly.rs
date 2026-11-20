//! A free-fly camera: WASD moves, the mouse turns. It moves only the local view; nothing is sent anywhere.

use dfo_render::Camera;
use winit::keyboard::KeyCode;

pub struct Fly {
    pub cam: Camera,
    forward: f32,
    right: f32,
    fast: bool,
}

/// Metres a second; Shift is four times it.
const SPEED: f32 = 6.0;
/// Radians a pixel of mouse travel.
const TURN: f32 = 0.0025;

impl Fly {
    pub fn new(cam: Camera) -> Self {
        Fly {
            cam,
            forward: 0.0,
            right: 0.0,
            fast: false,
        }
    }

    pub fn key(&mut self, code: KeyCode, down: bool) {
        let v = if down { 1.0 } else { 0.0 };
        match code {
            KeyCode::KeyW => self.forward = v,
            KeyCode::KeyS => self.forward = -v,
            KeyCode::KeyD => self.right = v,
            KeyCode::KeyA => self.right = -v,
            KeyCode::ShiftLeft | KeyCode::ShiftRight => self.fast = down,
            _ => {}
        }
    }

    /// mat4.js's handedness law: yaw += dx turns right; the mouse up looks up.
    pub fn look(&mut self, dx: f64, dy: f64) {
        self.cam.yaw += dx as f32 * TURN;
        self.cam.pitch = (self.cam.pitch - dy as f32 * TURN).clamp(-1.55, 1.55);
    }

    pub fn step(&mut self, dt: f32) {
        let s = dt * SPEED * if self.fast { 4.0 } else { 1.0 };
        let f = self.cam.forward();
        let r = self.cam.billboard_right();
        for i in 0..3 {
            self.cam.eye[i] += (f[i] * self.forward + r[i] * self.right) * s;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w_flies_forward_and_d_to_the_right() {
        let mut fly = Fly::new(Camera::new(1.0));
        fly.key(KeyCode::KeyW, true);
        fly.step(1.0);
        assert!((fly.cam.eye[2] - SPEED).abs() < 1e-5);
        fly.key(KeyCode::KeyW, false);
        fly.key(KeyCode::KeyD, true);
        fly.step(1.0);
        assert!(
            (fly.cam.eye[0] - SPEED).abs() < 1e-5,
            "world +x is the screen's right at yaw 0"
        );
    }
}
