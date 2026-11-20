//! The name tags' cone (`src/ui/nameCone.js`): how far a point stands off the crosshair, the opacity a tag wants and one
//! frame's eased step toward it.

use crate::js::jsmath;

/// `NAME_CONE`: full inside `deg - band / 2`, none past `deg + band / 2`, eased over `fade_ms`.
pub const NAME_CONE_DEG: f64 = 20.0;
pub const NAME_CONE_BAND: f64 = 6.0;
pub const NAME_CONE_FADE_MS: f64 = 250.0;

/// `nameOffDeg`: degrees between the camera's forward and world point `p`, read off the column-major view matrix.
pub fn name_off_deg(view: Option<&[f64; 16]>, p: Option<[f64; 3]>) -> f64 {
    let (Some(v), Some(p)) = (view, p) else { return 0.0 };
    let x = v[0] * p[0] + v[4] * p[1] + v[8] * p[2] + v[12];
    let y = v[1] * p[0] + v[5] * p[1] + v[9] * p[2] + v[13];
    let z = v[2] * p[0] + v[6] * p[1] + v[10] * p[2] + v[14];
    (jsmath::atan2(jsmath::hypot2(x, y), -z) * 180.0) / std::f64::consts::PI
}

/// `nameConeTarget`: 1 for a point with no angle (`off` None), my party or my foe (`near`); else the cone's band.
pub fn name_cone_target(off: Option<f64>, near: bool) -> f64 {
    match off {
        Some(off) if !near && off.is_finite() => {
            let lo = NAME_CONE_DEG - NAME_CONE_BAND / 2.0;
            jsmath::max(0.0, jsmath::min(1.0, 1.0 - (off - lo) / NAME_CONE_BAND))
        }
        _ => 1.0,
    }
}

/// `nameConeStep`: one frame's step from `was` toward `want`, at most `dt / fade_ms` of the way.
pub fn name_cone_step(was: f64, want: f64, dt: f64) -> f64 {
    if !was.is_finite() {
        return want;
    }
    let most = jsmath::max(0.0, dt) / NAME_CONE_FADE_MS;
    was + jsmath::max(-most, jsmath::min(most, want - was))
}
