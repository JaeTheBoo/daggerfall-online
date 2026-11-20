//! `src/player/tapRay.js`: a finger's point on the screen into a world ray, and a world point back onto the screen,
//! through the frame's own float32 matrices (`dfo_motor::movers` holds the 4x4 maths, `invert4` among it).

use crate::shared::jsmath;
use dfo_motor::movers::{invert4, multiply, Mat4};

/// The world strip in top-left CSS pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// `worldRectPx(rect, w, h)`: the normalized GL rect (None = the whole canvas) in CSS pixels.
pub fn world_rect_px(rect: Option<Rect>, w: f64, h: f64) -> Rect {
    match rect {
        None => Rect { x: 0.0, y: 0.0, w, h },
        Some(r) => Rect { x: r.x * w, y: (1.0 - r.y - r.h) * h, w: r.w * w, h: r.h * h },
    }
}

/// `ndcFromScreen(sx, sy, w, h, rect)`: NDC inside the strip, or None outside it.
pub fn ndc_from_screen(sx: f64, sy: f64, w: f64, h: f64, rect: Option<Rect>) -> Option<[f64; 2]> {
    let r = world_rect_px(rect, w, h);
    if r.w.is_nan() || r.w <= 0.0 || r.h.is_nan() || r.h <= 0.0 {
        return None;
    }
    if sx < r.x || sx > r.x + r.w || sy < r.y || sy > r.y + r.h {
        return None;
    }
    Some([(2.0 * (sx - r.x)) / r.w - 1.0, 1.0 - (2.0 * (sy - r.y)) / r.h])
}

/// `rayDirFromScreen(...)`: the unit direction from `eye` through the point, or None.
#[allow(clippy::too_many_arguments)]
pub fn ray_dir_from_screen(
    sx: f64,
    sy: f64,
    w: f64,
    h: f64,
    proj: &Mat4,
    view: &Mat4,
    eye: [f64; 3],
    rect: Option<Rect>,
) -> Option<[f64; 3]> {
    let [nx, ny] = ndc_from_screen(sx, sy, w, h, rect)?;
    let inv = invert4(&multiply(proj, view))?.map(f64::from);
    let fx = inv[0] * nx + inv[4] * ny + inv[8] + inv[12];
    let fy = inv[1] * nx + inv[5] * ny + inv[9] + inv[13];
    let fz = inv[2] * nx + inv[6] * ny + inv[10] + inv[14];
    let fw = inv[3] * nx + inv[7] * ny + inv[11] + inv[15];
    if fw == 0.0 || fw.is_nan() {
        return None;
    }
    let (dx, dy, dz) = (fx / fw - eye[0], fy / fw - eye[1], fz / fw - eye[2]);
    let len = jsmath::hypot3(dx, dy, dz);
    (len > 0.0).then(|| [dx / len, dy / len, dz / len])
}

/// `projectToScreen`'s answer: x, y in CSS pixels, the clip w, and whether the point is in front of the eye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projected {
    pub x: f64,
    pub y: f64,
    pub depth: f64,
    pub front: bool,
}

/// `projectToScreen(p, w, h, proj, view, rect, behind, pv)`: `pv` the frame's product when the caller made it once.
#[allow(clippy::too_many_arguments)]
pub fn project_to_screen(
    p: [f64; 3],
    w: f64,
    h: f64,
    proj: &Mat4,
    view: &Mat4,
    rect: Option<Rect>,
    behind: bool,
    pv: Option<&Mat4>,
) -> Projected {
    let pv = pv.copied().unwrap_or_else(|| multiply(proj, view)).map(f64::from);
    let [x, y, z] = p;
    let mut cw = pv[3] * x + pv[7] * y + pv[11] * z + pv[15];
    let front = cw > 0.0;
    if !front && !(behind && cw.is_finite()) {
        return Projected { x: 0.0, y: 0.0, depth: 0.0, front: false };
    }
    if !front {
        cw = jsmath::min(cw, -1e-6);
    }
    let nx = (pv[0] * x + pv[4] * y + pv[8] * z + pv[12]) / cw;
    let ny = (pv[1] * x + pv[5] * y + pv[9] * z + pv[13]) / cw;
    let r = world_rect_px(rect, w, h);
    Projected { x: r.x + ((nx + 1.0) / 2.0) * r.w, y: r.y + ((1.0 - ny) / 2.0) * r.h, depth: cw, front }
}
