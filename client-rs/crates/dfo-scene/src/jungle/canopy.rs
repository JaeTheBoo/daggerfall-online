//! The closed canopy's light (`src/world/jungle/jungleCanopy.js`): where a zone's canopy closes, the sun's key is
//! taken, the ambient and the fog dimmed and leaned green, and the water mirrors the leaves. The share eases frame to
//! frame and snaps on the first frame and wherever the eye jumped.

use crate::makers::js::hypot;

/// The share across the canopy zones' line (m of depth): none `EDGE_OUT` outside it, whole `EDGE_IN` inside.
pub const EDGE_OUT: f64 = 0.0;
pub const EDGE_IN: f64 = 600.0;
/// The crowns' underside over the ground (m), and how far over it an eye stands in the whole sky's light.
pub const HEIGHT: f64 = 80.0;
pub const ABOVE: f64 = 110.0;
/// How slowly the share follows its target (s), and the jump (m) that snaps it.
pub const LAG: f64 = 2.0;
pub const JUMP: f64 = 250.0;
/// The sun's key taken at a whole canopy; the ambient's; the fog colour's.
pub const KEY: f64 = 0.72;
pub const AMBIENT: f64 = 0.3;
pub const FOG: f64 = 0.35;
/// The light under the leaves leans toward this tint.
pub const TINT: [f64; 3] = [0.84, 1.0, 0.76];
/// The leaves' underside as a share of the frame's fog colour.
pub const LEAF: [f64; 3] = [0.2, 0.31, 0.14];
/// The canopy field's far maps' cap (pixels kept past the Bay's map, each map).
pub const FIELD_MAX: usize = 16384;

fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}
fn smoothstep(a: f64, b: f64, v: f64) -> f64 {
    let t = clamp01((v - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}

/// The canopy's share at a depth into its zones (m).
pub fn canopy_share(depth: f64) -> f64 {
    smoothstep(-EDGE_OUT, EDGE_IN, depth)
}

/// How much of the canopy an eye `h` m over its ground stands under (a height not known is under it).
pub fn canopy_under(h: f64) -> f64 {
    if h.is_finite() {
        1.0 - smoothstep(HEIGHT, HEIGHT + ABOVE, h)
    } else {
        1.0
    }
}

/// A canopy's live state, eased frame to frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CanopyState {
    pub w: f64,
    pub eye: Option<[f64; 3]>,
}

impl CanopyState {
    /// The frame's step: the weight eased toward `target` over `dt` s, snapped on the first frame and on a jump.
    pub fn step(&mut self, dt: f64, eye: [f64; 3], target: f64) {
        let jumped = self.eye.is_none_or(|e| hypot(&[eye[0] - e[0], eye[2] - e[2]]) > JUMP);
        let t = clamp01(target);
        self.w = if jumped { t } else { self.w + (t - self.w) * (1.0 - libm::exp(-dt.max(0.0) / LAG)) };
        if self.w < 1e-4 {
            self.w = 0.0;
        }
        self.eye = Some(eye);
    }
}

/// A colour under a canopy of weight `w`: dimmed by `take` and leaned to `tint` (f32, as the JS's Float32Array).
pub fn canopy_light(rgb: [f64; 3], w: f64, take: f64, tint: [f64; 3]) -> [f32; 3] {
    let k = clamp01(if w.is_nan() { 0.0 } else { w });
    std::array::from_fn(|i| (rgb[i] * (1.0 - take * k) * (1.0 + (tint[i] - 1.0) * k)) as f32)
}

/// The sun's key's factor under a canopy of weight `w`.
pub fn canopy_key(w: f64) -> f64 {
    1.0 - KEY * clamp01(if w.is_nan() { 0.0 } else { w })
}

/// The moon's key (its scale and colour) under a canopy of weight `w`; itself at no canopy.
pub fn canopy_moon(scale: f64, color: [f64; 3], w: f64) -> (f64, [f64; 3]) {
    if w.is_nan() || w <= 0.0 {
        return (scale, color);
    }
    let c = canopy_light(color, w, 0.0, TINT);
    (scale * canopy_key(w), c.map(|v| v as f64))
}

/// The frame's fog colour under a canopy of weight `w`.
pub fn canopy_fog(color: [f64; 3], w: f64) -> [f32; 3] {
    let k = clamp01(if w.is_nan() { 0.0 } else { w });
    std::array::from_fn(|c| (color[c] * (1.0 - FOG * k) * (1.0 + (TINT[c] - 1.0) * k)) as f32)
}

/// The leaves the water mirrors: their underside's rgb and the weight.
pub fn canopy_leaves(w: f64, color: [f64; 3]) -> [f32; 4] {
    [
        clamp01(color[0] * LEAF[0]) as f32,
        clamp01(color[1] * LEAF[1]) as f32,
        clamp01(color[2] * LEAF[2]) as f32,
        clamp01(w) as f32,
    ]
}

/// The sky the water reflects ([zenith, horizon]) under a canopy (`u` canopy_leaves's): leaned to the leaves.
pub fn canopy_water_sky(sky: [[f64; 3]; 2], u: Option<[f32; 4]>) -> [[f64; 3]; 2] {
    let Some(u) = u else { return sky };
    let w = u[3] as f64;
    if w.is_nan() || w <= 0.0 {
        return sky;
    }
    let u3 = [u[0] as f64, u[1] as f64, u[2] as f64];
    let lerp = |a: [f64; 3], b: [f64; 3]| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * w);
    [lerp(sky[0], u3), lerp(sky[1], [u3[0] * 1.6, u3[1] * 1.6, u3[2] * 1.6])]
}
