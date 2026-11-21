//! The Hour's voice (src/scenes/superDungeon/sdVoice.js): every line the Hour's hosts say goes through it, paced - a
//! line stands its length, waits its turn by rank, a more urgent one cuts it - and what stands up this frame goes over
//! the middle of the screen. The pacing is dfo-hosts `SdVoice`'s.

use dfo_hosts::halls::sd_voice::SdVoice;
pub use dfo_hosts::halls::sd_voice::{NOTE, TURN};

/// The voice and the lines it shows.
#[derive(Default)]
pub struct Voice {
    voice: SdVoice,
}

impl Voice {
    /// Say `text` at rank `rank` (its thread `key`), at `t` (ms), `covered` under a window.
    pub fn say(&mut self, text: &str, rank: usize, key: Option<&str>, t: f64, covered: bool) {
        self.voice.say(text, rank, key, t, covered);
    }

    /// The frame at `t`: the lines to show now.
    pub fn frame(&mut self, t: f64, covered: bool) -> Vec<String> {
        self.voice.frame(t, covered);
        self.voice.take_shown().into_iter().map(|s| s.text).collect()
    }

    pub fn leave(&mut self) {
        self.voice.leave();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_said_is_shown() {
        let mut v = Voice::default();
        v.say("The Hour Ends.", TURN, None, 0.0, false);
        assert_eq!(v.frame(0.0, false), vec!["The Hour Ends.".to_string()]);
        assert!(v.frame(10.0, false).is_empty(), "shown once");
    }
}
