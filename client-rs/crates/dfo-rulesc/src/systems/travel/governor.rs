//! src/systems/travel/travelGovernor.js: the Overworld's load governor - the clock's rate is held down while the ground in the
//! view is still being built and climbs back when it is clean; with owed pixels the rate is capped so the traveller
//! always has a lead of real seconds before the nearest one. Also the view's reach over flat ground.
//!
//! Full paths of the JS this module ports: `src/systems/travel/travelGovernor.js`.

use crate::js::jsmath::{hypot2, tan};
use crate::js::{max, min};

/// How long unbuilt ground may stand in the view before the ceiling halves (s, real time).
pub const TV_GOV_HOLD_S: f64 = 0.25;
/// After a cut, how long the hole must stay before the next cut (s).
pub const TV_GOV_SETTLE_S: f64 = 2.0;
/// How long the view must stay clean before the ceiling climbs a step (s).
pub const TV_GOV_CLEAR_S: f64 = 4.0;
/// A climb's step.
pub const TV_GOV_STEP: f64 = 5.0;
/// The floor: walking pace.
pub const TV_GOV_FLOOR: f64 = 1.0;
/// Real seconds the traveller always has before the nearest owed pixel.
pub const TV_GOV_LEAD_S: f64 = 4.0;
const PIXEL_N: f64 = 32768.0;
const N_PER_M: f64 = PIXEL_N / 819.2;

/// `stepDown(n)`: down to a multiple of TV_GOV_STEP, never under the floor.
pub fn step_down(n: f64) -> f64 {
    max(TV_GOV_FLOOR, (n / TV_GOV_STEP).floor() * TV_GOV_STEP)
}

/// `createLoadGovernor({ max })`: the ceiling and its timers.
#[derive(Clone, Debug, PartialEq)]
pub struct LoadGovernor {
    pub max: f64,
    pub ceiling: f64,
    dirty: f64,
    clear: f64,
    settling: bool,
}

/// One frame's facts for [`LoadGovernor::step`].
#[derive(Clone, Debug, PartialEq)]
pub struct GovFrame<'a> {
    /// Pixels in the view's reach not yet built.
    pub unbuilt: f64,
    /// The spinner's rate.
    pub requested: f64,
    /// The pixels the stream still owes (`[x, y]`), when the host counts them.
    pub owed: Option<&'a [[f64; 2]]>,
    /// The traveller's feet (native x, z).
    pub feet: Option<(f64, f64)>,
    pub speed_mps: f64,
}

impl Default for GovFrame<'_> {
    fn default() -> Self {
        GovFrame { unbuilt: 0.0, requested: 1.0, owed: None, feet: None, speed_mps: 0.0 }
    }
}

impl LoadGovernor {
    /// A governor with its ceiling at `max` (src/systems/timeScale.js MAX_TIME_SCALE, 100 by default).
    pub fn new(max: f64) -> Self {
        LoadGovernor { max, ceiling: max, dirty: 0.0, clear: 0.0, settling: false }
    }

    /// `step(dt, frame)`: `dt` real seconds; the rate the clock may run at.
    pub fn step(&mut self, dt: f64, q: &GovFrame) -> f64 {
        let want = max(TV_GOV_FLOOR, q.requested);
        if let Some(owed) = q.owed {
            self.reset();
            return min(want, lead_cap(owed_metres(q.feet, owed), q.speed_mps, TV_GOV_LEAD_S));
        }
        if q.unbuilt > 0.0 {
            self.clear = 0.0;
            self.dirty += dt;
            if self.dirty >= (if self.settling { TV_GOV_SETTLE_S } else { TV_GOV_HOLD_S }) {
                if want > TV_GOV_FLOOR {
                    self.ceiling = step_down(min(self.ceiling, want) / 2.0);
                    self.settling = true;
                }
                self.dirty = 0.0;
            }
        } else {
            self.dirty = 0.0;
            if self.ceiling < self.max {
                self.clear += dt;
                if self.clear >= TV_GOV_CLEAR_S {
                    self.ceiling = min(self.max, (self.ceiling / TV_GOV_STEP).floor() * TV_GOV_STEP + TV_GOV_STEP);
                    self.clear = 0.0;
                    self.settling = false;
                }
            }
        }
        min(want, self.ceiling)
    }

    /// `reset()`: a new journey, or the view gone - the ceiling forgets.
    pub fn reset(&mut self) {
        self.ceiling = self.max;
        self.dirty = 0.0;
        self.clear = 0.0;
        self.settling = false;
    }
}

/// `viewReach({ height, pitch, fovY, back, far })`: how far off the picture's top edge meets flat ground (m).
pub fn view_reach(height: f64, pitch: f64, fov_y: f64, back: f64, far: f64) -> f64 {
    let top = pitch + fov_y / 2.0;
    if top >= -1e-3 {
        return far;
    }
    min(far, height / tan(-top) - back)
}

/// `unbuiltAround(center, radius, isBuilt, out)`: the pixels within `radius` (Chebyshev) not built, counted, and
/// each pushed to `out` (emptied first) when given.
pub fn unbuilt_around(
    center: (f64, f64),
    radius: f64,
    is_built: &dyn Fn(f64, f64) -> bool,
    mut out: Option<&mut Vec<[f64; 2]>>,
) -> u32 {
    if let Some(o) = out.as_deref_mut() {
        o.clear();
    }
    let mut n = 0;
    let mut y = center.1 - radius;
    while y <= center.1 + radius {
        let mut x = center.0 - radius;
        while x <= center.0 + radius {
            if !is_built(x, y) {
                n += 1;
                if let Some(o) = out.as_deref_mut() {
                    o.push([x, y]);
                }
            }
            x += 1.0;
        }
        y += 1.0;
    }
    n
}

/// `owedMetres(feet, owed)`: metres from the feet to the nearest owed pixel's square (0 inside one, or with no
/// feet; infinity with none owed). BAY-OWN: the pixel's rows as streamingWorld counts them (499 - y).
pub fn owed_metres(feet: Option<(f64, f64)>, owed: &[[f64; 2]]) -> f64 {
    if owed.is_empty() {
        return f64::INFINITY;
    }
    let Some((fx, fz)) = feet else { return 0.0 };
    let mut best = f64::INFINITY;
    for [x, y] in owed {
        let (x0, z0) = (x * PIXEL_N, (499.0 - y) * PIXEL_N);
        let dx = max(max(x0 - fx, 0.0), fx - (x0 + PIXEL_N));
        let dz = max(max(z0 - fz, 0.0), fz - (z0 + PIXEL_N));
        best = min(best, hypot2(dx, dz));
    }
    best / N_PER_M
}

/// `travellerPace(player, boat)`: the walking motor's pace, or the boat's way where it is more.
pub fn traveller_pace(player_speed: Option<f64>, boat_way: f64) -> f64 {
    max(player_speed.unwrap_or(0.0), if boat_way.is_nan() { 0.0 } else { boat_way })
}

/// `leadCap(metres, speedMps, leadS)`: the highest rate on the spinner's ladder at which `metres` takes `lead_s`
/// real seconds or more; infinity with no owed pixel or no pace.
pub fn lead_cap(metres: f64, speed_mps: f64, lead_s: f64) -> f64 {
    if !metres.is_finite() || speed_mps.is_nan() || speed_mps <= 0.0 {
        return f64::INFINITY;
    }
    let n = metres / (speed_mps * lead_s);
    if n >= TV_GOV_STEP {
        (n / TV_GOV_STEP).floor() * TV_GOV_STEP
    } else {
        max(TV_GOV_FLOOR, n.floor())
    }
}
