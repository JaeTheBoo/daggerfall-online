//! Skyrim's aurora (src/scenes/auroraHost.js `use`, `light` and `draw`): dfo-hosts' AuroraView eased each frame toward
//! the place's want (src/world/tamriel/skyrimAurora.js auroraSky, dfo-hosts `land::skyrim_aurora`) under the dark at the
//! minute (auroraDark), its draw handed to dfo-render's aurora pass and its light to the frame's ambient
//! (withAuroraLight, world/frame.rs).
//!
//! shortcut: the land past the Bay is read through `land` ([`AuroraLand`]), which the client sets once it holds the
//! trace's law (none yet: Skyrim's sky shows only behind the `?aurora=` door until then). The sky's minutes count the
//! days this client has walked (the JS's sky clock is the world's), the cover is the weather word's WEATHER_SKY row
//! un-eased, and the sky draws its own decks (no volumetric clouds).

use dfo_hosts::land::aurora::{AuroraView, Door, Want, HANG_NORTH};
use dfo_hosts::land::skyrim_aurora::{aurora_dark, weather_cover, AuroraLand, AuroraPlace};

use super::{HostFrame, HostOut};

#[derive(Default)]
pub struct AuroraHost {
    /// The page's `?aurora=` word (None: the place and the hour decide).
    pub door: Option<Door>,
    view: Option<AuroraView>,
    // pkg-worldhosts-passes
    /// The land past the Bay (tamrielLand.js), once the client holds it.
    pub land: Option<Box<dyn AuroraLand>>,
    place: AuroraPlace,
    /// Days walked and the last minute, for the sky's minutes.
    days: f64,
    last_minute: Option<f64>,
}

impl AuroraHost {
    pub fn frame(&mut self, f: &HostFrame, out: &mut HostOut) {
        if !f.enhanced {
            return;
        }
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
