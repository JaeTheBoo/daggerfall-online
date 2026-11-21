//! The snowfall host (src/scenes/snowfallHost.js `createSnowfallHost` and its `tick`): Dynamic Snow's switch, the
//! desert's and the snowless winter set's ground read once per climate, a crossing between inside and out (the
//! runtime's `worldReset`), and what the frame tells the snowpack (dfo-hosts `snowfall::snow_frame`).
//!
//! shortcut: the snowpack itself (dfo-terrain `snow::runtime::SnowfallRuntime`) is not run: it needs a `SnowWorld`
//! over the app's streamed ground and the coverage masks, and its surfaces need the snow surface pass, which dfo-render
//! does not hold. Stand the runtime here once the pass exists; this host already holds the frame it would be handed.

use dfo_assets::maps::world_climate_settings;
use dfo_hosts::snowfall::{snow_frame, snowfall_on, snowless_ground, SnowFrame};
use dfo_hosts::weather::Weather;

use super::HostFrame;

#[derive(Debug, Default)]
pub struct SnowfallHost {
    /// The climate the desert's word was read for.
    climate: Option<i32>,
    desert: bool,
    was_inside: Option<bool>,
    /// The crossings in and out the runtime would be reset at.
    pub resets: u32,
    /// The last frame's word to the snowpack (None: the host stands down, off an Enhanced skin).
    pub frame: Option<SnowFrame>,
    /// The game's seconds by the event clock (the snow's pace).
    pub game_seconds: f64,
}

impl SnowfallHost {
    /// `frame(f)`: outdoors and in (the JS calls it indoors too, with no player).
    pub fn frame(&mut self, f: &HostFrame) {
        if !f.enhanced {
            self.frame = None;
            return;
        }
        let inside = !f.outside;
        if self.was_inside.is_some_and(|w| w != inside) {
            self.resets += 1;
        }
        self.was_inside = Some(inside);
        let ci = f.view.climate.map_or(0, i32::from);
        if self.climate != Some(ci) {
            self.climate = Some(ci);
            // shortcut: no texture pack's winter set is read in the app, so none draws without snow
            self.desert = snowless_ground(world_climate_settings(ci).climate_type, false);
        }
        self.game_seconds = (f64::from(f.view.minute) * 60.0).floor();
        let weather = Weather::from_word(&f.view.weather).unwrap_or_default();
        // the mod's General.Enabled is on by default; the kill door `?snowfall=off` has no command line here
        let on = snowfall_on(true, None);
        self.frame = Some(snow_frame(on, f.view.overworld, weather, self.desert));
    }
}
