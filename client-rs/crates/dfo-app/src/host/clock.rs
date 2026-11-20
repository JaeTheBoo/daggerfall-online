//! The play clock (`src/net/playClock.js` startPlayClock): a knock at once, then one every `PLAY_BEAT_S`, skipped
//! while the window is hidden. The beat's law is dfo-netrest `laws::books` (PLAY_BEAT_S, PLAY_GRACE_S); here it is a
//! step of the client's frame, and a knock is a request, `Intent::Ui` screen `playClock`, verb `beat`.

use dfo_intent::{Intent, UiAsk};
use dfo_netrest::laws::books::PLAY_BEAT_S;

#[derive(Debug, Clone, PartialEq)]
pub struct PlayClock {
    /// The client's clock (ms) of the next knock; None before the first frame.
    next_ms: Option<f64>,
}

impl PlayClock {
    pub fn new() -> PlayClock {
        PlayClock { next_ms: None }
    }

    /// One frame at `now_ms`: the knock due, if any (none while hidden, as `knock` skips a hidden tab).
    pub fn frame(&mut self, now_ms: f64, visible: bool) -> Option<Intent> {
        let due = self.next_ms.is_none_or(|n| now_ms >= n);
        if !due {
            return None;
        }
        self.next_ms = Some(self.next_ms.map_or(now_ms, |n| n) + PLAY_BEAT_S * 1000.0);
        visible.then(|| Intent::Ui(UiAsk { screen: "playClock".into(), verb: "beat".into(), args: Vec::new() }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knocks_at_once_then_every_beat() {
        let mut c = PlayClock::new();
        assert!(c.frame(0.0, true).is_some());
        assert!(c.frame(1000.0, true).is_none());
        assert!(c.frame(PLAY_BEAT_S * 1000.0, false).is_none(), "hidden: skipped");
        assert!(c.frame(PLAY_BEAT_S * 1500.0, true).is_none(), "the skipped beat is not made up");
        assert!(c.frame(PLAY_BEAT_S * 2000.0, true).is_some());
    }
}
