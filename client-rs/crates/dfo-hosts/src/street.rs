//! The street frame's look, classic lane (src/scenes/exterior.js and src/scenes/world.js `frame`): the sun, ambient and indirect
//! light by the clock and the weather, the weather's fog over the sky's clear colour, the lanterns at their hours
//! with the player's own lights first, the sky panorama's pick, the town glass, what falls and which ambience plays.
//!
//! Left out, named: the enhanced lane (the procedural dome, volumetric clouds, the moons' light, the weather front's
//! blend, the cloud's shadow on the sun, lightning strobes and distant storms, Dynamic Skies). The classic lane takes
//! none of them; each is 1 or absent there. Also left out: the fortress hold's own fires (WOD4's hold lights, which
//! burn at every hour in their own colours), and the carried mask on the player's lights (dfo-render's PointLight has
//! no flag for the shadow pass to read).

use dfo_intent::WorldView;
use dfo_render::lights::{nearest_lights, player_torch_light, TORCH_OFFSET};
use dfo_render::renderer::MAX_POINT_LIGHTS;
use dfo_render::sky::{sky_frame_for_time, sky_index};
use dfo_render::{Fog, Lighting, PointLight};

use crate::clock::{
    exterior_ambient, indirect_light_scale, is_city_lights_on, is_night, sun_direction, sun_scale,
    window_style_for_time, INDIRECT_LIGHT_COLOR, INDIRECT_LIGHT_RANGE, SUN_RIG_COLOR,
};
use crate::weather::{
    ambience_for_exterior, fall_for_weather, fog_factor, fog_for_weather, outdoor_fog_color, scale_fog_for_distance,
    weather_sunlight_scale, Ambience, Fall, FogMode, FogSetting, Weather,
};

/// src/world/city/cityLights.js CITY_LIGHT_COLOR: every street light's one colour, the player's own included.
pub const CITY_LIGHT_COLOR: [f32; 3] = [1.0; 3];
/// How far out the sky's fog mix is measured (src/scenes/exterior.js `fogFactor(fogNow, 800)`).
const SKY_FOG_DISTANCE: f64 = 800.0;

/// What the street frame reads beside the [`WorldView`] (the view carries no weather or sky yet: see the crate's
/// wiring list).
#[derive(Clone, Debug, PartialEq)]
pub struct Street<'a> {
    /// The server's weather word here.
    pub weather: Weather,
    /// The calendar's winter (the sun's winter scale).
    pub winter: bool,
    /// The calendar season the sky adds in normal weather: Fall 0, Spring 1, Summer 2, Winter 3.
    pub season: i32,
    /// The climate's sky base (dfo-assets climate settings).
    pub sky_base: i32,
    /// The sky's WeatherStyle (0 normal, 4/5 rain, 6/7 snow), as the weather's sky roll left it.
    pub weather_style: i32,
    /// The Land View Distance setting (src/scenes/world.js scales the linear haze by it; src/scenes/exterior.js keeps DFU's 3).
    pub terrain_distance: f64,
    /// The player's Night Brightness setting (Enhancements/NightAmbientLightScale), 0..1.
    pub night_ambient_scale: f64,
    /// The shown panorama's clear colour (dfo_render::SkyPanorama::clear_color), 0..1.
    pub sky_clear: [f64; 3],
    /// Where the player's feet stand and how the body faces (the torch's yaw).
    pub feet: [f32; 3],
    /// The town's lanterns, their ranges as their flicker left them this frame.
    pub lamps: &'a [PointLight],
    /// The Light effect's candle, if lit (marks::candle): the first light of all.
    pub candle: Option<PointLight>,
    /// The other near lights the player's frame adds after the torch (a camp's fire, dropped torches).
    pub carried: &'a [PointLight],
}

/// The street frame's answer.
#[derive(Clone, Debug, PartialEq)]
pub struct StreetLook {
    pub lighting: Lighting,
    /// The SKY##.DAT index and the day frame, or `None` frame for the night sky (NITE##I0.IMG).
    pub sky_index: i32,
    pub sky_frame: Option<i32>,
    /// The town glass's emission (renderer's window emission uniform).
    pub window_emission: [f32; 3],
    pub fall: Option<Fall>,
    pub ambience: Ambience,
    /// withPlayerLights' carried mask over `lighting.points`: the candle and the hand's torch, which sit first
    /// (dfo-render's `Renderer::set_carried`). The camp fires and dropped torches after them are not carried.
    pub carried: u16,
}

fn f3(v: [f64; 3]) -> [f32; 3] {
    v.map(|c| c as f32)
}

fn render_fog(f: FogSetting) -> Fog {
    match f.mode {
        FogMode::Linear { start, end } => Fog::Linear { start: start as f32, end: end as f32 },
        FogMode::Exp { density } => Fog::Exp { density: density as f32 },
    }
}

fn hand_torch(s: &Street, view: &WorldView) -> Option<PointLight> {
    player_torch_light(s.feet, view.pose.yaw, view.torch, TORCH_OFFSET, CITY_LIGHT_COLOR)
}

/// The street's light alone: the clock's and the weather's.
pub fn street_lighting(minute: f64, s: &Street, view: &WorldView) -> Lighting {
    let ws = weather_sunlight_scale(s.weather, s.winter);
    let ambient = f3(exterior_ambient(minute, s.night_ambient_scale, ws));
    let sun = (sun_scale(minute) * ws) as f32;
    let sun_color = f3(SUN_RIG_COLOR);
    let i_scale = indirect_light_scale(minute) * ws;
    let fog = scale_fog_for_distance(fog_for_weather(s.weather), s.terrain_distance);
    let mut points: Vec<PointLight> = Vec::new();
    // The candle, the hand's torch, the other near lights, then the lanterns by the clock (withPlayerLights).
    points.extend(s.candle);
    points.extend(hand_torch(s, view));
    points.extend_from_slice(s.carried);
    if is_city_lights_on(minute) {
        points.extend(nearest_lights(s.lamps, view.pose.eye, MAX_POINT_LIGHTS, 0.0));
    }
    points.truncate(MAX_POINT_LIGHTS);
    for p in &mut points {
        p.color = CITY_LIGHT_COLOR;
    }
    Lighting {
        light_dir: f3(sun_direction(minute)),
        sun_scale: sun,
        sun_color,
        ambient,
        fog: render_fog(fog),
        fog_color: f3(outdoor_fog_color(fog, s.sky_clear)),
        points,
        indirect_pos: view.pose.eye,
        indirect_range: INDIRECT_LIGHT_RANGE as f32,
        indirect_color: f3(INDIRECT_LIGHT_COLOR.map(|c| c * i_scale)),
        // BB_FS: the ambient as the tint (the classic lane has no moon), half the sun beside it.
        flat_tint: ambient,
        flat_sun: sun_color.map(|c| c * sun * 0.5),
        sky_fog_mix: if fog.exclude_sky { 0.0 } else { (1.0 - fog_factor(fog, SKY_FOG_DISTANCE)) as f32 },
        ..Lighting::default()
    }
}

/// The whole street look for the view's minute.
pub fn street_look(view: &WorldView, s: &Street) -> StreetLook {
    let minute = view.minute as f64;
    StreetLook {
        lighting: street_lighting(minute, s, view),
        sky_index: sky_index(s.sky_base, s.weather_style, s.season),
        sky_frame: sky_frame_for_time(view.minute as i32, s.weather_style),
        window_emission: f3(window_style_for_time(minute).emission()),
        fall: fall_for_weather(s.weather),
        ambience: ambience_for_exterior(s.weather, is_night(minute)),
        carried: (1u16 << (s.candle.is_some() as u32 + hand_torch(s, view).is_some() as u32)) - 1,
    }
}

/// src/world/climateSwaps.js isExteriorWindow (DFU's ClimateSwaps.IsExteriorWindow): whether a TEXTURE record is a window
/// whose glass (palette index 0xff) wears the window style.
/// shortcut: the twelve records whose glass is another colour (src/world/exteriorGlass.js) get DFU's empty mask, so no
/// glow; port that table if those castles and desert homes should light at night.
pub fn is_exterior_window(archive: u16, record: u16) -> bool {
    if (375..=379).contains(&archive) || archive == 210 || archive == 280 {
        return false;
    }
    if matches!((archive, record), (36, 2) | (151, 3) | (154, 3) | (351, 3) | (171, 2) | (172, 3) | (173, 3)) {
        return true;
    }
    match archive % 100 {
        9 | 10 | 12..=15 | 26 | 27 | 35 | 36 | 38 | 39 | 42 | 43 | 58 | 59 | 61 | 62 | 64 | 65 => record == 3,
        75..=77 => true,
        79 | 80 => record == 0 || record == 2,
        82 | 83 => record == 0,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::Pose;

    fn street(weather: Weather, lamps: &[PointLight]) -> Street<'_> {
        Street {
            weather,
            winter: false,
            season: 2,
            sky_base: 16,
            weather_style: if weather == Weather::Rain { 4 } else { 0 },
            terrain_distance: 3.0,
            night_ambient_scale: 1.0,
            sky_clear: [0.3, 0.55, 0.8],
            feet: [0.0; 3],
            candle: None,
            lamps,
            carried: &[],
        }
    }

    fn view(minute: u16, torch: f32) -> WorldView {
        WorldView { minute, torch, pose: Pose { eye: [0.0, 1.6, 0.0], ..Pose::default() }, ..WorldView::default() }
    }

    #[test]
    fn windows_are_the_records_dfus_table_names() {
        // Pinned from a Node run of src/world/climateSwaps.js isExteriorWindow.
        let cases = [
            ((9, 3), true),
            ((9, 2), false),
            ((309, 3), true),
            ((376, 0), false),
            ((210, 3), false),
            ((175, 1), true),
            ((180, 2), true),
            ((180, 1), false),
            ((183, 0), true),
            ((36, 2), true),
            ((136, 2), false),
            ((171, 2), true),
            ((71, 2), false),
        ];
        for ((a, r), want) in cases {
            assert_eq!(is_exterior_window(a, r), want, "{a} {r}");
        }
    }

    #[test]
    fn a_clear_noon_is_lit_by_the_sun_and_hazed_to_the_sky() {
        let lamp = PointLight { pos: [3.0, 2.0, 0.0], range: 5.0, color: [0.1; 3] };
        let l = street_look(&view(720, 0.0), &street(Weather::Sunny, &[lamp]));
        assert!((l.lighting.sun_scale - 0.54).abs() < 1e-6, "rig 0.6 x the curve's 0.9 at noon");
        assert_eq!(l.lighting.ambient, exterior_ambient(720.0, 1.0, 1.0).map(|c| c as f32));
        assert_eq!(l.lighting.fog, Fog::Linear { start: 0.0, end: 2400.0 });
        assert_eq!(l.lighting.fog_color, [0.3, 0.55, 0.8]);
        assert_eq!(l.lighting.sky_fog_mix, 0.0);
        assert!(l.lighting.points.is_empty(), "no lanterns at noon");
        assert_eq!((l.sky_index, l.sky_frame), (18, Some(32)));
        assert_eq!(l.ambience, Ambience::SunnyDay);
        assert_eq!(l.fall, None);
        assert_eq!(l.carried, 0, "nothing in hand");
        assert_eq!(l.lighting.flat_sun, l.lighting.sun_color.map(|c| c * l.lighting.sun_scale * 0.5));
    }

    #[test]
    fn a_rainy_night_lights_the_lanterns_after_the_players_own_lights() {
        let lamps: Vec<PointLight> =
            (0..20).map(|i| PointLight { pos: [i as f32, 2.0, 0.0], range: 5.0, color: [0.2; 3] }).collect();
        let candle = PointLight { pos: [0.0, 1.0, 1.4], range: 15.0, color: [1.0; 3] };
        let s = Street { candle: Some(candle), ..street(Weather::Rain, &lamps) };
        let l = street_look(&view(1380, 14.0), &s);
        assert_eq!(l.lighting.sun_scale, 0.0);
        assert_eq!(l.lighting.ambient, [0.25; 3]);
        assert_eq!(l.lighting.points.len(), MAX_POINT_LIGHTS);
        assert_eq!(l.lighting.points[0].pos, candle.pos, "the candle first");
        assert_eq!(l.lighting.points[1].range, 14.0, "then the torch");
        assert_eq!(l.lighting.points[2].pos, [0.0, 2.0, 0.0], "then the nearest lantern");
        assert_eq!(l.carried, 0b11, "the candle and the torch are carried, the lanterns not");
        assert!(l.lighting.points.iter().all(|p| p.color == CITY_LIGHT_COLOR));
        assert_eq!(l.lighting.fog, Fog::Exp { density: 0.003 });
        assert_eq!((l.sky_index, l.sky_frame), (20, Some(0)), "a rainy night shows day frame 0");
        assert_eq!((l.ambience, l.fall), (Ambience::Rain, Some(Fall::Rain)));
        assert_eq!(l.window_emission, crate::clock::WindowStyle::Night.emission().map(|c| c as f32));
    }
}
