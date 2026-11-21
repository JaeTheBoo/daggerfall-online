//! Port of src/render/shadowPass.js's sun map (EL2, EL7, LA-SHADOW1/2): the world drawn again from the sun into three
//! orthographic cascades about the eye, texel-snapped at an anchor beside it, and read back by the world and flat
//! programs (`sun_shadow.wgsl`, the JS's SHADOW_GLSL `sunShadowAt` / `sunShadowSoftAt`).
//!
//! Departures, named: no point-light (lantern) cube maps, no lo tier and no cache - every cascade is drawn every frame
//! (the JS's far-cascade cadence and Steady hold are perf, not look); no wind sway on the flats' cards; a fading ship
//! casts whole; the water does not receive. A caster is culled per cascade by its bounding sphere only.

use crate::camera::{look_at, multiply, Mat4};

/// shadowPass.js SHADOW_SUN_SIZE: each cascade's square, texels.
pub const SHADOW_SUN_SIZE: u32 = 2048;
/// SHADOW_CASCADES: the cascades' radii about the eye, metres.
pub const SHADOW_CASCADES: [f32; 3] = [12.0, 48.0, 240.0];
/// SHADOW_SUN_DEPTH: the box reaches this far either side of the eye along the light.
pub const SHADOW_SUN_DEPTH: f32 = 600.0;
/// SHADOW_MIN_SUN_Y: under this the sun casts nothing (shadowKind).
pub const SHADOW_MIN_SUN_Y: f32 = 0.05;
/// SHADOW_SUN_BIAS: the depth bias, in the map's 0..1 depth.
pub const SHADOW_SUN_BIAS: f32 = 0.00005;
/// SHADOW_PCF_CASCADES: the cascades under this index take the 3x3 kernel; the far one a single tap.
pub const SHADOW_PCF_CASCADES: u32 = 2;
/// SUN_FLAT_REACH_TEXELS: how far up its own card a flat's kernel reaches (AUDIT FLICKER S1).
pub const SUN_FLAT_REACH_TEXELS: f32 = 2.5;
/// SUN_CASCADE_BAND: the share of a cascade's radius over which the next one is mixed in (LA-SHADOW2).
pub const SUN_CASCADE_BAND: f32 = 0.2;
/// SUN_ANCHOR_STEP and SUN_ANCHOR_HOLD (LA-SHADOW1): the anchor's rounding and how far the eye may leave it.
pub const SUN_ANCHOR_STEP: f32 = 8.0;
pub const SUN_ANCHOR_HOLD: f32 = 24.0;
/// SHADOW_FLAT_MIN_HEIGHT: a flat shorter than this is a thing on the ground, no standing card.
pub const SHADOW_FLAT_MIN_HEIGHT: f32 = 0.5;
/// SHADOW_NO_CAST_ARCHIVES (216: every loot pile) and SHADOW_LIGHT_FLATS (210: the light flats) cast nothing.
pub const SHADOW_NO_CAST_ARCHIVES: [u16; 2] = [216, 210];

/// shadowKind: whether the frame's sun casts (a sun with height), else nothing here (the cube maps are not ported).
pub fn sun_casts(sun_scale: f32, light_dir: [f32; 3]) -> bool {
    sun_scale > 0.01 && light_dir[1] > SHADOW_MIN_SUN_Y
}

/// sunTexelWorld: one texel of cascade `c`, metres, at the cascades' `scale`.
pub fn sun_texel_world(c: usize, scale: f32) -> f32 {
    2.0 * SHADOW_CASCADES[c] * scale / SHADOW_SUN_SIZE as f32
}

fn up_for(light_dir: [f32; 3]) -> [f32; 3] {
    // LA-SHADOW1: the sun's path lies in the XY plane, so Z is never along it
    if light_dir[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [0.0, 1.0, 0.0]
    }
}

/// sunAnchorFor: re-anchor `anchor` (NaN for none) at the eye once the eye has left its hold. With a light and the
/// far cascade's texel, the anchor moves by whole far texels across the light (AUDIT FLICKER S2: the grid stays).
/// Whether it moved.
pub fn sun_anchor_for(eye: [f32; 3], anchor: &mut [f32; 3], light: Option<([f32; 3], f32)>) -> bool {
    let d = [eye[0] - anchor[0], eye[1] - anchor[1], eye[2] - anchor[2]];
    // NaN compares false: a fresh anchor is taken
    if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= SUN_ANCHOR_HOLD * SUN_ANCHOR_HOLD {
        return false;
    }
    if let Some((l, texel)) = light.filter(|&(_, t)| t > 0.0 && d.iter().all(|v| v.is_finite())) {
        let up = up_for(l);
        let zl = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
        let zl = if zl == 0.0 { 1.0 } else { zl };
        let z = [l[0] / zl, l[1] / zl, l[2] / zl];
        let x = [up[1] * z[2] - up[2] * z[1], up[2] * z[0] - up[0] * z[2], up[0] * z[1] - up[1] * z[0]];
        let xl = (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
        let xl = if xl == 0.0 { 1.0 } else { xl };
        let x = [x[0] / xl, x[1] / xl, x[2] / xl];
        let y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]];
        let dot = |a: [f32; 3]| d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
        let (ax, ay, az) = ((dot(x) / texel).round() * texel, (dot(y) / texel).round() * texel, dot(z));
        for k in 0..3 {
            anchor[k] += x[k] * ax + y[k] * ay + z[k] * az;
        }
        return true;
    }
    for k in 0..3 {
        anchor[k] = (eye[k] / SUN_ANCHOR_STEP).round() * SUN_ANCHOR_STEP;
    }
    true
}

/// mat4.js ortho(halfW, halfH, near, far).
fn ortho(half: f32, near: f32, far: f32) -> Mat4 {
    let mut m = [0.0; 16];
    m[0] = 1.0 / half;
    m[5] = 1.0 / half;
    m[10] = -2.0 / (far - near);
    m[14] = -(far + near) / (far - near);
    m[15] = 1.0;
    m
}

/// sunCascadeMatrices: the cascades' view-projections (GL clip depth, as the JS's) for a sun at `light_dir` (toward
/// the light) about `eye`, each snapped so `anchor` lands on a whole texel.
pub fn sun_cascade_matrices(eye: [f32; 3], light_dir: [f32; 3], anchor: [f32; 3], scale: f32) -> [Mat4; 3] {
    let depth = SHADOW_SUN_DEPTH * scale;
    let le = [eye[0] + light_dir[0] * depth, eye[1] + light_dir[1] * depth, eye[2] + light_dir[2] * depth];
    let view = look_at(le, eye, up_for(light_dir));
    let half = SHADOW_SUN_SIZE as f32 / 2.0;
    SHADOW_CASCADES.map(|r| {
        let mut vp = multiply(&ortho(r * scale, 0.0, 2.0 * depth), &view);
        let ax = (vp[0] * anchor[0] + vp[4] * anchor[1] + vp[8] * anchor[2] + vp[12]) * half;
        let ay = (vp[1] * anchor[0] + vp[5] * anchor[1] + vp[9] * anchor[2] + vp[13]) * half;
        vp[12] += (ax.round() - ax) / half;
        vp[13] += (ay.round() - ay) / half;
        vp
    })
}

/// Whether a world sphere (centre, radius) touches cascade `vp`'s box: its centre's clip xy within the box grown by
/// the radius (an orthographic box: w is 1, and both axes share the cascade's scale `1 / half`).
pub fn sphere_in_cascade(vp: &Mat4, s: [f32; 4]) -> bool {
    let at = |r: usize| vp[r] * s[0] + vp[4 + r] * s[1] + vp[8 + r] * s[2] + vp[12 + r];
    let grow = 1.0 + s[3] * (vp[0] * vp[0] + vp[4] * vp[4] + vp[8] * vp[8]).sqrt();
    at(0).abs() <= grow && at(1).abs() <= grow
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1e-4 * b.abs().max(1.0)
    }

    fn sun() -> [f32; 3] {
        let l = [0.6f32, 0.7, 0.3];
        let n = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
        l.map(|v| v / n)
    }

    // Values from shadowPass.js itself (node, eye [103.7, 12.25, -48.9], light [0.6, 0.7, 0.3] normalised).
    #[test]
    fn the_cascades_match_the_js() {
        let mut anchor = [f32::NAN; 3];
        assert!(sun_anchor_for([103.7, 12.25, -48.9], &mut anchor, None));
        assert_eq!(anchor, [104.0, 16.0, -48.0]);
        let m = sun_cascade_matrices([103.7, 12.25, -48.9], sun(), anchor, 1.0);
        #[rustfmt::skip]
        let js: [[f32; 16]; 3] = [
            [-0.06327139, -0.016781002, -0.0010314212, 0.0, 0.05423261, -0.019577835, -0.0012033249, 0.0,
             0.0, 0.07924362, -0.00051571062, 0.0, 5.897073, 5.855327, 0.09648084, 1.0],
            [-0.015817847, -0.0041952506, -0.0010314212, 0.0, 0.013558153, -0.0048944587, -0.0012033249, 0.0,
             0.0, 0.019810904, -0.00051571062, 0.0, 1.474024, 1.4635876, 0.09648084, 1.0],
            [-0.0031635694, -0.0008390501, -0.0010314212, 0.0, 0.0027116307, -0.00097889174, -0.0012033249, 0.0,
             0.0, 0.003962181, -0.00051571062, 0.0, 0.29441419, 0.29310817, 0.09648084, 1.0],
        ];
        for c in 0..3 {
            for i in 0..16 {
                assert!(near(m[c][i], js[c][i]), "cascade {c} [{i}]: {} vs {}", m[c][i], js[c][i]);
            }
        }
    }

    #[test]
    fn a_reanchor_keeps_the_grid_and_the_hold_keeps_the_anchor() {
        let mut a = [104.0, 16.0, -48.0];
        assert!(!sun_anchor_for([110.0, 16.0, -40.0], &mut a, Some((sun(), sun_texel_world(2, 1.0)))));
        assert!(sun_anchor_for([140.1, 3.0, -20.2], &mut a, Some((sun(), sun_texel_world(2, 1.0)))));
        let js = [140.08322f32, 2.995905, -20.156883];
        assert!((0..3).all(|k| (a[k] - js[k]).abs() < 1e-3), "{a:?}");
    }

    #[test]
    fn texels_and_the_kind() {
        assert_eq!(sun_texel_world(0, 1.0), 0.01171875);
        assert_eq!(sun_texel_world(2, 4.0), 0.9375);
        assert!(!sun_casts(0.5, [0.0, 0.04, 1.0]));
        assert!(sun_casts(0.5, sun()));
        assert!(!sun_casts(0.0, sun()));
    }

    #[test]
    fn a_sphere_past_the_near_box_misses_it_and_the_far_one_holds_it() {
        let eye = [10.0, 0.0, 10.0];
        let m = sun_cascade_matrices(eye, sun(), [8.0, 0.0, 8.0], 1.0);
        assert!(sphere_in_cascade(&m[0], [10.0, 0.0, 10.0, 1.0]));
        assert!(!sphere_in_cascade(&m[0], [60.0, 0.0, 60.0, 1.0]));
        assert!(sphere_in_cascade(&m[0], [30.0, 0.0, 10.0, 15.0]));
        assert!(sphere_in_cascade(&m[2], [60.0, 0.0, 60.0, 1.0]));
    }
}
