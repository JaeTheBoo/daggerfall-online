//! The saddle panel's host (src/scenes/saddleHost.js `createSaddleHost`): the pace measured from the metres the motor
//! rolled, the panel's read in the saddle (Horse or Cart), and its buttons. The read and the pace are dfo-rulesl
//! `saddle_read` (`SaddleMotion`, `saddle_read`); the words and the panel dfo-ui-enhanced `play::saddle`.
//!
//! The upkeep (feed, treat, kit) and the transport's dismount are the server's: a press is a request. The upkeep's
//! `saddle(mode)` (the horse, the wagon, the supplies) and the ride's own reads come in to [`SaddleHost::frame`].

use dfo_rulesl::saddle_read::{saddle_read, RideIn, SaddleMotion};
use dfo_ui_enhanced::play::saddle::{Horse, Saddle, SaddleRequest, Wagon};

use super::{ask, HostFrame, HostOut};

#[derive(Default)]
pub struct SaddleHost {
    pub motion: SaddleMotion,
    /// The panel's key's last word (None: the mode's own).
    pub open: Option<bool>,
    /// The read the panel stands on now.
    pub shown: Option<Saddle>,
    /// The eye at the last [`SaddleHost::step`], the pace's roll measured from it.
    eye: Option<[f64; 3]>,
}

impl SaddleHost {
    /// `motion(dt, metres, gallop, walk)`: the frame's roll; a pause holds the pace.
    pub fn motion(&mut self, dt: f64, metres: f64, gallop: bool, walk: bool) {
        self.motion.motion(dt, metres, gallop, walk);
    }

    /// `frame`: `show` the gate (Enhanced Plus, walking, outdoors), `ride` the transport's reads, `horse`, `wagon` and
    /// `supplies` (oats, apples, kits) the upkeep's `saddle(mode)`, `toggle` the panel's key this frame. Answers the read
    /// the panel draws, None out of the saddle.
    #[allow(clippy::too_many_arguments)] // the upkeep's read and the ride's, as the JS takes them
    pub fn frame(
        &mut self,
        show: bool,
        mode: &str,
        ride: &RideIn,
        horse: Option<Horse>,
        wagon: Option<Wagon>,
        supplies: [f64; 3],
        covered: bool,
        toggle: bool,
    ) -> Option<&Saddle> {
        let read = saddle_read(mode, &self.motion, ride, horse, wagon, supplies).filter(|_| show).map(|r| Saddle {
            mode: r.mode,
            name: r.name,
            wagon_name: r.wagon_name,
            speed: Some(r.speed),
            galloping: r.galloping,
            walks: r.walks,
            near: r.near,
            oats: r.oats as u32,
            apples: r.apples as u32,
            kits: r.kits as u32,
            wagon_near: r.wagon_near,
            cargo: r.cargo,
            view: r.view,
            hcc: r.hcc,
            horse: r.horse,
            wagon: r.wagon,
            load: r.load,
        });
        if read.is_some() && toggle && !covered {
            self.open = Some(!self.open.unwrap_or(false));
        }
        if read.is_none() {
            self.motion.reset();
        }
        self.shown = read;
        self.shown.as_ref()
    }

    /// The frame off the host's frame (world.js's saddle wiring): the metres the eye rolled since the last step, the
    /// transport mode the view carries (the transport window's `Mode`) and the gate (an Enhanced skin, outdoors).
    // shortcut: the upkeep's saddle(mode) rows, the gallop and walk keys and Horse Cart and Cargo's runtime reads (the
    // horse's name, the wagon) are not in the app; the read stands on the mode and the pace alone until they are.
    pub fn step(&mut self, f: &HostFrame) -> Option<&Saddle> {
        let metres = self.eye.replace(f.eye).map_or(0.0, |e| (f.eye[0] - e[0]).hypot(f.eye[2] - e[2]));
        if !f.paused {
            self.motion(f.dt, metres, false, false);
        }
        let mode = if f.view.transport.is_empty() { "Foot" } else { f.view.transport.as_str() };
        self.frame(f.enhanced && f.outside, mode, &RideIn::default(), None, None, [0.0; 3], false, false)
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
        assert!((h.motion.speed - 10.0).abs() < 1e-9);
        let ride = RideIn { runtime: true, horse_name: Some("Shadowmere".into()), ..RideIn::default() };
        let s = h.frame(true, "Horse", &ride, None, None, [3.0, 1.0, 0.0], false, true).cloned().expect("astride");
        assert_eq!((s.speed, s.galloping, s.name.as_str(), s.oats), (Some(10.0), true, "Shadowmere", 3));
        assert_eq!(h.open, Some(true));
        assert!(h.frame(true, "Foot", &ride, None, None, [0.0; 3], false, false).is_none());
        assert_eq!(h.motion.speed, 0.0);
        let mut out = HostOut::default();
        h.press(SaddleRequest::Feed, &mut out);
        assert_eq!(out.intents, vec![ask("saddle", "feed", Vec::new())]);
    }

    #[test]
    fn the_views_horse_reads_in_the_saddle_and_foot_reads_none() {
        let view = dfo_intent::WorldView { transport: "Horse".into(), ..Default::default() };
        let f0 = HostFrame { view: &view, enhanced: true, ..crate::hosts::scenes3::tests::frame_at(0.0) };
        let mut h = SaddleHost::default();
        assert!(h.step(&f0).is_some_and(|s| s.mode == "Horse"));
        let f1 = HostFrame { eye: [0.5, 1.7, 0.0], ..f0 };
        let s = h.step(&f1).cloned().expect("astride");
        assert!(s.speed.is_some_and(|v| v > 0.0), "the pace off the metres rolled");
        let foot = dfo_intent::WorldView::default();
        assert!(h.step(&HostFrame { view: &foot, ..f1 }).is_none(), "on foot no saddle");
    }

    #[test]
    fn the_views_mode_puts_the_panel_up_and_the_eyes_roll_is_the_pace() {
        let mut h = SaddleHost::default();
        let view = dfo_intent::WorldView { transport: "Cart".into(), ..Default::default() };
        let mut f = crate::hosts::scenes3::tests::frame_at(0.0);
        f.enhanced = true;
        f.view = &view;
        assert_eq!(h.step(&f).map(|s| s.mode.clone()), Some("Cart".into()), "astride: the panel's read");
        f.eye[0] += 5.0;
        assert!(h.step(&f).and_then(|s| s.speed).is_some_and(|v| v > 0.0), "the eye rolled: a pace");
        let foot = dfo_intent::WorldView::default();
        f.view = &foot;
        assert!(h.step(&f).is_none(), "on foot: no read");
        f.enhanced = false;
        f.view = &view;
        assert!(h.step(&f).is_none(), "the classic skin: no saddle panel");
    }
}
