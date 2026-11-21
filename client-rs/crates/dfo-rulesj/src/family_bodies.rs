//! The living line's own bodies in a place (src/world/familyBodies.js), the rule half: a member's peer id, the pose the
//! peer layers read, who stands in a body (a resident with a look and feet), and the talk seed their seat keeps. The
//! bodies' and dolls' sync and draw are the drawing thread's.

use dfo_society::lw_seed::{lw_seed, text_seed};

/// familyPeerId: a member's id among the peer layers' (never a relay id: those have no colon).
pub fn family_peer_id(res_id: &str) -> String {
    format!("fam:{res_id}")
}

/// familyShown: a member's pose as the peer layers read one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FamilyShown {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub mv: u8,
    /// the seat byte, where seated (st > 0)
    pub st: Option<f64>,
}

/// familyShown: `yaw` 0 where it is no finite number.
pub fn family_shown(feet: [f64; 3], yaw: Option<f64>, moving: bool, st: f64) -> FamilyShown {
    FamilyShown {
        x: feet[0],
        y: feet[1],
        z: feet[2],
        yaw: yaw.filter(|y| y.is_finite()).unwrap_or(0.0),
        mv: u8::from(moving),
        st: (st > 0.0).then_some(st),
    }
}

/// The talk seed a member's seat keeps (familyRoomSprites' personOf).
pub fn family_talk_seed(res_id: &str) -> u32 {
    lw_seed(&[f64::from(text_seed(res_id)), f64::from(0x74616c6bu32)]) & 0x7fff_ffff
}

/// Who stands in a body (createFamilyBodies' stand): a resident with a look, at feet; the rest stay the room's sprites.
pub fn family_stands(has_look: bool, has_feet: bool) -> bool {
    has_look && has_feet
}
