//! Skyrim's aurora (src/scenes/auroraHost.js `use`, `light` and `draw`): dfo-hosts' AuroraView eased each frame toward
//! the place's want (src/world/tamriel/skyrimAurora.js auroraSky, dfo-hosts `land::skyrim_aurora`) under the dark at the
//! minute (auroraDark), its draw handed to dfo-render's aurora pass and its light to the frame's ambient
//! (withAuroraLight, world/frame.rs).
//!
//! The land past the Bay is read through `land` ([`AuroraLand`]): the Tamriel trace, once its load (asked by the client
//! on the first Enhanced outdoor frame) lands; until then Skyrim's sky shows only behind the `?aurora=` door.
//! shortcut: the sky's minutes count the days this client has walked (the JS's sky clock is the world's), the cover is
//! the weather word's WEATHER_SKY row un-eased, and the sky draws its own decks (no volumetric clouds).

use dfo_hosts::land::aurora::{AuroraView, Door, Want, HANG_NORTH};
use dfo_hosts::land::skyrim_aurora::{aurora_dark, weather_cover, AuroraLand, AuroraPlace};

use super::{HostFrame, HostOut};
use crate::world::tamriel_trace::TamrielTrace;

#[derive(Default)]
pub struct AuroraHost {
    /// The page's `?aurora=` word (None: the place and the hour decide).
    pub door: Option<Door>,
    view: Option<AuroraView>,
    // pkg-worldhosts-passes
    /// The land past the Bay (tamrielLand.js), once the client holds it.
    pub land: Option<Box<dyn AuroraLand>>,
    /// The land trace's load off the frame's thread (None: not asked, or landed).
    trace: Option<std::sync::mpsc::Receiver<Result<TamrielTrace, String>>>,
    trace_asked: bool,
    place: AuroraPlace,
    /// Days walked and the last minute, for the sky's minutes.
    days: f64,
    last_minute: Option<f64>,
}

impl AuroraHost {
    /// The land trace past the Bay (crate::world::tamriel_trace) loaded once, off the frame's thread, for the place
    /// rule; `arena2` the game's data. Asked again only by a new host.
    pub fn ask_trace(&mut self, arena2: Option<&std::path::Path>) {
        let Some(a) = arena2.filter(|_| !std::mem::replace(&mut self.trace_asked, true)) else { return };
        let (tx, rx) = std::sync::mpsc::channel();
        let a = a.to_path_buf();
        std::thread::spawn(move || {
            let _ = tx.send(TamrielTrace::load(&a));
        });
        self.trace = Some(rx);
    }

    /// A landed trace becomes the land (said once when it would not load).
    fn take_trace(&mut self) {
        let Some(got) = self.trace.as_ref().and_then(|rx| rx.try_recv().ok()) else { return };
        self.trace = None;
        match got {
            Ok(t) => self.land = Some(Box::new(t)),
            Err(e) => eprintln!("dfo-app: the land trace past the Bay did not load ({e})"),
        }
    }

    pub fn frame(&mut self, f: &HostFrame, out: &mut HostOut) {
        if !f.enhanced {
            return;
        }
        self.take_trace();
        if self.view.as_ref().is_none_or(|v| v.fixed.is_none() && self.door.is_some()) {
            self.view = AuroraView::new(self.door, HANG_NORTH);
        }
        let Some(v) = &mut self.view else { return };
        let minute = f64::from(f.view.minute);
        if self.last_minute.is_some_and(|m| minute < m) {
            self.days += 1.0;
        }
        self.last_minute = Some(minute);
        let sky_minutes = self.days * 1440.0 + minute;
        // `use`: the place's want (auroraSky) where the player's map pixel stands under Skyrim's sky
        let mut want = Want { weight: 0.0, hang: HANG_NORTH };
        if let (Some(land), Some(w)) = (self.land.as_deref(), f.where_at(f.eye[0], f.eye[2])) {
            let cover = weather_cover(&f.view.weather);
            let (weight, hang) = self.place.sky(land, w.px, w.py, sky_minutes, cover, true, true);
            want = Want { weight, hang };
        }
        let dark = aurora_dark(minute);
        v.step(minute, want, dark, f.wall_ms, sky_minutes, HANG_NORTH);
        out.aurora = v.draw(if f.outside { 1.0 } else { 0.0 }, true);
        // `light`: the ambient it lends (withAuroraLight adds it to the moon's)
        out.aurora_light = v.light(if v.fixed.is_some() { 1.0 } else { dark });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trace_is_asked_once_and_lands_as_the_land() {
        let mut h = AuroraHost::default();
        h.ask_trace(None);
        assert!(h.trace.is_none() && !h.trace_asked, "no data: not asked");
        let Some(a) = dfo_assets::arena2_path() else { return };
        h.ask_trace(Some(&a));
        assert!(h.trace.is_some());
        h.ask_trace(Some(&a));
        let rx = h.trace.take().unwrap();
        let got = rx.recv().expect("the load answers");
        h.trace = Some({
            let (tx, rx) = std::sync::mpsc::channel();
            tx.send(got).unwrap();
            rx
        });
        h.take_trace();
        assert!(h.trace.is_none());
        let Some(land) = h.land.as_deref() else { return };
        let (x, y) = land.bay_to_picture(207.5, 213.5);
        assert_eq!(land.province_key_at(x, y), Some("HighRock"));
    }
}
