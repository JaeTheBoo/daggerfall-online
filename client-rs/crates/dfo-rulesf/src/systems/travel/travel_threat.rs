//! The journey slowing as enemies close (`src/systems/travel/travelThreat.js`): the metres along the way to a
//! threat's reach, the cap on the time scale that keeps a warning of real seconds before it, the old spinner's ladder,
//! and the near-enemy pace. `JOURNEY_FOE_PACE` is dfo-wire `gs`. The player's near-enemy dial (src/systems/travel/travelPace.js
//! `paceNow('foe')`) is handed in. The cap only slows the page's own clock; no outcome rides on it.

use dfo_motor::jsmath::{floor, hypot2, sqrt};

/// `THREAT_WARN_S`: real seconds of warning before an enemy's reach.
pub const THREAT_WARN_S: f64 = 0.6;
/// `JOURNEY_FOE_PACE`: the near-enemies pace when the dial says nothing.
pub const JOURNEY_FOE_PACE: f64 = 5.0;

/// `metresToReach(dx, dz, reach, heading)`: metres along the way before (dx, dz) is within `reach`; 0 inside unless
/// the way leads out; infinity when the way passes it by or it is behind; with no way, the straight distance.
pub fn metres_to_reach(dx: f64, dz: f64, reach: f64, heading: Option<(f64, f64)>) -> f64 {
    let d = hypot2(dx, dz);
    let Some((hx, hz)) = heading else { return dfo_js::max(0.0, d - reach) };
    let along = dx * hx + dz * hz;
    if d <= reach {
        return if along >= 0.0 { 0.0 } else { f64::INFINITY };
    }
    let disc = along * along - (d * d - reach * reach);
    if disc < 0.0 {
        return f64::INFINITY;
    }
    let enter = along - sqrt(disc);
    if enter >= 0.0 {
        enter
    } else {
        f64::INFINITY
    }
}

/// `threatStep(n)`: 1, 2, 3, 4, 5, then fives; never under 1.
pub fn threat_step(n: f64) -> f64 {
    if n >= 5.0 {
        floor(n / 5.0) * 5.0
    } else {
        dfo_js::max(1.0, floor(n))
    }
}

/// `foePaced(cap, want)`: the cap floored at the near-enemies pace (`foe_dial`, else 5), never over the ask.
pub fn foe_paced(cap: f64, want: f64, foe_dial: Option<f64>) -> f64 {
    dfo_js::min(want, dfo_js::max(cap, foe_dial.unwrap_or(JOURNEY_FOE_PACE)))
}

/// One threat near the traveller.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Threat {
    pub dx: f64,
    pub dz: f64,
    pub reach: f64,
    /// It closes from any side.
    pub chasing: bool,
    /// Its own pace toward the traveller.
    pub mps: f64,
    /// The ring inside which it holds the clock to x1.
    pub holds: f64,
}

/// `threatCap`'s answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cap {
    /// The highest time scale allowed (infinity when nothing near asks for less).
    pub cap: f64,
    /// The nearest threat's index.
    pub threat: Option<usize>,
    pub metres: f64,
    /// The traveller stands inside a threat's hold.
    pub held: bool,
}

/// `foeRate(foes, want)`: x1 inside a hold, else the near-enemies pace; no cap answer reads as no cap.
pub fn foe_rate(foes: Option<&Cap>, want: f64, foe_dial: Option<f64>) -> f64 {
    match foes {
        Some(c) if c.held => dfo_js::min(1.0, want),
        _ => foe_paced(foes.map_or(f64::INFINITY, |c| c.cap), want, foe_dial),
    }
}

/// `threatCap({threats, heading, speedMps, warnS})`: the highest time scale at which the traveller takes `warn_s` real
/// seconds or more to reach the nearest enemy's reach along the way.
pub fn threat_cap(threats: &[Threat], heading: Option<(f64, f64)>, speed_mps: f64, warn_s: f64) -> Cap {
    let held = threats.iter().any(|t| t.holds > 0.0 && hypot2(t.dx, t.dz) <= t.holds);
    let none = Cap { cap: f64::INFINITY, threat: None, metres: f64::INFINITY, held };
    if speed_mps <= 0.0 || speed_mps.is_nan() {
        return none;
    }
    let (mut best, mut near, mut rate) = (f64::INFINITY, None, 0.0);
    for (i, t) in threats.iter().enumerate() {
        let m = if t.chasing {
            dfo_js::max(0.0, hypot2(t.dx, t.dz) - t.reach)
        } else {
            metres_to_reach(t.dx, t.dz, t.reach, heading)
        };
        let closing = speed_mps + if t.mps > 0.0 { t.mps } else { 0.0 };
        if !m.is_finite() {
            continue;
        }
        let r = m / (warn_s * closing);
        if near.is_none() || r < rate {
            rate = r;
            best = m;
            near = Some(i);
        }
    }
    match near {
        None => none,
        Some(_) => Cap { cap: threat_step(rate), threat: near, metres: best, held },
    }
}
