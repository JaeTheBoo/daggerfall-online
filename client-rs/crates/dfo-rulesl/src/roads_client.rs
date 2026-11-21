//! The roads past the Bay's client rules (src/world/tamrielRoadsClient.js): how many workers build at once, the
//! landing's budget, the deaths it bears, and `near`'s order of the regions still to build. The workers, the cache and
//! the landing themselves are the app's plumbing.

use dfo_motor::jsmath::{hypot2, max, min};

/// How long the cache's hits land a task at most (ms).
pub const LAND_BUDGET_MS: f64 = 8.0;
/// How many dead workers are replaced before the page's own thread builds.
pub const WORKER_DEATHS: u32 = 4;

/// `roadsWorkerCount`: the cores the page can spare less two, one to four (no cores told: four).
pub fn roads_worker_count(cores: Option<f64>) -> f64 {
    max(1.0, min(4.0, cores.unwrap_or(4.0) - 2.0))
}

/// `near`: the regions still to build (each its core's `[x0, y0, x1, y1]`) ordered nearest pixel (x, y) first by the
/// core's centre; ties keep their order.
pub fn near_order<T>(queue: &mut [T], core: impl Fn(&T) -> [f64; 4], x: f64, y: f64) {
    let d = |r: &T| {
        let [x0, y0, x1, y1] = core(r);
        hypot2((x0 + x1) / 2.0 - x, (y0 + y1) / 2.0 - y)
    };
    queue.sort_by(|a, b| d(a).total_cmp(&d(b)));
}
