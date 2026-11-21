//! The Brass Remnant's spoils on the arena's floor (src/scenes/superDungeon/sdSpoils.js createSdSpoils), the side this
//! client can stand: once a fight, SD_RECEIPT_WAIT_MS into its fall, a fighter the realm counted in with no receipt is
//! told so. The burst itself waits on the home's roll (spoilsNow over the relay's signed receipt) and the spoils pool's
//! floor (dfo-hosts `SpoilsFloor`), which the online driver hands in: see the report's flagged list. This side says
//! when the burst is due (SD_SPEW_AT_MS into the fall, my receipt in hand) and where it leaves the Remnant: the cage
//! of its chest, clear of the pillars, thrown toward my feet, kept to the arena's floor ([`spew_from`]).

use dfo_events::super_dungeon::fight::SdFightState;
use dfo_events::super_dungeon::remnant::SD_REM;
use dfo_hosts::halls::sd_fx::clear_of_pillars;
use dfo_scene::sd::{realm_to_dungeon, SD_ARENA};
use dfo_scenerules::scenes::super_dungeon::sd_remnant::remnant_pose;
use dfo_worldrules::gate::spew::Keep;

/// SD_SPEW_AT_MS: the spoils leave it this long into its fall; SD_SPEW_CHEST and SD_SPEW_LOW_M where in its height
/// (and never lower over the floor); SD_SPEW_RIM_M how far inside the arena's edge they rest at most.
pub const SD_SPEW_AT_MS: f64 = 1200.0;
pub const SD_SPEW_CHEST: f64 = 0.55;
pub const SD_SPEW_LOW_M: f64 = 1.0;
pub const SD_SPEW_RIM_M: f64 = 2.0;

/// SD_SPOILS_KEEP: the arena's floor the pieces are kept to, in the dungeon's frame.
pub fn sd_spoils_keep() -> Keep {
    Keep {
        centre: realm_to_dungeon(SD_ARENA.x, 0.0, SD_ARENA.z),
        r: SD_ARENA.r - SD_SPEW_RIM_M,
        floor_y: realm_to_dungeon(0.0, 0.0, 0.0)[1],
    }
}

/// Where the burst leaves fight `s`'s Remnant (the dungeon's frame) and its bearing: toward `feet`, else its facing.
pub fn spew_from(s: &SdFightState, feet: Option<[f64; 3]>) -> ([f64; 3], f64) {
    let at0 = s.fell.as_ref().map_or(0.0, |f| f.at) + SD_SPEW_AT_MS;
    let pose = remnant_pose(s, at0);
    let [px, pz] = clear_of_pillars(pose.x, pose.z, 0.3);
    let y = SD_SPEW_LOW_M.max(SD_REM.1 * SD_SPEW_CHEST - pose.sink);
    let at = realm_to_dungeon(SD_ARENA.x + px, y, SD_ARENA.z + pz);
    let bearing = feet.map_or(pose.yw, |f| (f[0] - at[0]).atan2(f[2] - at[2]));
    (at, bearing)
}

/// SD_RECEIPT_WAIT_MS: a receipt not come this long into the fall never will.
pub const SD_RECEIPT_WAIT_MS: f64 = 4000.0;
/// SD_SPOILS_TEXT.none (src/systems/superDungeon/sdSpoils.js).
pub const NONE_TEXT: &str = "No spoils. Your part in the fight was too small.";

/// A burst due: where it leaves (the dungeon's frame), its bearing, and the arena's floor it is kept to.
// shortcut: read by the online driver's roll (spoilsNow) and the Hour's spoils pool once they stand; drop the allow then.
#[allow(dead_code)]
pub struct Spew {
    pub at: [f64; 3],
    pub bearing: f64,
    pub keep: Keep,
}

/// The fights told, and the fight whose spoils left it on this screen.
#[derive(Default)]
pub struct SpoilsHost {
    said_fi: f64,
    spewed_fi: f64,
}

impl SpoilsHost {
    /// The burst once a fight, SD_SPEW_AT_MS into its fall, when `mine` (my receipt read for this realm): where it
    /// leaves, its bearing and the floor it is kept to. The home's roll and the pool's throw are the online driver's.
    pub fn due(&mut self, s: &SdFightState, t: f64, mine: bool, feet: Option<[f64; 3]>) -> Option<Spew> {
        let f = s.fell.as_ref()?;
        if !mine || self.spewed_fi == s.fi || t < f.at + SD_SPEW_AT_MS {
            return None;
        }
        self.spewed_fi = s.fi;
        let (at, bearing) = spew_from(s, feet);
        Some(Spew { at, bearing, keep: sd_spoils_keep() })
    }

    /// Out of the Hour: told and thrown forgotten (the pool's gather is the online driver's).
    pub fn leave(&mut self) {
        (self.said_fi, self.spewed_fi) = (0.0, 0.0);
    }

    /// One frame at `t` of fight `s`: `receipt` whether mine came, `counted` whether the realm counted me in.
    pub fn frame(&mut self, s: &SdFightState, t: f64, receipt: bool, counted: bool) -> Option<&'static str> {
        let f = s.fell.as_ref()?;
        if receipt || !counted || self.said_fi == s.fi || t < f.at + SD_RECEIPT_WAIT_MS {
            return None;
        }
        self.said_fi = s.fi;
        Some(NONE_TEXT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::super_dungeon::fight::{sd_fight_empty, SdFell};

    #[test]
    fn a_fighter_with_no_receipt_is_told_once() {
        let mut h = SpoilsHost::default();
        let mut s = sd_fight_empty();
        s.fi = 2.0;
        s.fell = Some(SdFell { at: 1000.0, top: serde_json::Value::Null, n: 0.0, dm: None });
        assert_eq!(h.frame(&s, 2000.0, false, true), None, "not yet");
        assert_eq!(h.frame(&s, 5000.0, true, true), None, "a receipt came");
        assert_eq!(h.frame(&s, 5000.0, false, true), Some(NONE_TEXT));
        assert_eq!(h.frame(&s, 6000.0, false, true), None, "once a fight");
    }

    #[test]
    fn the_burst_leaves_once_a_fight_toward_my_feet_on_the_arena() {
        let mut h = SpoilsHost::default();
        let mut s = sd_fight_empty();
        s.fi = 2.0;
        s.fell = Some(SdFell { at: 1000.0, top: serde_json::Value::Null, n: 0.0, dm: None });
        assert!(h.due(&s, 2000.0, true, None).is_none(), "not yet");
        assert!(h.due(&s, 2200.0, false, None).is_none(), "no receipt of mine");
        let Spew { at, keep: k, .. } = h.due(&s, 2200.0, true, Some([0.0; 3])).expect("due");
        assert!(
            (at[0] - k.centre[0]).hypot(at[2] - k.centre[2]) < SD_ARENA.r && at[1] >= k.floor_y + SD_SPEW_LOW_M - 1e-9
        );
        assert!(h.due(&s, 2300.0, true, None).is_none(), "once a fight");
        h.leave();
        assert!(h.due(&s, 2300.0, true, None).is_some(), "a new arrival's fight again");
    }
}
