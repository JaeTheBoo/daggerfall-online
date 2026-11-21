//! The Brass Remnant's spoils on the arena's floor (src/scenes/superDungeon/sdSpoils.js createSdSpoils), the side this
//! client can stand: once a fight, SD_RECEIPT_WAIT_MS into its fall, a fighter the realm counted in with no receipt is
//! told so. The burst itself waits on the home's roll (spoilsNow over the relay's signed receipt) and the spoils pool's
//! floor (dfo-hosts `SpoilsFloor`), which the online driver hands in: see the report's flagged list.

use dfo_events::super_dungeon::fight::SdFightState;

/// SD_RECEIPT_WAIT_MS: a receipt not come this long into the fall never will.
pub const SD_RECEIPT_WAIT_MS: f64 = 4000.0;
/// SD_SPOILS_TEXT.none (src/systems/superDungeon/sdSpoils.js).
pub const NONE_TEXT: &str = "No spoils. Your part in the fight was too small.";

/// The fights told.
#[derive(Default)]
pub struct SpoilsHost {
    said_fi: f64,
}

impl SpoilsHost {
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
}
