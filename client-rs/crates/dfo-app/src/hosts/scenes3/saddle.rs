//! The saddle panel's host (src/scenes/saddleHost.js `createSaddleHost`): the pace measured from the metres the motor
//! rolled, the panel's read in the saddle (Horse or Cart), and its buttons. The read and the pace are dfo-rulesl
//! `saddle_read` (`SaddleMotion`, `saddle_read`); the words and the panel dfo-ui-enhanced `play::saddle`.
//!
//! The upkeep (feed, treat, kit) and the transport's dismount are the server's: a press is a request. The upkeep's
//! `saddle(mode)` (the horse, the wagon, the supplies) and the ride's own reads come in to [`SaddleHost::frame`].

use dfo_rulesl::saddle_read::{saddle_read, RideIn, SaddleMotion};
use dfo_ui_enhanced::play::saddle::{Horse, Saddle, SaddleRequest, Wagon};

use super::{ask, HostOut};

#[derive(Default)]
pub struct SaddleHost {
    pub motion: SaddleMotion,
    /// The panel's key's last word (None: the mode's own).
    pub open: Option<bool>,
    /// The read the panel stands on now.
    pub shown: Option<Saddle>,
    /// The feet last frame, which the pace's metres are measured from.
    last: Option<[f64; 3]>,
    /// The wall clock (ms) the rider took the saddle at: the panel's hello reads the time since.
    pub mounted_ms: Option<f64>,
}

impl SaddleHost {
    /// The frame's roll from the feet's move over the ground; a paused frame (`dt` 0) holds the pace.
    // shortcut: the metres are the feet's step, not the upkeep's odometer (systems/upkeep), which the app lacks;
    // upgrade when the upkeep runtime stands.
    pub fn roll(&mut self, dt: f64, feet: [f64; 3], gallop: bool) {
        let metres = self.last.map_or(0.0, |l| (feet[0] - l[0]).hypot(feet[2] - l[2]));
        self.last = Some(feet);
        self.motion(dt, metres, gallop, false);
    }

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
    use crate::hosts::scenes3::HostFrame;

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
        let mut h = crate::hosts::scenes3::Scenes3Hosts::new(dfo_render::wgpu::TextureFormat::Rgba8Unorm, None);
        let step = |h: &mut crate::hosts::scenes3::Scenes3Hosts, f: &HostFrame| {
            h.ride_frame(f, true, false, 0.0, false, "auto").and_then(|d| d.saddle)
        };
        assert!(step(&mut h, &f0).is_some_and(|s| s.mode == "Horse"));
        let f1 = HostFrame { eye: [0.5, 1.7, 0.0], ..f0 };
        let s = step(&mut h, &f1).expect("astride");
        assert!(s.speed.is_some_and(|v| v > 0.0), "the pace off the metres rolled");
        let foot = dfo_intent::WorldView::default();
        assert!(step(&mut h, &HostFrame { view: &foot, ..f1 }).is_none(), "on foot no saddle");
    }
}
