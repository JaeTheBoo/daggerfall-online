//! The mod's preset files (src/systems/dynamicSkies/dynamicSkies.js): the HTML colours, the colour-space curves, the
//! SkyboxSettings, FogSettings and LightCurve structs with JsonUtility's semantics (an absent field is its default, the
//! flat sub-settings are JSON strings parsed a second time), and the five fog rows the mod installs.

use serde_json::Value;

/// loadAllSkyboxSettings: the preset per weather word (WeatherType.None == Sunny; the port's sandstorm and ashfall
/// take the presets their fog rows stand in for).
pub const WEATHER_PRESET: [(&str, &str); 9] = [
    ("sunny", "SkyboxSunny"),
    ("cloudy", "SkyboxCloudy"),
    ("overcast", "SkyboxOvercast"),
    ("fog", "SkyboxFog"),
    ("rain", "SkyboxRain"),
    ("thunder", "SkyboxThunder"),
    ("snow", "SkyboxSnow"),
    ("sandstorm", "SkyboxFog"),
    ("ashfall", "SkyboxOvercast"),
];

/// loadFogSettings' dictionary: which of the five fog settings each weather uses.
pub const FOG_PRESET_FOR_WEATHER: [(&str, &str); 9] = [
    ("sunny", "FogSunny"),
    ("cloudy", "FogSunny"),
    ("overcast", "FogOvercast"),
    ("fog", "FogHeavyFog"),
    ("rain", "FogRainy"),
    ("thunder", "FogRainy"),
    ("snow", "FogSnowy"),
    ("sandstorm", "FogHeavyFog"),
    ("ashfall", "FogSnowy"),
];

/// "Because game runs at timescale 12": the mod's own constant.
pub const TIMESCALE_FACTOR: f64 = 0.0833;

/// ColorUtility.TryParseHtmlString("#" + s) for the mod's "RRGGBBAA" strings: sRGB channels / 255.
pub fn parse_html_color(s: Option<&str>) -> Option<[f64; 4]> {
    let t = s?.trim();
    let t = t.strip_prefix('#').unwrap_or(t);
    if !(t.len() == 6 || t.len() == 8) || !t.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let h = if t.len() == 6 { format!("{t}FF") } else { t.to_string() };
    let ch = |i: usize| u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).unwrap() as f64 / 255.0;
    Some([ch(0), ch(1), ch(2), ch(3)])
}

/// Mathf.GammaToLinearSpace.
pub fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Mathf.LinearToGammaSpace.
pub fn linear_to_srgb(c: f64) -> f64 {
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn num(o: &Value, k: &str) -> f64 {
    o.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}
fn text(o: &Value, k: &str) -> Option<String> {
    o.get(k).and_then(Value::as_str).map(str::to_string)
}
fn vec4(o: &Value, k: &str) -> [f64; 4] {
    match o.get(k) {
        Some(v) if v.is_object() => [num(v, "x"), num(v, "y"), num(v, "z"), num(v, "w")],
        _ => [0.0; 4],
    }
}

/// BLBCloudsSetting.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CloudsSetting {
    pub clouds_texture_file: Option<String>,
    pub clouds_normal_texture_file: Option<String>,
    pub tiling_x: f64,
    pub tiling_y: f64,
    pub offset_x: f64,
    pub offset_y: f64,
    pub day_color: Option<String>,
    pub night_color: Option<String>,
    pub alpha_treshold: f64,
    pub alpha_max: f64,
    pub color_boost: f64,
    pub normal_effect: f64,
    pub normal_speed: f64,
    pub opacity: f64,
    pub speed: f64,
    pub direction: f64,
    pub bending: f64,
    pub blend_speed: f64,
    pub blend_scale: f64,
    pub blend_lb: f64,
    pub blend_ub: f64,
    pub sun_color_scale: f64,
    pub sun_color_lerp_scale: f64,
    pub sun_color: Option<String>,
}

fn clouds_setting(o: &Value) -> CloudsSetting {
    CloudsSetting {
        clouds_texture_file: text(o, "CloudsTextureFile"),
        clouds_normal_texture_file: text(o, "CloudsNormalTextureFile"),
        tiling_x: num(o, "TilingX"),
        tiling_y: num(o, "TilingY"),
        offset_x: num(o, "OffsetX"),
        offset_y: num(o, "OffsetY"),
        day_color: text(o, "DayColor"),
        night_color: text(o, "NightColor"),
        alpha_treshold: num(o, "AlphaTreshold"),
        alpha_max: num(o, "AlphaMax"),
        color_boost: num(o, "ColorBoost"),
        normal_effect: num(o, "NormalEffect"),
        normal_speed: num(o, "NormalSpeed"),
        opacity: num(o, "Opacity"),
        speed: num(o, "Speed"),
        direction: num(o, "Direction"),
        bending: num(o, "Bending"),
        blend_speed: num(o, "BlendSpeed"),
        blend_scale: num(o, "BlendScale"),
        blend_lb: num(o, "BlendLB"),
        blend_ub: num(o, "BlendUB"),
        sun_color_scale: num(o, "SunColorScale"),
        sun_color_lerp_scale: num(o, "SunColorLerpScale"),
        sun_color: text(o, "SunColor"),
    }
}

/// BLBStarsSetting.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StarsSetting {
    pub stars_texture_file: Option<String>,
    pub stars_tiling_x: f64,
    pub stars_tiling_y: f64,
    pub stars_offset_x: f64,
    pub stars_offset_y: f64,
    pub star_bending: f64,
    pub stars_twinkle_texture_file: Option<String>,
    pub twinkle_texture_file: Option<String>,
    pub twinkle_tiling_x: f64,
    pub twinkle_tiling_y: f64,
    pub twinkle_offset_x: f64,
    pub twinkle_offset_y: f64,
    pub twinkle_boost: f64,
    pub twinkle_speed: f64,
}

fn stars_setting(o: &Value) -> StarsSetting {
    StarsSetting {
        stars_texture_file: text(o, "StarsTextureFile"),
        stars_tiling_x: num(o, "StarsTilingX"),
        stars_tiling_y: num(o, "StarsTilingY"),
        stars_offset_x: num(o, "StarsOffsetX"),
        stars_offset_y: num(o, "StarsOffsetY"),
        star_bending: num(o, "StarBending"),
        stars_twinkle_texture_file: text(o, "StarsTwinkleTextureFile"),
        twinkle_texture_file: text(o, "TwinkleTextureFile"),
        twinkle_tiling_x: num(o, "TwinkleTilingX"),
        twinkle_tiling_y: num(o, "TwinkleTilingY"),
        twinkle_offset_x: num(o, "TwinkleOffsetX"),
        twinkle_offset_y: num(o, "TwinkleOffsetY"),
        twinkle_boost: num(o, "TwinkleBoost"),
        twinkle_speed: num(o, "TwinkleSpeed"),
    }
}

/// BLBMoonSetting.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MoonSetting {
    pub moon_color: Option<String>,
    pub moon_texture_file: Option<String>,
    pub tiling_x: f64,
    pub tiling_y: f64,
    pub offset_x: f64,
    pub offset_y: f64,
    pub min_size: f64,
    pub max_size: f64,
    pub orbit_angle: [f64; 4],
    pub orbit_offset: f64,
    pub orbit_speed: f64,
    pub semi_min_axis: f64,
    pub semi_maj_axis: f64,
    pub auto_phase: f64,
    pub phase: [f64; 4],
    pub spin: f64,
    pub tidal_angle: [f64; 4],
    pub spin_speed: [f64; 4],
}

fn moon_setting(o: &Value) -> MoonSetting {
    MoonSetting {
        moon_color: text(o, "MoonColor"),
        moon_texture_file: text(o, "MoonTextureFile"),
        tiling_x: num(o, "TilingX"),
        tiling_y: num(o, "TilingY"),
        offset_x: num(o, "OffsetX"),
        offset_y: num(o, "OffsetY"),
        min_size: num(o, "MinSize"),
        max_size: num(o, "MaxSize"),
        orbit_angle: vec4(o, "OrbitAngle"),
        orbit_offset: num(o, "OrbitOffset"),
        orbit_speed: num(o, "OrbitSpeed"),
        semi_min_axis: num(o, "SemiMinAxis"),
        semi_maj_axis: num(o, "SemiMajAxis"),
        auto_phase: num(o, "AutoPhase"),
        phase: vec4(o, "Phase"),
        spin: num(o, "Spin"),
        tidal_angle: vec4(o, "TidalAngle"),
        spin_speed: vec4(o, "SpinSpeed"),
    }
}

/// BLBSkyboxSetting and its five flattened sub-structs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkyboxSetting {
    pub sun_size: f64,
    pub sun_size_convergence: f64,
    pub atmosphere_lerp_duration: f64,
    pub atmosphere_normal_thickness: f64,
    pub atmosphere_dawn_dusk_thickness: f64,
    pub atmosphere_lerp: f64,
    pub sky_tint: Option<String>,
    pub ground_color: Option<String>,
    pub ambient_color: Option<String>,
    pub ambient_intensity: f64,
    pub exposure: f64,
    pub night_start_height: f64,
    pub night_end_height: f64,
    pub sky_fade_start: f64,
    pub sky_end_start: f64,
    pub step_size: f64,
    pub fog_day_color: Option<String>,
    pub fog_night_color: Option<String>,
    pub fog_distance: f64,
    pub moon_night_color: Option<String>,
    pub cloud_fade_height: f64,
    pub top_clouds: CloudsSetting,
    pub bottom_clouds: CloudsSetting,
    pub stars: StarsSetting,
    pub masser: MoonSetting,
    pub secunda: MoonSetting,
}

fn parse(json: &str) -> Result<Value, String> {
    serde_json::from_str(json).map_err(|e| format!("Dynamic Skies preset: {e}"))
}

/// ProcessSkyboxSetting.
pub fn parse_skybox_setting(json: &str) -> Result<SkyboxSetting, String> {
    let o = parse(json)?;
    let sub = |k: &str| -> Result<Value, String> {
        match o.get(k).and_then(Value::as_str) {
            Some(s) => parse(s),
            None => Ok(Value::Object(Default::default())),
        }
    };
    Ok(SkyboxSetting {
        sun_size: num(&o, "SunSize"),
        // `public int`: JsonUtility truncates at the parse
        sun_size_convergence: num(&o, "SunSizeConvergence").trunc(),
        atmosphere_lerp_duration: num(&o, "AtmosphereLerpDuration"),
        atmosphere_normal_thickness: num(&o, "AtmosphereNormalThickness"),
        atmosphere_dawn_dusk_thickness: num(&o, "AtmosphereDawnDuskThickness"),
        atmosphere_lerp: num(&o, "AtmosphereLerp"),
        sky_tint: text(&o, "SkyTint"),
        ground_color: text(&o, "GroundColor"),
        ambient_color: text(&o, "AmbientColor"),
        ambient_intensity: num(&o, "AmbientIntensity"),
        exposure: num(&o, "Exposure"),
        night_start_height: num(&o, "NightStartHeight"),
        night_end_height: num(&o, "NightEndHeight"),
        sky_fade_start: num(&o, "SkyFadeStart"),
        sky_end_start: num(&o, "SkyEndStart"),
        step_size: num(&o, "stepSize"),
        fog_day_color: text(&o, "FogDayColor"),
        fog_night_color: text(&o, "FogNightColor"),
        fog_distance: num(&o, "FogDistance"),
        moon_night_color: text(&o, "MoonNightColor"),
        cloud_fade_height: num(&o, "CloudFadeHeight"),
        top_clouds: clouds_setting(&sub("TopCloudsFlat")?),
        bottom_clouds: clouds_setting(&sub("BottomCloudsFlat")?),
        stars: stars_setting(&sub("StarsFlat")?),
        masser: moon_setting(&sub("MasserFlat")?),
        secunda: moon_setting(&sub("SecundaFlat")?),
    })
}

/// BLBFogSetting.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FogSetting {
    pub fog_mode_int: f64,
    pub density: f64,
    pub start_distance: f64,
    pub end_distance: f64,
    pub exclude_skybox: bool,
}

pub fn parse_fog_setting(json: &str) -> Result<FogSetting, String> {
    let o = parse(json)?;
    Ok(FogSetting {
        fog_mode_int: num(&o, "FogModeInt").trunc(),
        density: num(&o, "Density"),
        start_distance: num(&o, "StartDistance"),
        end_distance: num(&o, "EndDistance"),
        exclude_skybox: o.get("ExcludeSkybox") == Some(&Value::Bool(true)),
    })
}

/// BLBLightCurve: AnimationCurve keys (time, value, in slope, out slope) with flat tangents.
pub fn parse_light_curve(json: &str) -> Result<Vec<[f64; 4]>, String> {
    let o = parse(json)?;
    let empty = vec![];
    let times = o.get("times").and_then(Value::as_array).unwrap_or(&empty);
    let values = o.get("values").and_then(Value::as_array).unwrap_or(&empty);
    let n = |v: Option<&Value>| match v {
        None | Some(Value::Null) => 0.0,
        Some(v) => v.as_f64().unwrap_or(f64::NAN),
    };
    Ok(times.iter().enumerate().map(|(i, t)| [n(Some(t)), n(values.get(i)), 0.0, 0.0]).collect())
}

/// A fog row in the port's FOG_SETTINGS shape (src/world/weather.js).
#[derive(Clone, Debug, PartialEq)]
pub struct FogRow {
    /// "linear", "exp", "exp2" or "off" (UnityEngine.FogMode).
    pub mode: &'static str,
    pub density: f64,
    pub start: f64,
    pub end: f64,
    pub exclude_sky: bool,
}

/// The five WeatherManager fog rows the mod installs, by the port's key.
#[derive(Clone, Debug, PartialEq)]
pub struct FogRows {
    pub sunny: FogRow,
    pub overcast: FogRow,
    pub rainy: FogRow,
    pub snowy: FogRow,
    pub heavy: FogRow,
}

impl FogRows {
    /// By fogPresetKey's answer.
    pub fn get(&self, key: &str) -> &FogRow {
        match key {
            "overcast" => &self.overcast,
            "rainy" => &self.rainy,
            "snowy" => &self.snowy,
            "heavy" => &self.heavy,
            _ => &self.sunny,
        }
    }
}

/// fogSettingsFromPresets: density / (11 - the FogDensity slider). `fog_json` gives a preset's text by name.
pub fn fog_settings_from_presets(
    fog_json: &dyn Fn(&str) -> Option<String>,
    density_setting: f64,
) -> Result<FogRows, String> {
    // Math.trunc(Number(x) || 1): 0 and NaN read as 1
    let fog_intensity = if density_setting == 0.0 || density_setting.is_nan() { 1.0 } else { density_setting.trunc() };
    let conv = |name: &str| -> Result<FogRow, String> {
        let f = parse_fog_setting(&fog_json(name).ok_or_else(|| format!("Dynamic Skies: no {name}"))?)?;
        Ok(FogRow {
            mode: match f.fog_mode_int as i64 {
                1 => "linear",
                2 => "exp",
                3 => "exp2",
                _ => "off",
            },
            density: f.density / (11.0 - fog_intensity),
            start: f.start_distance,
            end: f.end_distance,
            exclude_sky: f.exclude_skybox,
        })
    };
    Ok(FogRows {
        sunny: conv("FogSunny")?,
        overcast: conv("FogOvercast")?,
        rainy: conv("FogRainy")?,
        snowy: conv("FogSnowy")?,
        heavy: conv("FogHeavyFog")?,
    })
}

/// fogPresetKey: the fog row a weather takes.
pub fn fog_preset_key(weather: &str) -> &'static str {
    let preset = FOG_PRESET_FOR_WEATHER.iter().find(|(w, _)| *w == weather).map_or("FogSunny", |(_, p)| *p);
    match preset {
        "FogOvercast" => "overcast",
        "FogHeavyFog" => "heavy",
        "FogRainy" => "rainy",
        "FogSnowy" => "snowy",
        _ => "sunny",
    }
}
