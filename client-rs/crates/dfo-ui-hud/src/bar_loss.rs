//! The vitals bars' lost chunk, ported from `src/ui/barLoss.js`: what a loss took stands on the bar a moment, then
//! drains. A gain snaps it to the bar; a flurry of losses reads as one run, but the chunk never stands longer than
//! [`GHOST_HOLD_MAX`] in all, so a bar losing a little every few frames still drains.

/// How long the lost chunk stands before it drains (s), and how fast it drains (percent of the bar a second).
pub const GHOST_HOLD: f64 = 0.55;
pub const GHOST_RATE: f64 = 70.0;
/// The longest the chunk stands still (s) however the losses keep coming.
pub const GHOST_HOLD_MAX: f64 = 1.2;

/// One frame of the chunk: `at` where it stands, `pct` the bar, the hold left and how long it has stood.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ghost {
    pub at: f64,
    pub pct: f64,
    pub hold: f64,
    pub stood: f64,
}

/// `stepGhost`: the chunk after a frame of `dt` seconds with the bar at `pct` (0..100).
pub fn step_ghost(g: Option<Ghost>, pct: f64, dt: f64) -> Ghost {
    let p = pct.clamp(0.0, 100.0);
    let g = match g {
        Some(g) if p < g.at => g,
        _ => return Ghost { at: p, pct: p, hold: GHOST_HOLD, stood: 0.0 },
    };
    let stood = g.stood + dt;
    if stood < GHOST_HOLD_MAX {
        if p < g.pct {
            return Ghost { at: g.at, pct: p, hold: GHOST_HOLD, stood };
        }
        if g.hold > 0.0 {
            return Ghost { at: g.at, pct: p, hold: g.hold - dt, stood };
        }
    }
    Ghost { at: p.max(g.at - GHOST_RATE * dt), pct: p, hold: 0.0, stood }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loss_stands_then_drains() {
        let g = step_ghost(None, 80.0, 0.016);
        let g = step_ghost(Some(g), 60.0, 0.1);
        assert_eq!((g.at, g.hold), (80.0, GHOST_HOLD));
        let g = step_ghost(Some(g), 60.0, 0.6);
        assert_eq!(g.at, 80.0, "the hold runs out this frame");
        let g = step_ghost(Some(g), 60.0, 0.1);
        assert_eq!(g.at, 73.0);
        assert_eq!(step_ghost(Some(g), 90.0, 0.1).at, 90.0, "a gain snaps");
    }
}
