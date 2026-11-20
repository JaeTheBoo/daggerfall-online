//! The regions' clock and their prosperity (`src/net/regionClockLaw.js`): which regions a daily tick steps, and a
//! region's prosperity stepped a day at a time. TAMRIEL-WIDE: regions 0..70.

/// `src/net/regionClockLaw.js REGION_CLOCK_REGIONS`.
pub const REGION_CLOCK_REGIONS: f64 = 71.0;
/// `src/net/regionClockLaw.js REGION_ACTS_SETTLE_DAYS`.
pub const REGION_ACTS_SETTLE_DAYS: f64 = 3.0;
/// `src/net/regionClockLaw.js REGION_CLOCK_TURN`.
pub const REGION_CLOCK_TURN: f64 = 2.0;
/// `src/net/regionClockLaw.js REGION_CLOCK_MAX_LAG`: `ceil(71 / 2)`.
pub const REGION_CLOCK_MAX_LAG: f64 = 36.0;
/// `src/net/regionClockLaw.js REGION_HALF_DAYS`.
pub const REGION_HALF_DAYS: f64 = 4.0;
/// `src/net/regionClockLaw.js REGION_IMPULSE_MAX`.
pub const REGION_IMPULSE_MAX: f64 = 2000.0;
/// `src/net/regionClockLaw.js REGION_PROSPERITY_MAX`.
pub const REGION_PROSPERITY_MAX: f64 = 16000.0;
/// `src/net/regionClockLaw.js REGION_TERM_MAX`.
pub const REGION_TERM_MAX: f64 = 6.0;
/// `src/net/regionClockLaw.js REGION_TERM_HALF`.
pub const REGION_TERM_HALF: f64 = 600.0;

use crate::js::{is_safe_integer, to_int32, to_uint32};

/// `src/net/regionClockLaw.js regionClockOk`: a region's number.
pub fn region_clock_ok(r: Option<f64>) -> bool {
    r.is_some_and(|r| is_safe_integer(r) && (0.0..REGION_CLOCK_REGIONS).contains(&r))
}

/// `src/net/regionClockLaw.js regionClockDue`: the regions a tick steps, ascending, and the cursor after.
pub fn region_clock_due(resident: &[Option<f64>], cursor: f64) -> (Vec<f64>, f64) {
    let mut due: Vec<f64> = Vec::new();
    let mut add = |x: f64| {
        if !due.iter().any(|d| *d == x || (d.is_nan() && x.is_nan())) {
            due.push(x);
        }
    };
    for r in resident.iter().copied() {
        if region_clock_ok(r) {
            add(r.unwrap_or_default());
        }
    }
    let c = ((cursor % REGION_CLOCK_REGIONS) + REGION_CLOCK_REGIONS) % REGION_CLOCK_REGIONS;
    let mut i = 0.0;
    while i < REGION_CLOCK_TURN {
        add((c + i) % REGION_CLOCK_REGIONS);
        i += 1.0;
    }
    dfo_js::sort_by(&mut due, |a, b| a - b);
    (due, (c + REGION_CLOCK_TURN) % REGION_CLOCK_REGIONS)
}

/// `src/net/regionClockLaw.js halvedToward0`: `n` halvings toward nothing, the same either side.
pub fn halved_toward0(v: f64, n: f64) -> f64 {
    let k = if n.is_nan() { f64::NAN } else { n.clamp(0.0, 31.0) };
    let k = to_uint32(k) & 31;
    if v < 0.0 {
        let x = f64::from(to_int32(-v) >> k);
        0.0 - x
    } else {
        f64::from(to_int32(v) >> k)
    }
}

/// `src/net/regionClockLaw.js regionImpulse`: one day's acts as the prosperity they add.
pub fn region_impulse(acts: f64) -> f64 {
    let n = acts.floor();
    if n > 0.0 {
        n.min(REGION_IMPULSE_MAX)
    } else {
        0.0
    }
}

/// `src/net/regionClockLaw.js regionHalvings`: the multiples of `REGION_HALF_DAYS` in `(from, to]`.
pub fn region_halvings(from: f64, to: f64) -> f64 {
    if to > from {
        (to / REGION_HALF_DAYS).floor() - (from / REGION_HALF_DAYS).floor()
    } else {
        0.0
    }
}

/// `src/net/regionClockLaw.js regionProsperityStep`: halved on its day, then the tick's acts added.
pub fn region_prosperity_step(v: f64, tick: f64, impulse: f64) -> f64 {
    let half = if tick % REGION_HALF_DAYS == 0.0 { 1.0 } else { 0.0 };
    REGION_PROSPERITY_MAX.min(halved_toward0(v, half) + region_impulse(impulse))
}

/// `src/net/regionClockLaw.js regionProsperityAt`: kept at `v` on `from`, nothing added since.
pub fn region_prosperity_at(v: f64, from: f64, to: f64) -> f64 {
    let x = f64::from(to_int32(v)).clamp(0.0, REGION_PROSPERITY_MAX);
    halved_toward0(x, region_halvings(from, to))
}

/// `src/net/regionClockLaw.js regionProsperityStepTo`: stepped a day at a time (`impulse_of(t)` the acts tick `t` adds); with
/// none, the closed form.
pub fn region_prosperity_step_to(v: f64, from: f64, to: f64, impulse_of: Option<&dyn Fn(f64) -> f64>) -> f64 {
    let Some(f) = impulse_of else { return region_prosperity_at(v, from, to) };
    let mut s = v;
    let mut t = from + 1.0;
    while t <= to {
        s = region_prosperity_step(s, t, f(t));
        t += 1.0;
    }
    s
}

/// `src/net/regionClockLaw.js regionTermOf`: what a region's prosperity adds to a town's.
pub fn region_term_of(v: f64) -> f64 {
    if v > 0.0 && v.is_finite() {
        let m = v.min(REGION_PROSPERITY_MAX);
        ((REGION_TERM_MAX * m) / (m + REGION_TERM_HALF)).floor()
    } else {
        0.0
    }
}
