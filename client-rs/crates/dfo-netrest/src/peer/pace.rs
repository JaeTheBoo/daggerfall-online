//! `src/net/peer/peerPace.js`: the pace a peer walks at, measured off its drawn feet and eased.

use crate::js::jsmath::hypot2;

/// src/net/peer/peerPace.js `JUMP_UNITS`: a drawn pose farther than this from the last (scene units) is a jump; the pace resets.
pub const JUMP_UNITS: f64 = 5.0;

/// src/net/peer/peerPace.js `stepPeerPace`: one frame of the pace, eased toward the feet's travel over `dt`; a jump, a travel
/// that is not a number, a pace that is not one, or no last frame starts it over at 0.
pub fn step_peer_pace(speed: f64, from: Option<[f64; 3]>, to: [f64; 3], dt: f64) -> f64 {
    let Some(from) = from else { return 0.0 };
    let d = hypot2(to[0] - from[0], to[2] - from[2]);
    if d.is_nan() || d > JUMP_UNITS || !speed.is_finite() {
        return 0.0;
    }
    if dt > 0.0 {
        speed * 0.8 + (d / dt) * 0.2
    } else {
        speed
    }
}
