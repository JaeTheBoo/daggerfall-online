//! The stats card's turn (`src/ui/statsCard.js` `flipEdgeMs`): the moment the turning card is edge-on. The card's
//! rows are the drawing thread's; `resistanceRows` waits on the saving throw's law (src/systems/spellcast.js), not ported.

use crate::js::round;

/// The turn's length, the first leg's share, the overshoot past edge-on (degrees) and the ease's cubic-bezier.
pub const FLIP_MS: f64 = 900.0;
pub const FLIP_MID: f64 = 0.45;
pub const FLIP_PAST: f64 = 6.0;
pub const FLIP_EASE: [f64; 4] = [0.3, 0.7, 0.25, 1.0];

/// `flipEdgeMs`: where the first leg's eased rotation crosses 90 degrees, the cubic-bezier solved for its output by
/// bisection and read back as time.
pub fn flip_edge_ms(ms: f64, ease: [f64; 4], mid: f64, past: f64) -> f64 {
    let [x1, y1, x2, y2] = ease;
    let (ax, bx, cx) = (1.0 - 3.0 * x2 + 3.0 * x1, 3.0 * x2 - 6.0 * x1, 3.0 * x1);
    let (ay, by, cy) = (1.0 - 3.0 * y2 + 3.0 * y1, 3.0 * y2 - 6.0 * y1, 3.0 * y1);
    let want = 90.0 / (90.0 + past);
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..40 {
        let s = (lo + hi) / 2.0;
        if ((ay * s + by) * s + cy) * s < want {
            lo = s;
        } else {
            hi = s;
        }
    }
    round(ms * mid * ((ax * lo + bx) * lo + cx) * lo)
}

/// `FLIP_EDGE_MS`: the card's own.
pub fn flip_edge_ms_default() -> f64 {
    flip_edge_ms(FLIP_MS, FLIP_EASE, FLIP_MID, FLIP_PAST)
}
