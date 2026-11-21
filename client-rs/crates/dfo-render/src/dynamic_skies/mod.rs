//! Dynamic Skies 2.3.4 (BadLuckBurt and carademono), the logic half: src/systems/dynamicSkies/dynamicSkies.js (the
//! presets, the material, the moons, the sun, the fog colour, the lightning flash) and src/systems/dynamicSkies/dynamicSkiesRuntime.js
//! (BLBSkybox's life as one object the sky controller ticks: the weather event and its one-frame-late apply, the
//! day-part machine, the moons' orbits, `_WorldTime`, the fog colour every real second, the lightning listener).
//! Pure: the renderer takes what `tick` answers. The mod's files are vendored under `vendor/dynamic-skies/`.
//! The weather itself is the server's word; this only shows it.

pub mod lightning;
pub mod material;
pub mod moons;
pub mod presets;

use lightning::{FlashLight, LightningFlash};
use material::{apply_skybox_settings, init_material, Material};
use moons::{apply_lunar_phases, date_from_classic_minutes, moon_direction, PhaseState};
use presets::{
    fog_preset_key, fog_settings_from_presets, parse_html_color, parse_light_curve, parse_skybox_setting,
    srgb_to_linear, FogRow, FogRows, SkyboxSetting, WEATHER_PRESET,
};
use std::collections::HashMap;
use std::path::Path;

/// src/world/worldClock.js's sun rig (dfo-hosts' clock.rs holds the same; dfo-render cannot reach it).
const SUN_RIG_INTENSITY: f64 = 0.6;
const SUN_RIG_COLOR: [f64; 3] = [0.8161765, 0.954361, 1.0];
const DAWN_MINUTE: f64 = 360.0;
const DAY_RANGE: f64 = 720.0;

/// The skybox pass's fog interval: the mod re-colours the fog when a real second has passed.
pub const FOG_COLOR_INTERVAL_SECONDS: f64 = 1.0;
/// Unity's Time.maximumDeltaTime: the most a frame's delta carries.
pub const MAX_DELTA_SECONDS: f64 = 1.0 / 3.0;

/// The day parts (BLBSkybox's DayParts).
pub mod day_parts {
    pub const NONE: u8 = 0;
    pub const DAWN: u8 = 1;
    pub const DAWN_END: u8 = 2;
    pub const MORNING: u8 = 3;
    pub const MIDDAY: u8 = 4;
    pub const DUSK: u8 = 5;
    pub const DUSK_END: u8 = 6;
    pub const EVENING: u8 = 7;
    pub const NIGHT: u8 = 8;
}
use day_parts::*;

/// isHourDayPart, folded: the part an hour is in, in Update's own test order.
pub fn day_part_of_hour(hour: f64) -> u8 {
    match hour {
        h if (4.0..6.0).contains(&h) => DAWN,
        6.0 => DAWN_END,
        h if (16.0..18.0).contains(&h) => DUSK,
        18.0 => DUSK_END,
        h if (0.0..4.0).contains(&h) => NIGHT,
        h if (7.0..12.0).contains(&h) => MORNING,
        h if (12.0..16.0).contains(&h) => MIDDAY,
        h if h >= 19.0 => EVENING,
        _ => NONE,
    }
}

/// getWeatherIndex: 1 in the Evening and the Night (no *Night.json ships, so index 1 is index 0).
pub fn weather_index_of(part: u8) -> usize {
    usize::from(part == EVENING || part == NIGHT)
}

/// Update's `dayTime` flag per part.
pub fn day_time_of(part: u8) -> bool {
    matches!(part, DAWN_END | DUSK | MORNING | MIDDAY)
}

fn wrap_minute(m: f64) -> f64 {
    ((m % 1440.0) + 1440.0) % 1440.0
}

/// UpdateWorldTime: _WorldTime, the seconds of the day.
pub fn world_time_seconds(minute_of_day: f64) -> f64 {
    wrap_minute(minute_of_day) * 60.0
}

/// SunlightManager's time over the INT minute, unclamped (the sun keeps turning under the horizon all night).
pub fn sun_curve_time(minute_of_day: f64) -> f64 {
    (wrap_minute(minute_of_day).floor() - DAWN_MINUTE) / DAY_RANGE
}

/// The direction to the sun, unclamped: (cos, sin, 0)(180 * time).
pub fn sun_light_direction(minute_of_day: f64) -> [f64; 3] {
    let t = sun_curve_time(minute_of_day);
    [(std::f64::consts::PI * t).cos(), (std::f64::consts::PI * t).sin(), 0.0]
}

/// src/world/worldClock.js evaluateCurve: Unity AnimationCurve.Evaluate, Hermite between keys, clamped at the ends.
pub fn evaluate_curve(keys: &[[f64; 4]], t: f64) -> f64 {
    if t <= keys[0][0] {
        return keys[0][1];
    }
    let last = keys[keys.len() - 1];
    if t >= last[0] {
        return last[1];
    }
    let mut i = 0;
    while t > keys[i + 1][0] {
        i += 1;
    }
    let [t0, v0, _, out_slope] = keys[i];
    let [t1, v1, in_slope, _] = keys[i + 1];
    let dt = t1 - t0;
    let s = (t - t0) / dt;
    let s2 = s * s;
    let s3 = s2 * s;
    let h00 = 2.0 * s3 - 3.0 * s2 + 1.0;
    let h10 = s3 - 2.0 * s2 + s;
    let h01 = -2.0 * s3 + 3.0 * s2;
    let h11 = s3 - s2;
    h00 * v0 + h10 * dt * out_slope + h01 * v1 + h11 * dt * in_slope
}

/// _LightColor0 in the skybox pass: the sun rig's colour, linearised, times its intensity on the light curve.
pub fn sun_light_color(minute_of_day: f64, light_curve: &[[f64; 4]], weather_scale: f64) -> [f64; 3] {
    let t = sun_curve_time(minute_of_day).clamp(0.0, 1.0);
    let intensity = SUN_RIG_INTENSITY * evaluate_curve(light_curve, t) * weather_scale;
    SUN_RIG_COLOR.map(|c| srgb_to_linear(c) * intensity)
}

/// Mathf.SmoothStep(from, to, t).
pub fn mathf_smooth_step(from: f64, to: f64, t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    let t = -2.0 * t * t * t + 3.0 * t * t;
    to * t + from * (1.0 - t)
}

/// setFogColor's colour (sRGB) from the preset's FogDayColor and the sun's height, or None when it does not parse.
pub fn fog_color_now(setting: &SkyboxSetting, atmosphere_lerp_duration: f64, sun_y: f64) -> Option<[f64; 3]> {
    let day = parse_html_color(setting.fog_day_color.as_deref())?;
    let lerp = (mathf_smooth_step(atmosphere_lerp_duration, 0.0, sun_y) / 0.66).clamp(0.0, 1.0);
    let t = (lerp * lerp).clamp(0.0, 1.0);
    Some([day[0] * (1.0 - t), day[1] * (1.0 - t), day[2] * (1.0 - t)])
}

/// getWindDirection: Random.Range(0, 360).
pub fn wind_direction_roll(rng: &mut dyn FnMut() -> f64) -> f64 {
    rng() * 360.0
}

/// InitSnow's pixel-snow numbers: sizes as viewport fractions, the count x1000 (read and never applied).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PixelSnow {
    pub min_particle_size: f64,
    pub max_particle_size: f64,
    pub max_particles: f64,
}

pub fn pixel_snow_settings(s: &SkySettings) -> PixelSnow {
    PixelSnow {
        min_particle_size: s.min_particle_size / 100000.0,
        max_particle_size: s.max_particle_size / 100000.0,
        max_particles: (s.max_particles * 1000.0).trunc(),
    }
}

/// The mod's modsettings values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkySettings {
    /// The FogDensity slider, 1..10.
    pub density_setting: f64,
    pub activate_pixel_snow: bool,
    pub min_particle_size: f64,
    pub max_particle_size: f64,
    pub max_particles: f64,
}

impl Default for SkySettings {
    fn default() -> Self {
        SkySettings {
            density_setting: 1.0,
            activate_pixel_snow: false,
            min_particle_size: 100.0,
            max_particle_size: 300.0,
            max_particles: 20.0,
        }
    }
}

/// The mod's text files: SkyboxSettings and FogSettings by file stem, and LightCurve.json.
#[derive(Clone, Debug, Default)]
pub struct SkyAssets {
    pub presets: HashMap<String, String>,
    pub fog_presets: HashMap<String, String>,
    pub light_curve: String,
}

impl SkyAssets {
    /// src/systems/dynamicSkies/dynamicSkiesAssets.js: the vendored tree's JSON (`vendor/dynamic-skies` from the repo root).
    pub fn from_dir(dir: &Path) -> Result<SkyAssets, String> {
        let read_dir = |sub: &str| -> Result<HashMap<String, String>, String> {
            let mut out = HashMap::new();
            for e in std::fs::read_dir(dir.join(sub)).map_err(|e| format!("{sub}: {e}"))? {
                let p = e.map_err(|e| e.to_string())?.path();
                if p.extension().is_some_and(|x| x == "json") {
                    let stem = p.file_stem().unwrap().to_string_lossy().into_owned();
                    out.insert(stem, std::fs::read_to_string(&p).map_err(|e| e.to_string())?);
                }
            }
            Ok(out)
        };
        let curve = dir.join("LightCurveSettings/LightCurve.json");
        Ok(SkyAssets {
            presets: read_dir("SkyboxSettings")?,
            fog_presets: read_dir("FogSettings")?,
            light_curve: std::fs::read_to_string(curve).map_err(|e| format!("LightCurve.json: {e}"))?,
        })
    }
}

/// What a frame hands the sky (BLBSkybox.Update, exterior and playing).
#[derive(Clone, Copy, Debug)]
pub struct SkyFrame<'a> {
    pub minute_of_day: f64,
    pub classic_minutes: f64,
    pub weather: &'a str,
    /// Real seconds, monotonic (Time.time).
    pub seconds: f64,
    /// Real seconds this frame.
    pub dt: f64,
    /// WeatherManager's sunlight ScaleFactor.
    pub weather_scale: f64,
    pub player_pos: Option<[f64; 3]>,
}

/// The renderer's state for a frame (the material is `DynamicSkies::mat`).
#[derive(Clone, Debug, PartialEq)]
pub struct SkyTick {
    pub sun_dir: [f64; 3],
    pub light_color: [f64; 3],
    pub clear_color: [f64; 3],
    pub fog_color: Option<[f64; 3]>,
    pub weather: String,
    pub phases: (PhaseState, PhaseState),
}

/// src/systems/dynamicSkies/dynamicSkiesRuntime.js DynamicSkies: the instance.
pub struct DynamicSkies {
    rng: Box<dyn FnMut() -> f64>,
    pub settings: SkySettings,
    skybox_settings: HashMap<&'static str, SkyboxSetting>,
    pub fog_settings: FogRows,
    pub light_curve: Vec<[f64; 4]>,
    pub mat: Material,
    pub current_day_part: u8,
    pub day_time: bool,
    pub hour: f64,
    pub minutes: f64,
    pub current_weather: String,
    force_weather_update: bool,
    pending_weather: bool,
    pub pending_weather_type: String,
    pending_skybox_settings: Option<SkyboxSetting>,
    pub pending_wind_direction: f64,
    seen_weather: Option<String>,
    pub lightning_flash: LightningFlash,
    /// The OnPlayEffect invocation list, as a count (C# multicast keeps duplicates).
    pub lightning_subscriptions: u32,
    lightning_coroutine: bool,
    /// RenderSettings.fogColor, sRGB.
    pub fog_color: Option<[f64; 3]>,
    last_fog_update: Option<f64>,
    pub player_inside: bool,
    pub pixel_snow: Option<PixelSnow>,
    pub phases: Option<(PhaseState, PhaseState)>,
    seconds: Option<f64>,
    inside_since: Option<f64>,
    sun_dir: Option<[f64; 3]>,
    /// The lightning light this frame.
    pub lightning_light: Option<FlashLight>,
}

impl DynamicSkies {
    /// BLBSkybox.Init. `rng` is Unity's Random.value; `classic_minutes` puts the orbits on the material at once.
    pub fn new(
        assets: &SkyAssets,
        settings: SkySettings,
        mut rng: Box<dyn FnMut() -> f64>,
        classic_minutes: Option<f64>,
    ) -> Result<DynamicSkies, String> {
        let mut skybox_settings = HashMap::new();
        for (weather, name) in WEATHER_PRESET {
            let text = assets.presets.get(name).ok_or_else(|| format!("Dynamic Skies: no {name}"))?;
            skybox_settings.insert(weather, parse_skybox_setting(text)?);
        }
        let fog_settings =
            fog_settings_from_presets(&|n| assets.fog_presets.get(n).cloned(), settings.density_setting)?;
        let light_curve = parse_light_curve(&assets.light_curve)?;
        let mut mat = init_material(wind_direction_roll(&mut *rng));
        let phases = classic_minutes.map(|m| apply_lunar_phases(&mut mat, &date_from_classic_minutes(m)));
        let mut sky = DynamicSkies {
            rng,
            settings,
            skybox_settings,
            fog_settings,
            light_curve,
            mat,
            current_day_part: NONE,
            day_time: false,
            hour: 0.0,
            minutes: 0.0,
            current_weather: "sunny".into(),
            force_weather_update: true,
            pending_weather: false,
            pending_weather_type: "sunny".into(),
            pending_skybox_settings: None,
            pending_wind_direction: 0.0,
            seen_weather: None,
            lightning_flash: LightningFlash::default(),
            lightning_subscriptions: 0,
            lightning_coroutine: false,
            fog_color: None,
            last_fog_update: None,
            player_inside: false,
            pixel_snow: settings.activate_pixel_snow.then(|| pixel_snow_settings(&settings)),
            phases,
            seconds: None,
            inside_since: None,
            sun_dir: None,
            lightning_light: None,
        };
        sky.on_weather_change("sunny");
        sky.set_fog_distance("sunny");
        Ok(sky)
    }

    pub fn weather_index(&self) -> usize {
        weather_index_of(self.current_day_part)
    }

    /// A weather's preset, Sunny for a word the mod does not know.
    fn setting_or_sunny(&self, weather: &str) -> &SkyboxSetting {
        self.skybox_settings.get(weather).unwrap_or(&self.skybox_settings["sunny"])
    }

    /// WeatherManager.OnWeatherChange.
    pub fn on_weather_change(&mut self, weather: &str) {
        if self.pending_weather {
            return;
        }
        if weather != self.current_weather || self.force_weather_update {
            self.force_weather_update = false;
            self.pending_weather_type = weather.to_string();
            self.pending_wind_direction = wind_direction_roll(&mut *self.rng);
            self.pending_skybox_settings = Some(self.setting_or_sunny(weather).clone());
            self.pending_weather = true;
            // the listener follows the pending type, as the mod keeps it (a count; see setInside)
            if self.pending_weather_type == "thunder" {
                if !self.lightning_coroutine {
                    self.lightning_coroutine = true;
                    self.lightning_subscriptions += 1;
                }
            } else if self.lightning_coroutine {
                self.lightning_coroutine = false;
                self.lightning_subscriptions = self.lightning_subscriptions.saturating_sub(1);
            }
        }
    }

    /// ApplyPendingWeatherSettings.
    pub fn apply_pending_weather_settings(&mut self) {
        if self.pending_weather {
            if let Some(s) = self.pending_skybox_settings.take() {
                apply_skybox_settings(&mut self.mat, &s);
                self.pending_skybox_settings = Some(s);
            }
            self.current_weather = self.pending_weather_type.clone();
            self.set_fog_color();
            let w = self.pending_weather_type.clone();
            self.set_fog_distance(&w);
            self.pending_weather = false;
        }
    }

    /// SetFogDistance: _FogDistance from the preset.
    pub fn set_fog_distance(&mut self, weather: &str) {
        let d = self.setting_or_sunny(weather).fog_distance;
        self.mat.set_f("_FogDistance", d);
    }

    /// The world's fog row for a weather.
    pub fn fog_settings_for(&self, weather: &str) -> &FogRow {
        self.fog_settings.get(fog_preset_key(weather))
    }

    /// setFogColor: RenderSettings.fogColor and _FogColor from the current preset and the sun's height.
    fn set_fog_color(&mut self) {
        let Some(s) = self.skybox_settings.get(self.current_weather.as_str()) else { return };
        if let Some(c) = parse_html_color(s.fog_day_color.as_deref()) {
            self.mat.set_v("_FogDayColor", &c);
        }
        let c = fog_color_now(s, self.mat.f("_AtmosphereLerpDuration"), self.sun_dir.map_or(0.0, |d| d[1]));
        if c.is_some() {
            self.fog_color = c;
        }
        if let Some(f) = self.fog_color {
            self.mat.set_v("_FogColor", &[f[0], f[1], f[2], 1.0]);
        }
    }

    /// SaveLoadManager_OnLoad: force the loaded weather through. None (a jump without the sim's word): the next
    /// tick forces whatever word it brings.
    pub fn weather_jump(&mut self, weather: Option<&str>) {
        let Some(weather) = weather else {
            self.seen_weather = None;
            return;
        };
        self.force_weather_update = true;
        self.pending_weather = false;
        self.on_weather_change(weather);
        self.force_weather_update = false;
        self.pending_weather = true;
    }

    pub fn lightning_listening(&self) -> bool {
        self.lightning_subscriptions > 0
    }

    /// LightningFlashListener.HandleOnPlayEffect: outside, one roll per subscription. `storm` whether the clip that
    /// played is a storm clip. Whether a flash was rolled.
    pub fn on_ambient_effect(&mut self, player_pos: [f64; 3], storm: bool) -> bool {
        if self.player_inside || self.lightning_subscriptions == 0 || !storm {
            return false;
        }
        let mut hit = false;
        for _ in 0..self.lightning_subscriptions {
            hit = self.lightning_flash.start_flash(&mut *self.rng, player_pos) || hit;
        }
        hit
    }

    /// Interior / ExteriorTransitionEvent under Thunder: inside, one subscription dropped, the coroutine nulled and
    /// the flash killed; outside, one subscription added.
    pub fn set_inside(&mut self, inside: bool) {
        self.player_inside = inside;
        if self.pending_weather_type == "thunder" {
            if inside {
                self.lightning_subscriptions = self.lightning_subscriptions.saturating_sub(1);
                self.lightning_coroutine = false;
                self.lightning_flash.stop_all();
            } else {
                self.lightning_subscriptions += 1;
            }
        }
        // a flash a leaked subscription rolled runs on while inside: its real seconds are charged on the first frame out
        if inside {
            self.inside_since = self.seconds;
        }
    }

    /// BLBSkybox.Update for one frame.
    pub fn tick(&mut self, f: &SkyFrame) -> SkyTick {
        if let Some(since) = self.inside_since.take() {
            if f.seconds > since {
                self.lightning_flash.tick(&mut *self.rng, 0.0, None);
                self.lightning_flash.tick(&mut *self.rng, f.seconds - since, None);
            }
        }
        self.seconds = Some(f.seconds);
        // the first word (and the word after a jump) is a load
        match &self.seen_weather {
            None => {
                self.seen_weather = Some(f.weather.to_string());
                self.weather_jump(Some(f.weather));
            }
            Some(seen) if seen != f.weather => {
                self.seen_weather = Some(f.weather.to_string());
                self.on_weather_change(f.weather);
            }
            _ => {}
        }
        self.sun_dir = Some(sun_light_direction(f.minute_of_day));
        if self.last_fog_update.is_none_or(|t| f.seconds - t >= FOG_COLOR_INTERVAL_SECONDS) {
            self.set_fog_color();
            self.last_fog_update = Some(f.seconds);
        }
        let m = wrap_minute(f.minute_of_day);
        self.hour = (m / 60.0).floor();
        self.minutes = (m % 60.0).floor();
        self.force_weather_update = true;
        let part = day_part_of_hour(self.hour);
        if part != NONE && part != self.current_day_part {
            self.day_time = day_time_of(part);
            self.current_day_part = part;
            let w = self.current_weather.clone();
            self.on_weather_change(&w);
        }
        let phases = apply_lunar_phases(&mut self.mat, &date_from_classic_minutes(f.classic_minutes));
        self.phases = Some(phases);
        self.mat.set_f("_WorldTime", world_time_seconds(f.minute_of_day));
        self.apply_pending_weather_settings();
        self.lightning_light = self.lightning_flash.tick(&mut *self.rng, f.dt, f.player_pos);
        SkyTick {
            sun_dir: self.sun_dir.unwrap(),
            light_color: sun_light_color(f.minute_of_day, &self.light_curve, f.weather_scale),
            clear_color: self.fog_color.unwrap_or([0.0; 3]),
            fog_color: self.fog_color,
            weather: self.current_weather.clone(),
            phases,
        }
    }

    /// Where a moon is now ("Moon" for Masser, "Secunda").
    pub fn moon_direction(&self, which: &str) -> [f64; 3] {
        moon_direction(&self.mat, which, self.mat.f("_WorldTime"))
    }
}
