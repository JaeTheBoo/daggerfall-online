//! The POI editor's free eye and its marks (the display side of `src/scenes/poiEditorHost.js`, a staff tool): the eye
//! flown by the movement actions while the right button is held, looked, panned or orbited by a pointer's move, its
//! speed set by the wheel; the handles' and boxes' colours; a box's twelve edges as lines. Picking, dragging and the
//! edits themselves are poi/edit.rs and poi/gizmo.rs; saving a POI is the account service's.

/// `POI_EYE`: the eye's speed (m/s) and its bounds, the wheel's step, the run's factor, the look's radians a pixel and
/// the pitch's bound.
pub const EYE_SPEED: f64 = 12.0;
pub const EYE_MIN: f64 = 0.5;
pub const EYE_MAX: f64 = 600.0;
pub const EYE_WHEEL: f64 = 1.25;
pub const EYE_FAST: f64 = 4.0;
pub const EYE_LOOK: f64 = 0.0035;
pub const EYE_PITCH: f64 = 1.55;

/// `POI_EYE_ACTIONS`: the input actions the eye flies by (a rebind reaches the editor).
pub const POI_EYE_ACTIONS: [&str; 9] =
    ["MoveForwards", "MoveBackwards", "MoveLeft", "MoveRight", "Jump", "FloatUp", "Crouch", "FloatDown", "Run"];
/// `POI_PICK_REACH`: how far a pick reaches (m).
pub const POI_PICK_REACH: f64 = 6000.0;
/// `POI_CLICK_SLOP`: a drag begins once the pointer has moved this far (CSS px).
pub const POI_CLICK_SLOP: f64 = 4.0;

/// `POI_HANDLE_COLOR`: x red, y green, z blue, the planes', the view's and all-axes white, a hovered one yellow.
pub fn handle_color(handle: &str) -> Option<[f32; 4]> {
    Some(match handle {
        "x" => [0.93, 0.27, 0.27, 1.0],
        "y" => [0.45, 0.85, 0.3, 1.0],
        "z" => [0.3, 0.55, 0.98, 1.0],
        "xy" => [0.3, 0.55, 0.98, 0.9],
        "yz" => [0.93, 0.27, 0.27, 0.9],
        "xz" => [0.45, 0.85, 0.3, 0.9],
        "view" | "all" => [0.95, 0.95, 0.95, 1.0],
        "hover" => [1.0, 0.86, 0.2, 1.0],
        _ => return None,
    })
}

/// `POI_BOX_COLOR`: a selected POI's boxes, a selected part's, the placing mark.
pub const BOX_POI: [f32; 4] = [1.0, 0.7, 0.25, 0.9];
pub const BOX_PART: [f32; 4] = [1.0, 0.86, 0.2, 1.0];
pub const BOX_GHOST: [f32; 4] = [0.6, 0.9, 1.0, 1.0];

/// One line of the gizmo pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub a: [f64; 3],
    pub b: [f64; 3],
    pub color: [f32; 4],
}

/// `boxLines`: a box's (`[minX, minY, minZ, maxX, maxY, maxZ]`) twelve edges as lines, in the JS's order.
pub fn box_lines(b: [f64; 6], color: [f32; 4]) -> Vec<Line> {
    let p = |i: usize, j: usize, k: usize| {
        [if i > 0 { b[3] } else { b[0] }, if j > 0 { b[4] } else { b[1] }, if k > 0 { b[5] } else { b[2] }]
    };
    let mut out = Vec::with_capacity(12);
    for i in 0..2 {
        for j in 0..2 {
            out.push(Line { a: p(0, i, j), b: p(1, i, j), color });
            out.push(Line { a: p(i, 0, j), b: p(i, 1, j), color });
            out.push(Line { a: p(i, j, 0), b: p(i, j, 1), color });
        }
    }
    out
}

/// src/scenes/decor/decorTool.js lookDir: the look's unit direction.
pub fn look_dir(yaw: f64, pitch: f64) -> [f64; 3] {
    [yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos()]
}

/// The world's camera the eye moves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EyeCam {
    pub pos: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
}

/// How a pointer's move turns the eye: the right button looks, the middle pans, Alt orbits the selection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EyeDrag {
    Look,
    Pan,
    /// Orbit about the selection's centre (None: nothing selected, nothing moves).
    Orbit(Option<[f64; 3]>),
}

/// `setEyeSpeed`: the speed kept within its bounds.
pub fn eye_speed(v: f64) -> f64 {
    v.clamp(EYE_MIN, EYE_MAX)
}

/// The wheel's step on the speed (`delta_y` < 0 is faster).
pub fn wheel_speed(speed: f64, delta_y: f64) -> f64 {
    eye_speed(speed * if delta_y < 0.0 { EYE_WHEEL } else { 1.0 / EYE_WHEEL })
}

/// `cameraFrame`: the eye flown over `dt` seconds by the actions held (POI_EYE_ACTIONS), along its look (it flies where
/// it looks), sideways along the motor's right, up and down; no faster on a diagonal; Run multiplies the speed.
pub fn camera_frame(cam: &mut EyeCam, dt: f64, speed: f64, held: &[&str]) {
    let has = |a: &str| held.contains(&a);
    let f = look_dir(cam.yaw, cam.pitch);
    let r = [cam.yaw.cos(), 0.0, -cam.yaw.sin()];
    let mut mv = [0.0; 3];
    let mut add = |v: [f64; 3], s: f64| (0..3).for_each(|a| mv[a] += v[a] * s);
    if has("MoveForwards") {
        add(f, 1.0);
    }
    if has("MoveBackwards") {
        add(f, -1.0);
    }
    if has("MoveRight") {
        add(r, 1.0);
    }
    if has("MoveLeft") {
        add(r, -1.0);
    }
    if has("Jump") || has("FloatUp") {
        add([0.0, 1.0, 0.0], 1.0);
    }
    if has("Crouch") || has("FloatDown") {
        add([0.0, 1.0, 0.0], -1.0);
    }
    let l = mv[0].hypot(mv[1]).hypot(mv[2]);
    if l.is_nan() || l <= 0.0 {
        return;
    }
    let sp = speed * if has("Run") { EYE_FAST } else { 1.0 };
    let s = (sp * dt) / l;
    for (p, m) in cam.pos.iter_mut().zip(mv) {
        *p += m * s;
    }
}

/// `lookBy`: a pointer's move (CSS px) looks, pans (at the eye's speed) or orbits the eye.
pub fn look_by(cam: &mut EyeCam, dx: f64, dy: f64, drag: EyeDrag, speed: f64) {
    let turn = |cam: &mut EyeCam| {
        cam.yaw += dx * EYE_LOOK;
        cam.pitch = (cam.pitch - dy * EYE_LOOK).clamp(-EYE_PITCH, EYE_PITCH);
    };
    match drag {
        EyeDrag::Look => turn(cam),
        EyeDrag::Pan => {
            let r = [cam.yaw.cos(), 0.0, -cam.yaw.sin()];
            let f = look_dir(cam.yaw, cam.pitch);
            let u = [f[1] * r[2] - f[2] * r[1], f[2] * r[0] - f[0] * r[2], f[0] * r[1] - f[1] * r[0]];
            let k = speed * 0.004;
            for a in 0..3 {
                cam.pos[a] += -r[a] * dx * k + u[a] * dy * k;
            }
        }
        EyeDrag::Orbit(Some(pivot)) => {
            let off = [cam.pos[0] - pivot[0], cam.pos[1] - pivot[1], cam.pos[2] - pivot[2]];
            let dist = off[0].hypot(off[1]).hypot(off[2]);
            turn(cam);
            let f = look_dir(cam.yaw, cam.pitch);
            cam.pos = [pivot[0] - f[0] * dist, pivot[1] - f[1] * dist, pivot[2] - f[2] * dist];
        }
        EyeDrag::Orbit(None) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_has_twelve_edges_and_the_eye_flies_level() {
        let l = box_lines([0.0, 0.0, 0.0, 1.0, 2.0, 3.0], BOX_POI);
        assert_eq!(l.len(), 12);
        assert_eq!((l[0].a, l[0].b), ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]));
        let mut cam = EyeCam::default();
        camera_frame(&mut cam, 0.5, 12.0, &["MoveForwards", "MoveRight"]);
        assert!((cam.pos[0].hypot(cam.pos[2]) - 6.0).abs() < 1e-12);
        assert_eq!(wheel_speed(600.0, -1.0), 600.0);
    }
}
