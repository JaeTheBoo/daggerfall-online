//! A journey's line as the game server reads it (`src/net/gsTripLaw.js`): `TRIP_AHEAD_M` (how far ahead the page tells
//! its way), `JOURNEY_LANE_M`, `foeFloorOf`, `offLineM` and `lineHeading`. `readGsTrip` and `TRIP_POINTS_MAX` are
//! dfo-wire `gs::read`.
//!
//! The server referees the journey's foes with these; the page only predicts with them.

use dfo_motor::jsmath::{hypot2, max, min};

/// `TRIP_AHEAD_M`: how far ahead of the traveller the page tells its way.
pub const TRIP_AHEAD_M: f64 = 2_000.0;
/// `JOURNEY_LANE_M`: how far off the told line a journey's foe may stand.
pub const JOURNEY_LANE_M: f64 = 64.0;
/// src/systems/travel/travelPace.js `OPEN_PACE_MAX`: the fastest pace off a road.
pub const OPEN_PACE_MAX: f64 = 60.0;

/// `foeFloorOf(f, onRoad)`: the foes' pace floor, held to the open pace off a road.
pub fn foe_floor_of(f: f64, on_road: bool) -> f64 {
    if on_road {
        f
    } else {
        min(f, OPEN_PACE_MAX)
    }
}

/// `offLineM(p, line)`: the distance from a point to the nearest part of a line (a lone point is a part).
pub fn off_line_m(p: [f64; 2], line: &[[f64; 2]]) -> f64 {
    let mut best = f64::INFINITY;
    for i in 0..line.len() {
        let a = line[i];
        let b = line.get(i + 1).copied().unwrap_or(a);
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let len2 = dx * dx + dz * dz;
        let t = if len2 > 0.0 { max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / len2)) } else { 0.0 };
        best = min(best, hypot2(p[0] - (a[0] + t * dx), p[1] - (a[1] + t * dz)));
    }
    best
}

/// `lineHeading(p, line)`: the unit direction of the part of the line nearest the point, or None.
pub fn line_heading(p: [f64; 2], line: &[[f64; 2]]) -> Option<[f64; 2]> {
    let mut best = f64::INFINITY;
    let mut way = None;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let len = hypot2(dx, dz);
        if len.is_nan() || len <= 0.0 {
            continue;
        }
        let t = max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (len * len)));
        let d = hypot2(p[0] - (a[0] + t * dx), p[1] - (a[1] + t * dz));
        if d < best {
            best = d;
            way = Some([dx / len, dz / len]);
        }
    }
    way
}
