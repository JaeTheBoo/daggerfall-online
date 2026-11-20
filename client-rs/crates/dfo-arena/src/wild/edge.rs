//! Whether I walked into the zone just now, ported from `src/systems/wild/zoneEdge.js`: a walk across the edge (not a
//! teleport) is remembered for a short while.

use dfo_motor::jsmath as m;

/// `ZONE_EDGE`: a step across the edge is at most `m` metres in `ms`, and remembered `keep_ms`.
pub const ZONE_EDGE_M: f64 = 60.0;
/// `ZONE_EDGE.ms`.
pub const ZONE_EDGE_MS: f64 = 5_000.0;
/// `ZONE_EDGE.keepMs`.
pub const ZONE_EDGE_KEEP_MS: f64 = 15_000.0;

/// The edge's memory (`src/systems/wild/zoneEdge.js`'s module state).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoneEdge {
    out: Option<(f64, f64, f64)>,
    inside: bool,
    walked_at: f64,
}

impl Default for ZoneEdge {
    fn default() -> Self {
        ZoneEdge { out: None, inside: false, walked_at: f64::NEG_INFINITY }
    }
}

impl ZoneEdge {
    /// `zoneEdgeSee(here, pos, now)`: `pos` in metres (`[x, y, z]`, a non-number read as 0). Whether my latest entry
    /// was a walk across the edge, still remembered.
    pub fn see(&mut self, here: bool, pos: [f64; 3], now: f64) -> bool {
        let z0 = |v: f64| if v.is_nan() { 0.0 } else { v };
        let (x, z) = (z0(pos[0]), z0(pos[2]));
        if !here {
            self.out = Some((x, z, now));
            self.inside = false;
            self.walked_at = f64::NEG_INFINITY;
            return false;
        }
        if let Some((ox, oz, at)) = self.out {
            if !self.inside && now - at <= ZONE_EDGE_MS && m::hypot2(x - ox, z - oz) <= ZONE_EDGE_M {
                self.walked_at = now;
            }
        }
        self.inside = true;
        now - self.walked_at <= ZONE_EDGE_KEEP_MS
    }
    /// `resetZoneEdge`.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}
