//! Skyrim's aurora (src/scenes/auroraHost.js `use`, `light` and `draw`): dfo-hosts' AuroraView eased each frame toward
//! the place's want (src/world/tamriel/skyrimAurora.js auroraSky, dfo-hosts `land::skyrim_aurora`) under the dark at the
//! minute (auroraDark), its draw handed to dfo-render's aurora pass and its light to the frame's ambient
//! (withAuroraLight, world/frame.rs).
//!
//! shortcut: the land past the Bay is read through `land` ([`AuroraLand`]), which the client sets once it holds the
//! trace's law (none yet: Skyrim's sky shows only behind the `?aurora=` door until then). The cover is the weather
//! word's WEATHER_SKY row un-eased, and the sky draws its own decks (no volumetric clouds). The sky's minutes are the
//! world's (src/net/skyLaw.js skyClassicMinutes over the shared clock), so a room sees one night.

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
    /// The eased weather cover and the game minute it was eased at (shared.js weatherRowNow).
    eased: Option<(f64, f64)>,
}

/// enhancedSky.js WEATHER_EASE_MINUTES
pub const WEATHER_EASE_MINUTES: f64 = 2.8;

/// enhancedSky.js easeWeather, for the one number the aurora reads (the cover).
pub fn ease_cover(from: Option<f64>, to: f64, dt: f64, span: f64) -> f64 {
    let Some(from) = from else { return to };
    let k = if span <= 0.0 { 1.0 } else { 1.0 - (-dt.max(0.0) / span).exp() };
    from + (to - from) * k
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
        // skyClassicMinutes at the shared clock's instant (the JS's skyNow)
        let sky_minutes = dfo_events::starfall::night::sky_classic_minutes(f.wall_ms);
        // `use`: the place's want (auroraSky) where the player's map pixel stands under Skyrim's sky
        // shared.js: weatherRowNow = easeWeather(weatherRowNow, want, easeDt) on game minutes
        let target = weather_cover(&f.view.weather);
        let dt = self.eased.map_or(0.0, |(_, at)| (minute - at).rem_euclid(1440.0));
        let cover = ease_cover(self.eased.map(|e| e.0), target, dt, WEATHER_EASE_MINUTES);
        self.eased = Some((cover, minute));
        let mut want = Want { weight: 0.0, hang: HANG_NORTH };
        if let (Some(land), Some(w)) = (self.land.as_deref(), f.where_at(f.eye[0], f.eye[2])) {
            let cover = self.eased.map_or(0.0, |e| e.0);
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
mod ease_tests {
    use super::*;

    #[test]
    fn ease_cover_is_ease_weather() {
        assert_eq!(ease_cover(None, 0.7, 5.0, WEATHER_EASE_MINUTES), 0.7);
        let k = 1.0 - (-1.0f64 / 2.8).exp();
        assert!((ease_cover(Some(0.0), 1.0, 1.0, WEATHER_EASE_MINUTES) - k).abs() < 1e-12);
        assert_eq!(ease_cover(Some(0.2), 1.0, -3.0, WEATHER_EASE_MINUTES), 0.2);
        assert_eq!(ease_cover(Some(0.2), 1.0, 1.0, 0.0), 1.0);
    }
}
