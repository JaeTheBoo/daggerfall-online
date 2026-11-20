//! `src/world/ketch/ketchPose.js`: how the ketch's moving things stand at a moment, for the eye. The gallery hammers'
//! heads (resting, hauled up, raised and slammed down to their landing), the steam lanes' and arc-coils' bursts and
//! their warnings, and a deck section's drop and rise (its shudder before it goes, its fall, its climb back).
//!
//! The timings and each hammer's phase are the deck's law (src/net/ketch/ketchDeck.js, the rules thread's): they come in
//! as `Cycle`s and a phase.

use crate::makers::js::sin;
use crate::makers::js::PI;

/// A hazard's cycle (KT_HAMMER, KT_STEAM, KT_ARCS): its length (s), its warning and its live time (ms).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cycle {
    pub cycle: f64,
    pub wu: f64,
    pub sp: f64,
}

/// KT_HAMMER_POSE over the gallery's floor `gallery_y`: the head's rest, top and floor heights, the slam's time and
/// the haul's (s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HammerPose {
    pub rest: f64,
    pub top: f64,
    pub floor: f64,
    pub slam: f64,
    pub haul: f64,
}
impl HammerPose {
    pub fn over(gallery_y: f64) -> Self {
        Self { rest: gallery_y + 3.0, top: gallery_y + 4.3, floor: gallery_y + 0.02, slam: 0.12, haul: 0.7 }
    }
}

fn ease(k: f64) -> f64 {
    let x = k.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
fn wrap(t: f64, c: f64) -> f64 {
    ((t % c) + c) % c
}

/// hammerHeadY: a hammer's head's height at `t` (s), its phase `phase` (src/net/ketch/ketchDeck.js hammerPhase).
pub fn hammer_head_y(h: Cycle, p: HammerPose, phase: f64, t: f64) -> f64 {
    let (c, sp, wu) = (h.cycle, h.sp / 1000.0, h.wu / 1000.0);
    let u = wrap(t - phase, c);
    if u < sp {
        return p.floor;
    }
    if u < sp + p.haul {
        return p.floor + (p.rest - p.floor) * ease((u - sp) / p.haul);
    }
    if u < c - wu {
        return p.rest;
    }
    if u < c - p.slam {
        return p.rest + (p.top - p.rest) * ease((u - (c - wu)) / (wu - p.slam));
    }
    p.top + (p.floor - p.top) * ((u - (c - p.slam)) / p.slam).powi(2)
}

/// The two kinds of bursting hazard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hazard {
    Steam,
    Arc,
}

/// hazardPhase: hazard `j`'s phase in its cycle (steam lanes half a cycle apart, coils a third).
pub fn hazard_phase(kind: Hazard, h: Cycle, j: u32) -> f64 {
    match kind {
        Hazard::Steam => (j as f64 * h.cycle) / 2.0,
        Hazard::Arc => (j as f64 * h.cycle) / 3.0,
    }
}

/// A hazard's state: live, warning (and how far through its warning), or quiet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HazardState {
    pub live: bool,
    pub warn: bool,
    pub k: f64,
}
/// hazardState: hazard `j` of `kind` (its cycle `h`) at `t` (s).
pub fn hazard_state(kind: Hazard, h: Cycle, j: u32, t: f64) -> HazardState {
    let u = wrap(t - hazard_phase(kind, h, j), h.cycle);
    let (sp, wu) = (h.sp / 1000.0, h.wu / 1000.0);
    if u < sp {
        HazardState { live: true, warn: false, k: 1.0 }
    } else if u >= h.cycle - wu {
        HazardState { live: false, warn: true, k: (u - (h.cycle - wu)) / wu }
    } else {
        HazardState::default()
    }
}
/// hazardStrike: which burst of hazard `j` it is at `t`.
pub fn hazard_strike(kind: Hazard, h: Cycle, j: u32, t: f64) -> f64 {
    ((t - hazard_phase(kind, h, j)) / h.cycle).floor()
}

/// KT_SECTION_DROP: how far a dropped section falls before it is hidden, its fall's gravity, its shudder.
pub const SECTION_SEEN: f64 = 60.0;
pub const SECTION_G: f64 = 14.0;
pub const SECTION_SHUDDER: f64 = 0.06;
pub const KT_SECTION_RISE_MS: f64 = 1200.0;
pub const KT_SECTION_LURCH_HZ: f64 = 1.5;

/// A section's pose: whether it bears weight, its drop, its shake, whether it is hidden.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SectionPose {
    pub solid: bool,
    pub dy: f64,
    pub shake: f64,
    pub hidden: bool,
}
/// sectionPose: section `k` at `now` (ms), `sec` the drops `[k, at, back]`, a drop warned `warn_ms` before.
pub fn section_pose(k: f64, sec: &[[f64; 3]], now: f64, warn_ms: f64) -> SectionPose {
    let put = |solid, dy, shake, hidden| SectionPose { solid, dy, shake, hidden };
    let Some(s) = sec.iter().find(|e| e[0] == k) else { return put(true, 0.0, 0.0, false) };
    if now >= s[2] {
        return put(true, 0.0, 0.0, false);
    }
    let (at, back) = (s[1], s[2]);
    if now < at - warn_ms {
        return put(true, 0.0, 0.0, false);
    }
    if now < at {
        let shake =
            SECTION_SHUDDER * sin((2.0 * PI * KT_SECTION_LURCH_HZ * now) / 1000.0) * ((now - (at - warn_ms)) / warn_ms);
        return put(true, 0.0, shake, false);
    }
    if now >= back - KT_SECTION_RISE_MS {
        let k2 = (back - now) / KT_SECTION_RISE_MS;
        return put(false, -SECTION_SEEN * k2 * k2, 0.0, false);
    }
    let f = (now - at) / 1000.0;
    let dy = -0.5 * SECTION_G * f * f;
    if dy < -SECTION_SEEN {
        put(false, -SECTION_SEEN, 0.0, true)
    } else {
        put(false, dy, 0.0, false)
    }
}
