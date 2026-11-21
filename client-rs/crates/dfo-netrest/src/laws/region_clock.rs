//! `src/net/regionClockLaw.js`: the regions' clock and their prosperity. A tick is a UTC day; the account service keeps the
//! state, and the town card reads the region's term.

use crate::js::{is_safe_integer, jsmath, to_int32};

/// `src/net/regionClockLaw.js` REGION_CLOCK_REGIONS: regions 0..70.
pub const REGION_CLOCK_REGIONS: f64 = 71.0;
/// `src/net/regionClockLaw.js` REGION_ACTS_SETTLE_DAYS.
pub const REGION_ACTS_SETTLE_DAYS: f64 = 3.0;
/// `src/net/regionClockLaw.js` REGION_CLOCK_TURN: the regions the rotation steps a tick.
pub const REGION_CLOCK_TURN: f64 = 2.0;
/// `src/net/regionClockLaw.js` REGION_CLOCK_MAX_LAG.
pub const REGION_CLOCK_MAX_LAG: f64 = 36.0;
/// `src/net/regionClockLaw.js` REGION_HALF_DAYS.
pub const REGION_HALF_DAYS: f64 = 4.0;
/// `src/net/regionClockLaw.js` REGION_IMPULSE_MAX.
pub const REGION_IMPULSE_MAX: f64 = 2000.0;
/// `src/net/regionClockLaw.js` REGION_PROSPERITY_MAX.
pub const REGION_PROSPERITY_MAX: f64 = 16000.0;
/// `src/net/regionClockLaw.js` REGION_TERM_MAX.
pub const REGION_TERM_MAX: f64 = 6.0;
/// `src/net/regionClockLaw.js` REGION_TERM_HALF.
pub const REGION_TERM_HALF: f64 = 600.0;

/// `src/net/regionClockLaw.js` `regionClockOk(r)`: a region's number.
pub fn region_clock_ok(r: f64) -> bool {
    is_safe_integer(r) && (0.0..REGION_CLOCK_REGIONS).contains(&r)
}

/// `src/net/regionClockLaw.js` `regionClockDue(resident, cursor)`: the regions a tick steps, ascending, and the cursor after.
pub fn region_clock_due(resident: &[f64], cursor: f64) -> (Vec<f64>, f64) {
    let mut due: Vec<f64> = Vec::new();
    // a Set's SameValueZero: -0 is 0, NaN is NaN
    let mut add = |x: f64| {
        if !due.iter().any(|d| *d == x || (d.is_nan() && x.is_nan())) {
            due.push(if x == 0.0 { 0.0 } else { x });
        }
    };
    for r in resident {
        if region_clock_ok(*r) {
            add(*r);
        }
    }
    let c = ((cursor % REGION_CLOCK_REGIONS) + REGION_CLOCK_REGIONS) % REGION_CLOCK_REGIONS;
    for i in 0..2 {
        add((c + f64::from(i)) % REGION_CLOCK_REGIONS);
    }
    dfo_js::sort_by(&mut due, |a, b| a - b);
    (due, (c + REGION_CLOCK_TURN) % REGION_CLOCK_REGIONS)
}

/// `src/net/regionClockLaw.js` `halvedToward0(v, n)`: halved toward nothing the same either side.
pub fn halved_toward0(v: f64, n: f64) -> f64 {
    let k = (to_int32(jsmath::min(31.0, jsmath::max(0.0, n))) & 31) as u32;
    if v < 0.0 {
        0.0 - f64::from(to_int32(-v) >> k)
    } else {
        f64::from(to_int32(v) >> k)
    }
}

/// `src/net/regionClockLaw.js` `regionImpulse(acts)`: one day's acts as the prosperity they add (`acts` already `Number()`).
pub fn region_impulse(acts: f64) -> f64 {
    let n = jsmath::floor(acts);
    if n > 0.0 {
        jsmath::min(REGION_IMPULSE_MAX, n)
    } else {
        0.0
    }
}

/// `src/net/regionClockLaw.js` `regionHalvings(from, to)`: the multiples of REGION_HALF_DAYS in (from, to].
pub fn region_halvings(from: f64, to: f64) -> f64 {
    if to > from {
        jsmath::floor(to / REGION_HALF_DAYS) - jsmath::floor(from / REGION_HALF_DAYS)
    } else {
        0.0
    }
}

/// `src/net/regionClockLaw.js` `regionProsperityStep(v, tick, impulse)`.
pub fn region_prosperity_step(v: f64, tick: f64, impulse: f64) -> f64 {
    let h = if tick % REGION_HALF_DAYS == 0.0 { 1.0 } else { 0.0 };
    jsmath::min(REGION_PROSPERITY_MAX, halved_toward0(v, h) + region_impulse(impulse))
}

/// `src/net/regionClockLaw.js` `regionProsperityStepTo(v, from, to, impulseOf)`: a day at a time, or the closed form where
/// nothing is added.
pub fn region_prosperity_step_to(v: f64, from: f64, to: f64, impulse_of: Option<&dyn Fn(f64) -> f64>) -> f64 {
    let Some(of) = impulse_of else { return region_prosperity_at(v, from, to) };
    let mut s = v;
    let mut t = from + 1.0;
    while t <= to {
        s = region_prosperity_step(s, t, of(t));
        t += 1.0;
    }
    s
}

/// `src/net/regionClockLaw.js` `regionProsperityAt(v, from, to)`.
pub fn region_prosperity_at(v: f64, from: f64, to: f64) -> f64 {
    let kept = jsmath::min(REGION_PROSPERITY_MAX, jsmath::max(0.0, f64::from(to_int32(v))));
    halved_toward0(kept, region_halvings(from, to))
}

/// `src/net/regionClockLaw.js` `regionTermOf(v)`: what a region's prosperity adds to a town's (`v` already `Number()`).
pub fn region_term_of(v: f64) -> f64 {
    if v > 0.0 && v.is_finite() {
        let m = jsmath::min(v, REGION_PROSPERITY_MAX);
        jsmath::floor((REGION_TERM_MAX * m) / (m + REGION_TERM_HALF))
    } else {
        0.0
    }
}
