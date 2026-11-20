//! The camera: `src/world/mat4.js` perspective, lookAt and mirrorProjectionX, and the hosts' lens
//! (`src/ui/viewSettings.js` fieldOfView, `src/scenes/exterior.js` near and far).
//!
//! Matrices are column-major `[f32; 16]`, as the JS's Float32Arrays are, so WGSL reads them unchanged.

/// The world's unit: one Daggerfall unit is this many metres (`src/world/meshReader.js` GLOBAL_SCALE). Scene
/// positions are metres, as in the JS; the readers' raw units go through this.
pub const GLOBAL_SCALE: f32 = 0.025;
/// The vertical field of view's default, degrees (`settingsDefaults.js` Video/FieldOfView); the setting runs 60..120.
pub const DEFAULT_FOV_DEG: f32 = 65.0;
/// The exterior's near plane (`exterior.js`); its far plane is `max(2000, extentX * 4)`.
pub const EXTERIOR_NEAR: f32 = 0.1;
pub const EXTERIOR_FAR: f32 = 2000.0;

pub type Mat4 = [f32; 16];

/// mat4.js perspective: right-handed, GL clip space (z in -w..w).
pub fn perspective(fov_y_rad: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let f = 1.0 / (fov_y_rad / 2.0).tan();
    let mut out = [0.0; 16];
    out[0] = f / aspect;
    out[5] = f;
    out[10] = (far + near) / (near - far);
    out[11] = -1.0;
    out[14] = (2.0 * far * near) / (near - far);
    out
}

/// mat4.js mirrorProjectionX: the handedness law. The world data is Daggerfall Unity's (left-handed), so the
/// projection negates NDC x and world +x lands on the screen's right; front faces then wind clockwise.
pub fn mirror_projection_x(mut m: Mat4) -> Mat4 {
    m[0] = -m[0];
    m[8] = -m[8];
    m
}

/// mat4.js lookAt: right-handed view matrix.
#[rustfmt::skip]
pub fn look_at(eye: [f32; 3], center: [f32; 3], up: [f32; 3]) -> Mat4 {
    let z = norm([eye[0] - center[0], eye[1] - center[1], eye[2] - center[2]]);
    let x = norm(cross(up, z));
    let y = cross(z, x);
    [
        x[0], y[0], z[0], 0.0,
        x[1], y[1], z[1], 0.0,
        x[2], y[2], z[2], 0.0,
        -dot(x, eye), -dot(y, eye), -dot(z, eye), 1.0,
    ]
}

/// GL clip depth (-w..w) to wgpu's (0..w): z' = (z + w) / 2. Applied after the JS's projection, so the JS matrix
/// stays verbatim.
pub fn gl_to_wgpu_depth(m: Mat4) -> Mat4 {
    let mut out = m;
    for c in 0..4 {
        out[c * 4 + 2] = 0.5 * m[c * 4 + 2] + 0.5 * m[c * 4 + 3];
    }
    out
}

/// Column-major a * b.
pub fn multiply(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            out[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    out
}

/// A free camera: eye, yaw and pitch in the sky shader's convention, fwd = (sin yaw cos pitch, sin pitch,
/// cos yaw cos pitch), so yaw 0 looks down +z and world +x is on the screen's right.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub fov_y_rad: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
}

impl Camera {
    pub fn new(aspect: f32) -> Self {
        Camera {
            eye: [0.0, 0.0, 0.0],
            yaw: 0.0,
            pitch: 0.0,
            fov_y_rad: DEFAULT_FOV_DEG.to_radians(),
            aspect,
            near: EXTERIOR_NEAR,
            far: EXTERIOR_FAR,
        }
    }
    pub fn forward(&self) -> [f32; 3] {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        [sy * cp, sp, cy * cp]
    }
    /// The flats' turn: right = (cos yaw, 0, -sin yaw), up = +y (cylindrical, as the JS hands BB_VS uRight/uUp).
    pub fn billboard_right(&self) -> [f32; 3] {
        let (sy, cy) = self.yaw.sin_cos();
        [cy, 0.0, -sy]
    }
    pub fn view(&self) -> Mat4 {
        let f = self.forward();
        let c = [self.eye[0] + f[0], self.eye[1] + f[1], self.eye[2] + f[2]];
        look_at(self.eye, c, [0.0, 1.0, 0.0])
    }
    /// The JS's projection (perspective, mirrored), then GL depth to wgpu depth.
    pub fn proj(&self) -> Mat4 {
        gl_to_wgpu_depth(mirror_projection_x(perspective(
            self.fov_y_rad,
            self.aspect,
            self.near,
            self.far,
        )))
    }
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(m: &Mat4, p: [f32; 4]) -> [f32; 4] {
        let mut o = [0.0; 4];
        for (r, v) in o.iter_mut().enumerate() {
            *v = (0..4).map(|c| m[c * 4 + r] * p[c]).sum();
        }
        o
    }

    #[test]
    fn depth_maps_near_to_0_and_far_to_1() {
        let cam = Camera {
            near: 0.5,
            far: 100.0,
            ..Camera::new(1.0)
        };
        let p = multiply(&cam.proj(), &cam.view());
        let n = clip(&p, [0.0, 0.0, 0.5, 1.0]);
        let f = clip(&p, [0.0, 0.0, 100.0, 1.0]);
        assert!((n[2] / n[3]).abs() < 1e-5, "near {}", n[2] / n[3]);
        assert!((f[2] / f[3] - 1.0).abs() < 1e-4, "far {}", f[2] / f[3]);
    }

    #[test]
    fn world_plus_x_lands_on_screen_right() {
        // The handedness law: yaw 0 looks down +z; a point at +x is on the right (NDC x > 0).
        let cam = Camera::new(1.0);
        let p = multiply(&cam.proj(), &cam.view());
        let c = clip(&p, [1.0, 0.0, 5.0, 1.0]);
        assert!(c[0] / c[3] > 0.0);
        let r = cam.billboard_right();
        assert_eq!(r, [1.0, 0.0, -0.0]);
    }

    #[test]
    fn perspective_matches_the_js_formula() {
        let m = perspective(std::f32::consts::FRAC_PI_2, 2.0, 1.0, 3.0);
        assert!((m[0] - 0.5).abs() < 1e-6 && (m[5] - 1.0).abs() < 1e-6);
        assert_eq!((m[10], m[11], m[14]), (-2.0, -1.0, -3.0));
    }
}
