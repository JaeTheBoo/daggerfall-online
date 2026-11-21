//! The sea by night and the watch kept (src/systems/naval/shipWatch.js): the crew's sleeping hours, who runs dark, and
//! a far ship's lanterns. `watchCount` and `nightSight` are dfo-sea's (`crew::watch_count`, `captain::night_sight`).
// The JS's own shape: `!(a >= b)` is true for a NaN where `a < b` is not.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::manual_range_contains)]

use dfo_motor::jsmath::{max, min};
pub use dfo_sea::captain::night_sight;
pub use dfo_sea::crew::watch_count;

/// The crew's sleeping hours (the world's hour, 0-23): from SLEEP_FROM_HOUR to before SLEEP_TO_HOUR.
pub const SLEEP_FROM_HOUR: f64 = 22.0;
pub const SLEEP_TO_HOUR: f64 = 5.0;
/// By night a lit ship is seen no farther than this (m), a dark one than NIGHT_DARK_SIGHT.
pub const NIGHT_LIT_SIGHT: f64 = 650.0;
pub const NIGHT_DARK_SIGHT: f64 = 220.0;
/// A far ship's lanterns: drawn from LAMP_NEAR_M, whole by LAMP_NEAR_M + LAMP_FADE_M.
pub const LAMP_NEAR_M: f64 = 45.0;
pub const LAMP_FADE_M: f64 = 45.0;
pub const LAMP_MIN_M: f64 = 0.5;
pub const LAMP_ANGLE: f64 = 0.004;
pub const LAMP_MAX: usize = 4;
pub const LAMP_COLOR: [f64; 3] = [1.0, 0.62, 0.22];

/// Whether a crew sleeps at `hour`, but its watch (`asleepHour`).
pub fn asleep_hour(hour: f64) -> bool {
    hour.is_finite() && (hour >= SLEEP_FROM_HOUR || hour < SLEEP_TO_HOUR)
}

/// Whether a ship sails with her lanterns out tonight (`runsDark`): a pirate afloat, or a merchantman fleeing.
pub fn runs_dark(faction: Option<&str>, mode: Option<&str>, afloat: bool) -> bool {
    if !afloat {
        return false;
    }
    if faction == Some("pirate") {
        return true;
    }
    faction == Some("merchant") && mode == Some("flee")
}

/// A lamp's size (m) at `dist` (m) from the eye (`lampSize`).
pub fn lamp_size(dist: f64) -> f64 {
    max(LAMP_MIN_M, dist * LAMP_ANGLE)
}

/// A lamp's strength (0..1) at `dist` (`lampAlpha`).
pub fn lamp_alpha(dist: f64) -> f64 {
    min(1.0, max(0.0, (dist - LAMP_NEAR_M) / LAMP_FADE_M))
}

/// Up to LAMP_MAX of `points`, spread along the list: the first, the last and between (`lampPoints`).
pub fn lamp_points<T: Clone>(points: &[T]) -> Vec<T> {
    if points.len() <= LAMP_MAX {
        return points.to_vec();
    }
    let last = (points.len() - 1) as f64;
    (0..LAMP_MAX)
        .filter_map(|k| points.get(crate::js::round(k as f64 * last / (LAMP_MAX - 1) as f64) as usize).cloned())
        .collect()
}
