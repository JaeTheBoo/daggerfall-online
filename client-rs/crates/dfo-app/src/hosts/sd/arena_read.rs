//! The arena read's beats (src/scenes/superDungeon/sdArenaRead.js createSdBeats): the fight's turns - its wake, the
//! Dragon Break, the Last Moment, the Hour's last minute, its fall - each said once as it happens. The JS lays each on
//! the Hour's title card (src/ui/superDungeon/sdTitleCard.js); this client has no such card yet, so the card's words go
//! over the middle of the screen as the voice's turn.
//!
//! The peril under my feet (sdPerilAt) is read by the Hour's host; its ground view (sdGroundModel over gateGroundView)
//! waits on dfo-ui-world's ground view in this client.

use dfo_events::super_dungeon::fight::SdFightState;
use dfo_hosts::halls::sd_arena_read::{Beat, SdBeats};

/// The beats' memory and the last card said.
#[derive(Default)]
pub struct ArenaRead {
    beats: SdBeats,
    said: Option<(&'static str, u64)>,
}

/// A card's words as one line: its title, then its words under it.
pub fn beat_line(b: &Beat) -> String {
    let main = format!("{} - {}", b.text.kicker, b.text.main);
    if b.text.sub.is_empty() {
        main
    } else {
        format!("{main}. {}", b.text.sub)
    }
}

impl ArenaRead {
    /// One frame at `t` of the fight `s`: the card that turned up this frame, as a line.
    pub fn frame(&mut self, s: &SdFightState, t: f64) -> Option<String> {
        let b = self.beats.frame(Some(s), t)?;
        let key = (b.kind, b.at.to_bits());
        (self.said != Some(key)).then(|| {
            self.said = Some(key);
            beat_line(b)
        })
    }

    pub fn leave(&mut self) {
        self.beats.leave();
        self.said = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::super_dungeon::fight::sd_fight_empty;

    #[test]
    fn a_wake_is_said_once_as_it_happens() {
        let mut r = ArenaRead::default();
        let mut s = sd_fight_empty();
        s.fi = 1.0;
        s.op = 1000.0;
        assert_eq!(r.frame(&s, 0.0), None, "first seen: taken as it stands");
        let line = r.frame(&s, 1100.0).expect("its wake");
        assert!(line.starts_with("The Shattered Hour - The Brass Remnant"), "{line}");
        assert_eq!(r.frame(&s, 1200.0), None, "said once");
    }
}
