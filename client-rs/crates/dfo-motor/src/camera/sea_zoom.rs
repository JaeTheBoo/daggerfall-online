//! src/player/seaZoom.js: the third-person zoom at a helm, reaching out to frame the hull sailed.

use super::pow;
use crate::jsmath::{max, min};

/// How far a helm's zoom reaches, in the hull's largest half-extents.
pub const SEA_ZOOM_REACH: f64 = 3.0;
/// At a helm one notch out multiplies the distance by this (in: divides).
pub const SEA_ZOOM_RATIO: f64 = 1.5;

/// The zoom's reach at a helm for a hull of that largest half-extent; 0 for none.
pub fn sea_zoom_reach(half_extent: f64) -> f64 {
    if half_extent.is_finite() && half_extent > 0.0 {
        half_extent * SEA_ZOOM_REACH
    } else {
        0.0
    }
}

/// One notch past the foot's far end: out (`clicks` < 0) or in (> 0) by the ratio, within [foot_far, far].
pub fn sea_zoom_step(distance: f64, clicks: f64, foot_far: f64, far: f64) -> f64 {
    let d = distance * pow(SEA_ZOOM_RATIO, -clicks);
    min(far, max(foot_far, d))
}
