//! `src/net/ledStandLaw.js`: how far from its asker's body the game server stands a page's own foe.

use crate::js::jsmath::hypot2;

/// src/net/ledStandLaw.js `LED_STAND_M`: the farthest a foe is stood from the body that asks for it, in metres.
pub const LED_STAND_M: f64 = 250.0;

/// What `ledStandOff` answers: the ground offset, the rise, and whether past the reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandOff {
    /// Across the ground (m).
    pub off: f64,
    /// Up (m).
    pub up: f64,
    /// Past LED_STAND_M in three dimensions.
    pub far: bool,
}

/// src/net/ledStandLaw.js `ledStandOff`: how far the asked spot `p` stands off the asker's `body`, both in the room's frame.
pub fn led_stand_off(body: [f64; 3], p: [f64; 3]) -> StandOff {
    let up = p[1] - body[1];
    let off = hypot2(p[0] - body[0], p[2] - body[2]);
    StandOff { off, up, far: hypot2(off, up) > LED_STAND_M }
}
