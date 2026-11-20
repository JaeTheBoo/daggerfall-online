//! A free-fly camera: WASD moves, the mouse turns. It moves only the local view; nothing is sent anywhere.

use dfo_render::Camera;
use winit::keyboard::KeyCode;

pub struct Fly {
    pub cam: Camera,
    /// W, S, D, A held.
    held: [bool; 4],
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
            held: [false; 4],
            fast: false,
        }
    }

    pub fn key(&mut self, code: KeyCode, down: bool) {
        match code {
            KeyCode::KeyW => self.held[0] = down,
            KeyCode::KeyS => self.held[1] = down,
            KeyCode::KeyD => self.held[2] = down,
            KeyCode::KeyA => self.held[3] = down,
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
        let axis = |plus: bool, minus: bool| plus as i32 as f32 - minus as i32 as f32;
        let (fw, rt) = (
            axis(self.held[0], self.held[1]),
            axis(self.held[2], self.held[3]),
        );
        for i in 0..3 {
            self.cam.eye[i] += (f[i] * fw + r[i] * rt) * s;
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
        // Tapping S while W is held stops it only while S is down.
        fly.key(KeyCode::KeyS, true);
        fly.key(KeyCode::KeyS, false);
        fly.step(1.0);
        assert!((fly.cam.eye[2] - 2.0 * SPEED).abs() < 1e-5);
        fly.key(KeyCode::KeyW, false);
        fly.key(KeyCode::KeyD, true);
        fly.step(1.0);
        assert!(
            (fly.cam.eye[0] - SPEED).abs() < 1e-5,
            "world +x is the screen's right at yaw 0"
        );
    }
}
