//! An exterior's look each frame: dfo-hosts' street (the light by the clock and the weather, the lanterns at their
//! hours, the sky's pick, what falls) and dfo-terrain's water (the sheets' clock and wind, the underwater fog). The
//! world says the weather word and the season; the rest is the client's own.

use dfo_hosts::clock::{daylight_scale, is_night};
use dfo_hosts::street::{street_look, Street};
use dfo_hosts::weather::{weather_sunlight_scale, Fall, Weather};
use dfo_intent::WorldView;
use dfo_render::sky::{sky_frame_for_time, sky_index};
use dfo_render::{Fog, FxFrame, Lighting, PointLight, WaterFrame, WaterSheet};
use dfo_scene::build::EYE_HEIGHT;
use dfo_terrain::bed::water_frame;
use dfo_terrain::deep::{
    daylight_factor, presentation_water_line_for_fog, underwater_fog_color, underwater_fog_density_max,
    world_y_to_block_water_level, SwimState, DEFAULT_UNDERWATER_FOG_COLOR,
};

/// The Land View Distance src/scenes/exterior.js keeps (DFU's 3), and the settings' midpoints (Night Brightness full, the fog
/// sliders at half).
// shortcut: fixed settings; read them from the client's settings when it keeps these.
const TERRAIN_DISTANCE: f64 = 3.0;
const NIGHT_AMBIENT_SCALE: f64 = 1.0;
const FOG_SLIDER: f64 = 0.5;
/// The swimmer's capsule centre under the eye: no motor runs here, so the eye stands for the body.
// shortcut: the camera, not the motor's capsule; feed SwimState::step from dfo-motor when the client runs it.
const EYE_OVER_CENTRE: f32 = 0.8;

/// The world's weather word as dfo-hosts reads it; an unknown or empty word is fair weather.
pub fn weather(view: &WorldView) -> Weather {
    Weather::from_word(&view.weather).unwrap_or_default()
}

/// The sky's WeatherStyle: the world's roll when it sends one, else the weather's (0 normal, 4 rain, 6 snow).
fn weather_style(view: &WorldView) -> i32 {
    if let Some(s) = view.weather_style {
        return s as i32;
    }
    match weather(view) {
        Weather::Rain | Weather::Thunder => 4,
        Weather::Snow => 6,
        _ => 0,
    }
}

/// The SKY##.DAT index and the day frame over climate `sky_base` (None: the night).
pub fn sky_pick(view: &WorldView, sky_base: i32) -> (i32, Option<i32>) {
    let style = weather_style(view);
    (sky_index(sky_base, style, view.season as i32), sky_frame_for_time(view.minute as i32, style))
}

/// The sea's height under `sheets`: their lowest vertex, placed by its model.
pub fn sea_y(sheets: &[WaterSheet]) -> Option<f32> {
    let low = |s: &WaterSheet| s.positions.chunks_exact(3).map(|p| p[1] + s.model[13]).fold(f32::MAX, f32::min);
    sheets.iter().map(low).min_by(f32::total_cmp).filter(|y| *y < f32::MAX)
}

/// The exterior's frame state: the head's underwater hysteresis and the shown sky's clear colour.
#[derive(Default)]
pub struct Outdoor {
    swim: SwimState,
    pub sky_clear: [f64; 3],
}

/// One frame's look.
pub struct Look {
    pub lighting: Lighting,
    /// The window style's glow for `Renderer::set_window_emission`, and the carried mask for `set_carried`.
    pub window_emission: [f32; 3],
    pub carried: u16,
    pub fx: FxFrame,
    pub water: WaterFrame,
}

impl Outdoor {
    /// Forget the swim state, as a new place starts above water.
    pub fn leave_water(&mut self) {
        self.swim.clear();
    }

    /// The look of `view` under climate `sky_base` at `seconds` of real time, with the town's `lamps` and the camera
    /// at `cam_y` over a sea at `sea` (None: no water about).
    pub fn look(
        &mut self,
        view: &WorldView,
        sky_base: i32,
        lamps: &[PointLight],
        seconds: f64,
        sea: Option<f32>,
        cam_y: f32,
    ) -> Look {
        let w = weather(view);
        let eye = view.pose.eye;
        let street = Street {
            weather: w,
            winter: view.winter.unwrap_or(view.season == 3),
            season: view.season as i32,
            sky_base,
            weather_style: weather_style(view),
            terrain_distance: TERRAIN_DISTANCE,
            night_ambient_scale: NIGHT_AMBIENT_SCALE,
            sky_clear: self.sky_clear,
            feet: [eye[0], eye[1] - EYE_HEIGHT as f32, eye[2]],
            lamps,
            candle: None,
            carried: &[],
        };
        let look = street_look(view, &street);
        let mut lighting = look.lighting;
        let falling = look.fall.and_then(Fall::precip);
        let rain = matches!(look.fall, Some(Fall::Rain | Fall::Storm)) as u8 as f64;
        match sea {
            Some(sea)
                if self.swim.presentation_underwater(sea as f64, cam_y as f64, (cam_y - EYE_OVER_CENTRE) as f64) =>
            {
                let line = presentation_water_line_for_fog(sea as f64, cam_y as f64);
                let level = world_y_to_block_water_level(line) as f32;
                let t = dfo_render::screen::underwater_t(level, cam_y).min(1.0);
                let minute = view.minute as f64;
                let day =
                    daylight_factor(is_night(minute), daylight_scale(minute), weather_sunlight_scale(w, street.winter));
                let c = underwater_fog_color(day, DEFAULT_UNDERWATER_FOG_COLOR);
                lighting.fog =
                    Fog::Exp { density: underwater_fog_density_max(FOG_SLIDER, FOG_SLIDER) as f32 * t.max(0.0) };
                lighting.fog_color = [c[0] as f32, c[1] as f32, c[2] as f32];
                lighting.sky_fog_mix = 1.0;
            }
            Some(_) => {}
            None => self.swim.clear(),
        }
        Look {
            lighting,
            window_emission: look.window_emission,
            carried: look.carried,
            fx: FxFrame { precip: falling.map(|m| (m, seconds)), ..FxFrame::default() },
            // shortcut: calm wind and the default sky colours; take the weather front's wind row and the sky's when
            // the seam carries them.
            water: water_frame(seconds, None, rain, None, false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::Pose;

    fn sheet(y: f32, lift: f32) -> WaterSheet {
        let mut model = dfo_render::IDENTITY;
        model[13] = lift;
        WaterSheet {
            positions: vec![0.0, y, 0.0, 1.0, y + 2.0, 0.0],
            depths: vec![],
            indices: vec![],
            model,
            tile_size: 1.0,
            tile_dim: 1,
            tilemap: vec![],
            corners: vec![],
            body_color: [0.0; 3],
            puddles: vec![],
            open: false,
        }
    }

    fn view(minute: u16, weather: &str) -> WorldView {
        let pose = Pose { eye: [0.0, 10.0, 0.0], ..Pose::default() };
        WorldView { minute, weather: weather.into(), season: 2, pose, ..WorldView::default() }
    }

    #[test]
    fn the_sea_is_the_lowest_sheet() {
        assert_eq!(sea_y(&[sheet(3.0, 0.0), sheet(5.0, -4.0)]), Some(1.0));
        assert_eq!(sea_y(&[]), None);
    }

    #[test]
    fn rain_falls_and_wets_the_water_and_the_sky_takes_the_rain_style() {
        let mut o = Outdoor::default();
        let l = o.look(&view(720, "rain"), 16, &[], 3.0, None, 10.0);
        assert!(l.fx.precip.is_some() && l.water.rain == 1.0);
        let fair = o.look(&view(720, ""), 16, &[], 3.0, None, 10.0);
        assert!(fair.fx.precip.is_none() && fair.water.rain == 0.0);
        assert_eq!(sky_pick(&view(720, ""), 16).0, 18, "summer");
        assert_eq!(sky_pick(&view(720, "rain"), 16).0, 20, "the rain style");
        assert_eq!(sky_pick(&view(0, ""), 16).1, None, "the night");
    }

    #[test]
    fn under_the_sea_the_fog_turns_to_the_water_and_back() {
        let mut o = Outdoor::default();
        let dry = o.look(&view(720, ""), 16, &[], 0.0, Some(0.0), 10.0).lighting;
        let under = o.look(&view(720, ""), 16, &[], 0.0, Some(0.0), -3.0).lighting;
        assert!(matches!(under.fog, Fog::Exp { density } if density > 0.0), "{:?}", under.fog);
        assert_ne!(under.fog_color, dry.fog_color);
        let up = o.look(&view(720, ""), 16, &[], 0.0, Some(0.0), 10.0).lighting;
        assert_eq!(up.fog, dry.fog, "out of the water the dry fog is back");
    }
}
