//! The travel view's horizon (src/scenes/travelHorizon.js): the fog's end and the lens's planes eased out as the view
//! rises, so the land the far ring shows is not hazed or clipped, and how far a click on the land may reach.

/// src/render/farRing.js RING_RIM_END: the haze's end under the view, metres from the traveller.
pub const TV_HAZE_END: f64 = 28016.64;
/// The world lens's far plane on the ground, and the planes under the view.
pub const WORLD_FAR: f64 = 6000.0;
pub const TV_LENS_NEAR: f64 = 2.0;
pub const TV_LENS_FAR: f64 = 12000.0;
/// A ground pick's reach under the view.
pub const TV_PICK_REACH: f64 = TV_HAZE_END;

/// viewShare: how far up the view stands, 0 on the ground to 1 risen (the eye's smoothstep of its blend).
pub fn view_share(blend: Option<f64>) -> f64 {
    blend.map_or(0.0, |b| {
        let x = b.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    })
}

/// horizonFog: a linear fog row's end run out toward TV_HAZE_END by the view's share; any other row unchanged.
/// Answers the row's end.
pub fn horizon_fog_end(linear: bool, end: f64, blend: Option<f64>) -> f64 {
    let s = view_share(blend);
    if s <= 0.0 || !linear || end >= TV_HAZE_END {
        return end;
    }
    end + (TV_HAZE_END - end) * s
}

/// horizonPlanes: the lens's [near, far], eased under the view toward TV_LENS_NEAR (never nearer than the frame's own)
/// and TV_LENS_FAR.
pub fn horizon_planes(near: f64, blend: Option<f64>) -> [f64; 2] {
    let s = view_share(blend);
    if s <= 0.0 {
        return [near, WORLD_FAR];
    }
    [near.max(near + (TV_LENS_NEAR - near) * s), WORLD_FAR + (TV_LENS_FAR - WORLD_FAR) * s]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eases_with_the_view() {
        assert_eq!(view_share(None), 0.0);
        assert_eq!(view_share(Some(0.5)), 0.5);
        assert_eq!(horizon_fog_end(true, 1000.0, None), 1000.0);
        assert_eq!(horizon_fog_end(false, 1000.0, Some(1.0)), 1000.0);
        assert_eq!(horizon_fog_end(true, 1000.0, Some(1.0)), TV_HAZE_END);
        assert_eq!(horizon_planes(0.2, None), [0.2, 6000.0]);
        assert_eq!(horizon_planes(0.2, Some(1.0)), [2.0, 12000.0]);
        assert_eq!(horizon_planes(5.0, Some(0.5)), [5.0, 9000.0]);
    }
}
