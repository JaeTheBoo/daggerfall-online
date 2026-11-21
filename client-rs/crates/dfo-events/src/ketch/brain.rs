//! The voyage's numbers the page and the delves read, ported from `src/net/ketch/ketchBrain.js`: the Watch's waves,
//! the cells' and spiders' clocks, the wire's first numbers, the least crossing times and the raise. The voyage's
//! brain (`newVoyage`, `stepVoyage`, `voyageWord`, ...) runs on the relay and is not here.

use super::deck::{KT_COURSE_START, KT_GANGWAY, KT_LIFT};
use super::kit::int32;
use super::law::KT_CREW_MAX;
use crate::js::JsMath;

pub const KT_WATCH_WAIT_MS: f64 = 12_000.0;
pub const KT_WAVE_GAP_MS: f64 = 3000.0;
pub const KT_RISE_MS: f64 = 1200.0;
pub const KT_DOWN_KEEP_MS: f64 = 3000.0;
pub const KT_CELL_LIES_MS: f64 = 15_000.0;
pub const KT_CRADLE_BACK_MS: f64 = 28_000.0;
pub const KT_BRIDGE_CRADLE_BACK_MS: f64 = 12_000.0;
pub const KT_SPIDER_EVERY_MS: f64 = 6000.0;
pub const KT_SPIDERS_AT_ONCE: f64 = 2.0;
pub const KT_BRIDGE_CRADLE0: f64 = 10.0;
pub const KT_RESONATOR0: f64 = 10.0;
pub const KT_BODY_ID0: f64 = 1000.0;
pub const KT_BLOW_ID0: f64 = 500_000.0;
pub const KT_POSE_FRESH_MS: f64 = 25_000.0;
/// The fastest a body runs (m/s), the pace a cell's carrier keeps, and the slack every least time allows.
pub const KT_FAST_RUN_MPS: f64 = ((100.0 + 150.0) / 39.5) * (1.35 + 100.0 / 200.0) * 1.1;
pub const KT_CARRY_PACE: f64 = 0.72;
pub const KT_STEP_SLACK: f64 = 0.15;
const STEP_SPARE_M: f64 = 2.0;
pub const KT_DOWN_MS: f64 = 60_000.0;
pub const KT_REZ_REACH_M: f64 = 10.0;
pub const KT_REZ_PCT: f64 = 0.3;
pub const KT_PLACE_KEEP_MS: f64 = 5.0 * 60_000.0;

/// A wave of the Watch: how many spheres, sentries and captains.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct WatchWave {
    pub sphere: f64,
    pub sentry: f64,
    pub captain: f64,
}

/// Wave `w` of the Watch for a crew of `n`.
pub fn watch_wave(w: f64, n: f64) -> WatchWave {
    let c = int32(n).clamp(1.0, KT_CREW_MAX);
    let ww = |sphere, sentry, captain| WatchWave { sphere, sentry, captain };
    if w == 1.0 {
        ww(3.0 + c, 0.0, 0.0)
    } else if w == 2.0 {
        ww(2.0 + (c / 2.0).ceil(), 1.0 + (c / 3.0).floor(), 0.0)
    } else if w == 3.0 {
        ww(2.0 + c, 1.0 + (c / 3.0).ceil(), 0.0)
    } else if w == 4.0 {
        ww(1.0 + (c / 2.0).ceil(), 2.0 + (c / 2.0).floor(), 0.0)
    } else {
        ww(1.0 + (c / 2.0).ceil(), 1.0, 1.0)
    }
}

/// The most spiders the vents keep out for a crew of `n`.
pub fn spiders_max_for(n: f64) -> f64 {
    5.0 + int32(n).clamp(1.0, KT_CREW_MAX)
}

/// The least time (ms) a body takes over `d` metres, carrying a cell or not.
pub fn kt_least_ms(d: f64, carrying: bool) -> f64 {
    ((d - STEP_SPARE_M).js_max(0.0) / (KT_FAST_RUN_MPS * if carrying { KT_CARRY_PACE } else { 1.0 }))
        * (1.0 - KT_STEP_SLACK)
        * 1000.0
}

/// The Sailwalk's least crossing, its top to the gangway's head.
pub fn kt_cross_least_ms() -> f64 {
    kt_least_ms(KT_GANGWAY.az - KT_COURSE_START.2, false)
}
/// The least from the engine fed to the bridge: the mast-lift's rise, then the crossing.
pub fn kt_sailwalk_least_ms() -> f64 {
    KT_LIFT.rise * 1000.0 * (1.0 - KT_STEP_SLACK) + kt_cross_least_ms()
}
