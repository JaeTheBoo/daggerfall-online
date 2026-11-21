//! The saddle panel's host (src/scenes/saddleHost.js `createSaddleHost`): the pace measured from the metres the motor
//! rolled, the panel's read in the saddle (Horse or Cart), and its buttons. The words, the pace and the panel are
//! dfo-ui-enhanced `play::saddle`.
//!
//! The upkeep (feed, treat, kit) and the transport's dismount are the server's: a press is a request.
//! Seam: the upkeep's `saddle` read (the horse, the wagon, the oats ...) is handed in as the base [`Saddle`].

use dfo_ui_enhanced::play::saddle::{saddle_pace, Saddle, SaddleRequest, SADDLE_MODES};

use super::{ask, HostOut};

#[derive(Default)]
pub struct SaddleHost {
    pub speed: f64,
    galloping: bool,
    walking: bool,
    /// The panel's key's last word (None: the mode's own).
    pub open: Option<bool>,
    /// The read the panel stands on now.
    pub shown: Option<Saddle>,
}

impl SaddleHost {
    /// `motion(dt, metres, gallop, walk)`: the frame's roll; a pause holds the pace.
    pub fn motion(&mut self, dt: f64, metres: f64, gallop: bool, walk: bool) {
        self.galloping = gallop;
        self.walking = walk;
        self.speed = saddle_pace(self.speed, dt, metres);
    }

    /// `frame`: `show` the gate (Enhanced Plus, walking, outdoors), `base` the upkeep's read for `mode`, `toggle` the
    /// panel's key this frame. Answers the read the panel draws, None out of the saddle.
    pub fn frame(
        &mut self,
        show: bool,
        mode: &str,
        base: Option<Saddle>,
        covered: bool,
        toggle: bool,
    ) -> Option<&Saddle> {
        let read = base.filter(|_| show && SADDLE_MODES.contains(&mode)).map(|mut s| {
            s.mode = mode.to_owned();
            s.speed = Some(self.speed);
            s.galloping = mode == "Horse" && self.galloping;
            s.walks = mode == "Horse" && self.walking;
            s.near = true;
            s
        });
        if read.is_some() && toggle && !covered {
            self.open = Some(!self.open.unwrap_or(false));
        }
        if read.is_none() {
            self.speed = 0.0;
            self.galloping = false;
            self.walking = false;
        }
        self.shown = read;
        self.shown.as_ref()
    }

    /// A button pressed: the upkeep's verbs and the dismount go to the server; the view and the panel stay here.
    pub fn press(&mut self, r: SaddleRequest, out: &mut HostOut) {
        let verb = match r {
            SaddleRequest::Feed => "feed",
            SaddleRequest::Treat => "treat",
            SaddleRequest::Kit => "kit",
            SaddleRequest::Cargo => "cargo",
            SaddleRequest::Stable => "stable",
            SaddleRequest::View => "view",
            SaddleRequest::Dismount => "dismount",
            SaddleRequest::Toggle => {
                self.open = Some(!self.open.unwrap_or(false));
                return;
            }
        };
        out.intents.push(ask("saddle", verb, Vec::new()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pace_shows_in_the_saddle_and_rests_on_foot() {
        let mut h = SaddleHost::default();
        h.motion(0.35, 3.5, true, false);
        assert!((h.speed - 10.0).abs() < 1e-9);
        let s = h.frame(true, "Horse", Some(Saddle::default()), false, true).cloned().expect("astride");
        assert_eq!((s.speed, s.galloping), (Some(10.0), true));
        assert_eq!(h.open, Some(true));
        assert!(h.frame(true, "Foot", Some(Saddle::default()), false, false).is_none());
        assert_eq!(h.speed, 0.0);
        let mut out = HostOut::default();
        h.press(SaddleRequest::Feed, &mut out);
        assert_eq!(out.intents, vec![ask("saddle", "feed", Vec::new())]);
    }
}
