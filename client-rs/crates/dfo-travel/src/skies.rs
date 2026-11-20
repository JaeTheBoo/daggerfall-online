//! Dynamic Skies' data and pure rules (src/systems/dynamicSkies/dynamicSkies.js): the mod's presets read with Unity's
//! JsonUtility semantics, the skybox material's values, the day parts, the moons' phases and orbits, the sun, the fog
//! colour, the lightning routine and the pixel-snow numbers. The texture list is src/systems/dynamicSkies/dynamicSkiesAssets.js's.
//!
//! Drawing stays with the renderer: src/systems/dynamicSkies/dynamicSkiesRuntime.js and src/render/* (the shader, the GL upload, the texture
//! loads) are not here. `conformance/travel_skies.fixture.mjs` holds every function to the JS.
//!
//! Full paths of the JS this module ports: `src/systems/dynamicSkies/dynamicSkiesAssets.js`.

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;
use serde_json::Value;

use crate::clock::lunar_phase;
use crate::clock::{
    day_of_year, GameDate, LunarPhase, DAWN_HOUR, DAYS_PER_MONTH, DUSK_HOUR, MINUTES_PER_HOUR, MONTHS_PER_YEAR,
};
use crate::v8math::{cos, pow, sin};

// ---- the constants ----

/// The mod's manifest facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ModInfo {
    pub title: &'static str,
    pub version: &'static str,
    pub author: &'static str,
    pub contact: &'static str,
    pub guid: &'static str,
    pub vendor: &'static str,
}
pub const DYNAMIC_SKIES_MOD: ModInfo = ModInfo {
    title: "Dynamic Skies",
    version: "2.3.4",
    author: "BadLuckBurt and carademono",
    contact: "Lysandus' Tomb Discord server",
    guid: "53a9b8f5-6271-4f74-9b8b-9220dd105a04",
    vendor: "dynamic-skies",
};

/// The skybox preset each weather loads.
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

/// Which of the five fog presets each weather uses.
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

fn lookup(table: &[(&'static str, &'static str)], key: &str) -> Option<&'static str> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}
/// `WEATHER_PRESET[weather]`.
pub fn weather_preset(weather: &str) -> Option<&'static str> {
    lookup(&WEATHER_PRESET, weather)
}
/// `FOG_PRESET_FOR_WEATHER[weather]`.
pub fn fog_preset_for_weather(weather: &str) -> Option<&'static str> {
    lookup(&FOG_PRESET_FOR_WEATHER, weather)
}

/// The mod's "game runs at timescale 12" factor.
pub const TIMESCALE_FACTOR: f64 = 0.0833;

/// UnityEngine.FogMode by its enum value.
pub const UNITY_FOG_MODES: [(i32, &str); 3] = [(1, "linear"), (2, "exp"), (3, "exp2")];

/// How often, in real seconds, the mod re-colours the fog.
pub const FOG_COLOR_INTERVAL_SECONDS: f64 = 1.0;
/// Unity's Time.maximumDeltaTime: the most one frame's delta carries.
pub const MAX_DELTA_SECONDS: f64 = 1.0 / 3.0;

/// Every texture file the vendored tree carries, by the name the presets use, sorted as JS sorts.
pub const DYNAMIC_SKIES_TEXTURES: [&str; 19] = [
    "CdMCloudsNormal",
    "CdMCloudy",
    "CdMOvercast2",
    "CdMRain",
    "CdMSnow",
    "CdMSunny",
    "CdMSunny2",
    "CdMThunder",
    "DefaultStars",
    "DefaultStarsTwinkleMask",
    "DefaultStarsTwinkleNoise",
    "NLStarsBlack",
    "NLStarsThiefTwinkleMask",
    "NLstarsHighlight",
    "PixelEnceladus",
    "PixelMars",
    "PixelSnow",
    "VanillaStars",
    "VanillaStarsTwinkleMask",
];

// SunlightRig's key light (src/world/worldClock.js).
const SUN_RIG_INTENSITY: f64 = 0.6;
const SUN_RIG_COLOR: [f64; 3] = [0.8161765, 0.954361, 1.0];

// ---- colour ----

/// ColorUtility.TryParseHtmlString for "RRGGBB" or "RRGGBBAA", "#" optional: sRGB channels /255, None on a miss.
pub fn parse_html_color(s: &str) -> Option<[f64; 4]> {
    let t = js_trim(s);
    let h = t.strip_prefix('#').unwrap_or(t);
    if !(h.len() == 6 || h.len() == 8) || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let full = if h.len() == 6 { format!("{h}FF") } else { h.to_string() };
    let mut out = [0.0; 4];
    for (i, o) in out.iter_mut().enumerate() {
        *o = f64::from(u8::from_str_radix(&full[i * 2..i * 2 + 2], 16).ok()?) / 255.0;
    }
    Some(out)
}

/// Mathf.GammaToLinearSpace.
pub fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        pow((c + 0.055) / 1.055, 2.4)
    }
}
/// Mathf.LinearToGammaSpace.
pub fn linear_to_srgb(c: f64) -> f64 {
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * pow(c, 1.0 / 2.4) - 0.055
    }
}

/// `Math.max(0, Math.min(1, x))`: NaN stays NaN and -0 becomes 0.
// f64::clamp keeps -0, which Math.max(0, -0) does not.
#[allow(clippy::manual_clamp)]
fn clamp01(x: f64) -> f64 {
    if x.is_nan() {
        x
    } else if x <= 0.0 {
        0.0
    } else if x >= 1.0 {
        1.0
    } else {
        x
    }
}

// ---- the preset structs (JsonUtility: an absent or mistyped field is its default) ----

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "PascalCase")]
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
    #[serde(rename = "BlendLB")]
    pub blend_lb: f64,
    #[serde(rename = "BlendUB")]
    pub blend_ub: f64,
    pub sun_color_scale: f64,
    pub sun_color_lerp_scale: f64,
    pub sun_color: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "PascalCase")]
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

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "PascalCase")]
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

/// BLBSkyboxSetting with its five flattened sub-settings.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "PascalCase")]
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
    #[serde(rename = "stepSize")]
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

/// BLBFogSetting.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct FogSetting {
    pub fog_mode_int: f64,
    pub density: f64,
    pub start_distance: f64,
    pub end_distance: f64,
    pub exclude_skybox: bool,
}

/// A parsed JSON value read as the JS's `num`, `str` and `vec4` read it: only an object's own fields count.
struct J<'a>(&'a Value);
impl J<'_> {
    fn n(&self, k: &str) -> f64 {
        self.0.get(k).and_then(Value::as_f64).unwrap_or(0.0)
    }
    fn s(&self, k: &str) -> Option<String> {
        self.0.get(k).and_then(Value::as_str).map(str::to_string)
    }
    fn v4(&self, k: &str) -> [f64; 4] {
        match self.0.get(k) {
            Some(v @ (Value::Object(_) | Value::Array(_))) => {
                let j = J(v);
                [j.n("x"), j.n("y"), j.n("z"), j.n("w")]
            }
            _ => [0.0; 4],
        }
    }
}

/// `JSON.parse` to a value whose fields the JS then reads; None where the JS throws (bad JSON, or `null`).
fn parse_object(text: &str) -> Option<Value> {
    serde_json::from_str::<Value>(text).ok().filter(|v| !v.is_null())
}

fn clouds_setting(o: &J) -> CloudsSetting {
    CloudsSetting {
        clouds_texture_file: o.s("CloudsTextureFile"),
        clouds_normal_texture_file: o.s("CloudsNormalTextureFile"),
        tiling_x: o.n("TilingX"),
        tiling_y: o.n("TilingY"),
        offset_x: o.n("OffsetX"),
        offset_y: o.n("OffsetY"),
        day_color: o.s("DayColor"),
        night_color: o.s("NightColor"),
        alpha_treshold: o.n("AlphaTreshold"),
        alpha_max: o.n("AlphaMax"),
        color_boost: o.n("ColorBoost"),
        normal_effect: o.n("NormalEffect"),
        normal_speed: o.n("NormalSpeed"),
        opacity: o.n("Opacity"),
        speed: o.n("Speed"),
        direction: o.n("Direction"),
        bending: o.n("Bending"),
        blend_speed: o.n("BlendSpeed"),
        blend_scale: o.n("BlendScale"),
        blend_lb: o.n("BlendLB"),
        blend_ub: o.n("BlendUB"),
        sun_color_scale: o.n("SunColorScale"),
        sun_color_lerp_scale: o.n("SunColorLerpScale"),
        sun_color: o.s("SunColor"),
    }
}
fn stars_setting(o: &J) -> StarsSetting {
    StarsSetting {
        stars_texture_file: o.s("StarsTextureFile"),
        stars_tiling_x: o.n("StarsTilingX"),
        stars_tiling_y: o.n("StarsTilingY"),
        stars_offset_x: o.n("StarsOffsetX"),
        stars_offset_y: o.n("StarsOffsetY"),
        star_bending: o.n("StarBending"),
        stars_twinkle_texture_file: o.s("StarsTwinkleTextureFile"),
        twinkle_texture_file: o.s("TwinkleTextureFile"),
        twinkle_tiling_x: o.n("TwinkleTilingX"),
        twinkle_tiling_y: o.n("TwinkleTilingY"),
        twinkle_offset_x: o.n("TwinkleOffsetX"),
        twinkle_offset_y: o.n("TwinkleOffsetY"),
        twinkle_boost: o.n("TwinkleBoost"),
        twinkle_speed: o.n("TwinkleSpeed"),
    }
}
fn moon_setting(o: &J) -> MoonSetting {
    MoonSetting {
        moon_color: o.s("MoonColor"),
        moon_texture_file: o.s("MoonTextureFile"),
        tiling_x: o.n("TilingX"),
        tiling_y: o.n("TilingY"),
        offset_x: o.n("OffsetX"),
        offset_y: o.n("OffsetY"),
        min_size: o.n("MinSize"),
        max_size: o.n("MaxSize"),
        orbit_angle: o.v4("OrbitAngle"),
        orbit_offset: o.n("OrbitOffset"),
        orbit_speed: o.n("OrbitSpeed"),
        semi_min_axis: o.n("SemiMinAxis"),
        semi_maj_axis: o.n("SemiMajAxis"),
        auto_phase: o.n("AutoPhase"),
        phase: o.v4("Phase"),
        spin: o.n("Spin"),
        tidal_angle: o.v4("TidalAngle"),
        spin_speed: o.v4("SpinSpeed"),
    }
}

/// ProcessSkyboxSetting: the outer struct and its five sub-structs, each a JSON string parsed again. None where the
/// JS throws.
pub fn parse_skybox_setting(json_text: &str) -> Option<SkyboxSetting> {
    let v = parse_object(json_text)?;
    let o = J(&v);
    let sub = |k: &str| -> Option<Value> {
        match v.get(k) {
            Some(Value::String(s)) => serde_json::from_str::<Value>(s).ok(),
            _ => Some(Value::Null),
        }
    };
    let (top, bottom, stars, masser, secunda) =
        (sub("TopCloudsFlat")?, sub("BottomCloudsFlat")?, sub("StarsFlat")?, sub("MasserFlat")?, sub("SecundaFlat")?);
    Some(SkyboxSetting {
        sun_size: o.n("SunSize"),
        // `public int`: JsonUtility truncates at the parse
        sun_size_convergence: o.n("SunSizeConvergence").trunc(),
        atmosphere_lerp_duration: o.n("AtmosphereLerpDuration"),
        atmosphere_normal_thickness: o.n("AtmosphereNormalThickness"),
        atmosphere_dawn_dusk_thickness: o.n("AtmosphereDawnDuskThickness"),
        atmosphere_lerp: o.n("AtmosphereLerp"),
        sky_tint: o.s("SkyTint"),
        ground_color: o.s("GroundColor"),
        ambient_color: o.s("AmbientColor"),
        ambient_intensity: o.n("AmbientIntensity"),
        exposure: o.n("Exposure"),
        night_start_height: o.n("NightStartHeight"),
        night_end_height: o.n("NightEndHeight"),
        sky_fade_start: o.n("SkyFadeStart"),
        sky_end_start: o.n("SkyEndStart"),
        step_size: o.n("stepSize"),
        fog_day_color: o.s("FogDayColor"),
        fog_night_color: o.s("FogNightColor"),
        fog_distance: o.n("FogDistance"),
        moon_night_color: o.s("MoonNightColor"),
        cloud_fade_height: o.n("CloudFadeHeight"),
        top_clouds: clouds_setting(&J(&top)),
        bottom_clouds: clouds_setting(&J(&bottom)),
        stars: stars_setting(&J(&stars)),
        masser: moon_setting(&J(&masser)),
        secunda: moon_setting(&J(&secunda)),
    })
}

/// BLBFogSetting from its JSON; None where the JS throws.
pub fn parse_fog_setting(json_text: &str) -> Option<FogSetting> {
    let v = parse_object(json_text)?;
    let o = J(&v);
    Some(FogSetting {
        fog_mode_int: o.n("FogModeInt").trunc(),
        density: o.n("Density"),
        start_distance: o.n("StartDistance"),
        end_distance: o.n("EndDistance"),
        exclude_skybox: v.get("ExcludeSkybox") == Some(&Value::Bool(true)),
    })
}

/// BLBLightCurve as AnimationCurve keys `[time, value, inSlope, outSlope]`, the tangents flat. None where the JS
/// throws.
pub fn parse_light_curve(json_text: &str) -> Option<Vec<[f64; 4]>> {
    let v = parse_object(json_text)?;
    let empty = Vec::new();
    let times = v.get("times").and_then(Value::as_array).unwrap_or(&empty);
    let values = v.get("values").and_then(Value::as_array).unwrap_or(&empty);
    Some(
        times
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let value = values.get(i).filter(|x| !x.is_null()).map_or(0.0, js_number);
                [js_number(t), value, 0.0, 0.0]
            })
            .collect(),
    )
}

/// `Number(v)` for a parsed JSON value.
fn js_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => string_to_number(s),
        // String([x]) is String(x); longer arrays join with commas, which never read as a number
        Value::Array(a) => match a.as_slice() {
            [] => 0.0,
            [x] => match x {
                Value::Bool(_) | Value::Object(_) => f64::NAN,
                _ => js_number(x),
            },
            _ => f64::NAN,
        },
        Value::Object(_) => f64::NAN,
    }
}

use dfo_js::trim as js_trim;

/// JS StringToNumber.
fn string_to_number(s: &str) -> f64 {
    let t = js_trim(s);
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    for (prefix, radix) in [("0x", 16), ("0X", 16), ("0o", 8), ("0O", 8), ("0b", 2), ("0B", 2)] {
        if let Some(d) = t.strip_prefix(prefix) {
            // shortcut: integers past 128 bits read NaN; JS rounds them. Upgrade if a preset ever carries one.
            return u128::from_str_radix(d, radix).ok().filter(|_| !d.starts_with('+')).map_or(f64::NAN, |n| n as f64);
        }
    }
    if !t.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-')) {
        return f64::NAN;
    }
    t.parse().unwrap_or(f64::NAN)
}

// ---- the fog presets ----

/// One WeatherManager fog setting as the port's renderer takes it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct FogPreset {
    pub mode: &'static str,
    pub density: f64,
    pub start: f64,
    pub end: f64,
    #[serde(rename = "excludeSky")]
    pub exclude_sky: bool,
}

/// The five fog settings the mod installs.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct FogSettings {
    pub sunny: FogPreset,
    pub overcast: FogPreset,
    pub rainy: FogPreset,
    pub snowy: FogPreset,
    pub heavy: FogPreset,
}

/// ProcessFogSetting: the five presets by file name, density over `11 - densitySetting` (the 1..10 slider; 0 or NaN
/// reads 1). None where a preset is missing or does not parse.
pub fn fog_settings_from_presets(
    fog_json_by_name: &HashMap<String, String>,
    density_setting: f64,
) -> Option<FogSettings> {
    let fog_intensity = if density_setting.is_nan() || density_setting == 0.0 { 1.0 } else { density_setting.trunc() };
    let conv = |name: &str| -> Option<FogPreset> {
        let f = parse_fog_setting(fog_json_by_name.get(name)?)?;
        let mode = UNITY_FOG_MODES.iter().find(|(i, _)| f64::from(*i) == f.fog_mode_int).map_or("off", |(_, m)| *m);
        Some(FogPreset {
            mode,
            density: f.density / (11.0 - fog_intensity),
            start: f.start_distance,
            end: f.end_distance,
            exclude_sky: f.exclude_skybox,
        })
    };
    Some(FogSettings {
        sunny: conv("FogSunny")?,
        overcast: conv("FogOvercast")?,
        rainy: conv("FogRainy")?,
        snowy: conv("FogSnowy")?,
        heavy: conv("FogHeavyFog")?,
    })
}

/// The key into [`FogSettings`] a weather's fog uses.
pub fn fog_preset_key(weather: &str) -> &'static str {
    match fog_preset_for_weather(weather) {
        Some("FogOvercast") => "overcast",
        Some("FogHeavyFog") => "heavy",
        Some("FogRainy") => "rainy",
        Some("FogSnowy") => "snowy",
        _ => "sunny",
    }
}

// ---- the material ----

/// One skybox material property: a float, a vector or colour, or a texture slot's file name.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Mat {
    Num(f64),
    Vec(Vec<f64>),
    Tex(Option<String>),
}
/// The skybox material, by shader property name.
pub type Material = BTreeMap<&'static str, Mat>;

fn n(x: f64) -> Mat {
    Mat::Num(x)
}
fn v(x: &[f64]) -> Mat {
    Mat::Vec(x.to_vec())
}
fn t(x: &str) -> Mat {
    Mat::Tex(Some(x.to_string()))
}

/// BLBSkyboxMaterial.mat as it ships: every property the shader reads, before any preset. Colours are sRGB.
pub fn material_defaults() -> Material {
    Material::from([
        ("_SunSize", n(0.1)),
        ("_SunSizeConvergence", n(10.0)),
        ("_AtmosphereLerpDuration", n(0.66)),
        ("_AtmosphereNormalThickness", n(0.75)),
        ("_AtmosphereDawnDuskThickness", n(1.5)),
        ("_AtmosphereLerp", n(1.0)),
        ("_SkyTint", v(&[0.3803922, 0.4627451, 0.8627451, 1.0])),
        ("_GroundColor", v(&[0.2980392, 0.2980392, 0.2980392, 1.0])),
        ("_Exposure", n(1.5)),
        ("_NightStartHeight", n(0.01)),
        ("_NightEndHeight", n(-0.01)),
        ("_SkyFadeStart", n(-0.01)),
        ("_SkyFadeEnd", n(-0.04)),
        ("_stepSize", n(0.015)),
        ("_FogColor", v(&[0.116297, 0.1280244, 0.1788433, 1.0])),
        ("_FogDayColor", v(&[0.4666667, 0.5137255, 0.7176471, 1.0])),
        ("_FogNightColor", v(&[0.0, 0.0, 0.0, 1.0])),
        ("_FogDistance", n(1500.0)),
        ("_MoonNightColor", v(&[0.0, 0.0, 0.1529412, 1.0])),
        ("_CloudFadeHeight", n(0.2)),
        ("_CloudTopColor", v(&[0.7803922, 0.7803922, 0.7803922, 1.0])),
        ("_CloudTopNightColor", v(&[0.1882353, 0.1882353, 0.1882353, 1.0])),
        ("_CloudTopAlphaCutoff", n(0.02)),
        ("_CloudTopAlphaMax", n(0.757)),
        ("_CloudTopColorBoost", n(0.665)),
        ("_CloudTopNormalEffect", n(0.329)),
        ("_CloudTopOpacity", n(0.797)),
        ("_CloudTopBending", n(0.0)),
        ("_CloudTopSunScale", n(1.0)),
        ("_CloudTopSunLerpScale", n(1.0)),
        ("_CloudTopSunColor", v(&[0.09803922, 0.09803922, 0.09803922, 1.0])),
        ("_CloudColor", v(&[0.7803922, 0.7803922, 0.7803922, 1.0])),
        ("_CloudNightColor", v(&[0.1372549, 0.1372549, 0.1607843, 1.0])),
        ("_CloudAlphaCutoff", n(0.02)),
        ("_CloudAlphaMax", n(0.757)),
        ("_CloudColorBoost", n(0.665)),
        ("_CloudNormalEffect", n(0.665)),
        ("_CloudNormalSpeed", n(0.0)),
        ("_CloudOpacity", n(0.557)),
        ("_CloudSpeed", n(0.000104125)),
        ("_CloudDirection", n(0.0)),
        ("_CloudBending", n(0.15)),
        ("_CloudBlendSpeed", n(0.0)),
        ("_CloudBlendScale", n(0.0)),
        ("_CloudBlendLB", n(0.0)),
        ("_CloudBlendUB", n(0.0)),
        ("_CloudSunScale", n(1.0)),
        ("_CloudSunLerpScale", n(1.0)),
        ("_CloudSunColor", v(&[0.1019608, 0.1019608, 0.1019608, 1.0])),
        ("_StarBending", n(1.0)),
        ("_TwinkleBoost", n(1.0)),
        ("_TwinkleSpeed", n(0.004165)),
        ("_MoonColor", v(&[0.6705883, 0.6705883, 0.6705883, 1.0])),
        ("_MoonMaxSize", n(0.11)),
        ("_MoonMinSize", n(0.11)),
        ("_MoonOrbitAngle", v(&[270.0, 90.0, 18.21058, 0.0])),
        ("_MoonOrbitOffset", n(65.57854)),
        ("_MoonOrbitSpeed", n(0.0000725)),
        ("_MoonSemiMajAxis", n(1.0)),
        ("_MoonSemiMinAxis", n(1.0)),
        ("_MoonPhaseOption", n(0.0)),
        ("_MoonPhase", v(&[-114.4215, 0.0, 0.0, 0.0])),
        ("_MoonSpinOption", n(0.0)),
        ("_MoonTidalAngle", v(&[0.0, 300.0, 0.0, 0.0])),
        ("_MoonSpinSpeed", v(&[0.00833, 0.0, 0.0, 0.0])),
        ("_SecundaColor", v(&[0.6705883, 0.6705883, 0.6705883, 1.0])),
        ("_SecundaMaxSize", n(0.07)),
        ("_SecundaMinSize", n(0.07)),
        ("_SecundaOrbitAngle", v(&[270.0, 90.0, 29.38951, 0.0])),
        ("_SecundaOrbitOffset", n(101.5785)),
        ("_SecundaOrbitSpeed", n(0.0000725)),
        ("_SecundaSemiMajAxis", n(0.6)),
        ("_SecundaSemiMinAxis", n(0.9)),
        ("_SecundaPhaseOption", n(0.0)),
        ("_SecundaPhase", v(&[-78.42146, 0.0, 0.0, 0.0])),
        ("_SecundaSpinOption", n(0.0)),
        ("_SecundaTidalAngle", v(&[30.0, 160.0, -30.0, 0.0])),
        ("_SecundaSpinSpeed", v(&[0.1, 0.0, 0.0, 0.0])),
        ("_WorldTime", n(0.0)),
        ("_CloudTopDiffuse", t("CdMSunny")),
        ("_CloudTopDiffuse_ST", v(&[0.2, 0.2, 0.0, 0.0])),
        ("_CloudTopNormal", t("CdMCloudsNormal")),
        ("_CloudTopNormal_ST", v(&[1.0, 1.0, 0.0, 0.0])),
        ("_CloudDiffuse", t("CdMSunny2")),
        ("_CloudDiffuse_ST", v(&[0.25, 0.25, 0.5, 0.0])),
        ("_CloudNormal", t("CdMCloudsNormal")),
        ("_CloudNormal_ST", v(&[1.0, 1.0, 0.0, 0.0])),
        ("_StarTex", t("VanillaStars")),
        ("_StarTex_ST", v(&[0.25, 0.25, 0.0, 0.0])),
        ("_StarTwinkleTex", t("VanillaStarsTwinkleMask")),
        ("_StarTwinkleTex_ST", v(&[0.25, 0.25, 0.0, 0.0])),
        ("_TwinkleTex", t("NLstarsHighlight")),
        ("_TwinkleTex_ST", v(&[1.0, 1.0, 0.0, 0.0])),
        ("_MoonTex", t("PixelMars")),
        ("_MoonTex_ST", v(&[0.0, 0.0, 0.0, 0.0])),
        ("_SecundaTex", t("PixelEnceladus")),
        ("_SecundaTex_ST", v(&[0.0, 0.0, 0.0, 0.0])),
    ])
}

/// The material Init writes before the first preset; `wind_direction` is its Random.Range(0, 360).
pub fn init_material(wind_direction: f64) -> Material {
    let mut mat = material_defaults();
    mat.extend([
        ("_AtmosphereNormalThickness", n(0.75)),
        ("_AtmosphereDawnDuskThickness", n(0.75)),
        ("_AtmosphereLerp", n(0.0)),
        ("_SkyTint", v(&[0.5294118, 0.8078431, 0.9215686, 1.0])),
        ("_SunSize", n(0.04)),
        ("_SunSizeConvergence", n(2.0)),
        ("_SkyFadeStart", n(-0.01)),
        ("_SkyFadeEnd", n(-0.04)),
        ("_NightStartHeight", n(0.01)),
        ("_NightEndHeight", n(-0.01)),
        ("_CloudDirection", n(wind_direction)),
    ]);
    mat
}

/// ApplySkyboxSettings with the textures and moons refreshed. A colour that does not parse leaves its slot as it
/// was. The mod's quirks are kept: the Masser tidal angle goes to a property the shader lacks, the bottom layer's sun
/// scale is the top layer's, the twinkle offset is the stars', and the preset's direction overwrites the wind.
pub fn apply_skybox_settings(mat: &mut Material, s: &SkyboxSetting) {
    let color = |mat: &mut Material, key: &'static str, hex: &Option<String>| {
        if let Some(c) = hex.as_deref().and_then(parse_html_color) {
            mat.insert(key, v(&c));
        }
    };
    let (top, bottom, stars, masser, secunda) = (&s.top_clouds, &s.bottom_clouds, &s.stars, &s.masser, &s.secunda);
    let tex = |x: &Option<String>| Mat::Tex(x.clone());
    mat.extend([
        ("_SunSize", n(s.sun_size)),
        ("_SunSizeConvergence", n(s.sun_size_convergence.trunc())),
        ("_AtmosphereLerpDuration", n(s.atmosphere_lerp_duration)),
        ("_AtmosphereLerp", n(s.atmosphere_lerp)),
        ("_AtmosphereNormalThickness", n(s.atmosphere_normal_thickness)),
        ("_AtmosphereDawnDuskThickness", n(s.atmosphere_dawn_dusk_thickness)),
    ]);
    color(mat, "_SkyTint", &s.sky_tint);
    color(mat, "_GroundColor", &s.ground_color);
    mat.extend([
        ("_Exposure", n(s.exposure)),
        ("_NightStartHeight", n(s.night_start_height)),
        ("_NightEndHeight", n(s.night_end_height)),
        ("_SkyFadeStart", n(s.sky_fade_start)),
        ("_SkyFadeEnd", n(s.sky_end_start)),
        ("_stepSize", n(s.step_size)),
    ]);
    color(mat, "_FogDayColor", &s.fog_day_color);
    color(mat, "_FogNightColor", &s.fog_night_color);
    mat.insert("_FogDistance", n(s.fog_distance));
    color(mat, "_MoonNightColor", &s.moon_night_color);
    mat.insert("_CloudFadeHeight", n(s.cloud_fade_height));
    color(mat, "_CloudTopColor", &top.day_color);
    color(mat, "_CloudTopNightColor", &top.night_color);
    mat.extend([
        ("_CloudTopAlphaCutoff", n(top.alpha_treshold)),
        ("_CloudTopAlphaMax", n(top.alpha_max)),
        ("_CloudTopColorBoost", n(top.color_boost)),
        ("_CloudTopOpacity", n(top.opacity)),
        ("_CloudTopNormalEffect", n(top.normal_effect)),
        ("_CloudTopBending", n(top.bending)),
        ("_CloudTopSunScale", n(top.sun_color_scale)),
        ("_CloudTopSunLerpScale", n(top.sun_color_lerp_scale)),
    ]);
    color(mat, "_CloudTopSunColor", &top.sun_color);
    color(mat, "_CloudColor", &bottom.day_color);
    color(mat, "_CloudNightColor", &bottom.night_color);
    mat.extend([
        ("_CloudAlphaCutoff", n(bottom.alpha_treshold)),
        ("_CloudAlphaMax", n(bottom.alpha_max)),
        ("_CloudColorBoost", n(bottom.color_boost)),
        ("_CloudNormalEffect", n(bottom.normal_effect)),
        ("_CloudOpacity", n(bottom.opacity)),
        ("_CloudSpeed", n(bottom.speed * TIMESCALE_FACTOR)),
        ("_CloudDirection", n(bottom.direction)),
        ("_CloudBending", n(bottom.bending)),
        ("_CloudBlendSpeed", n(bottom.blend_speed * TIMESCALE_FACTOR)),
        ("_CloudBlendScale", n(bottom.blend_scale)),
        ("_CloudBlendLB", n(bottom.blend_lb)),
        ("_CloudBlendUB", n(bottom.blend_ub)),
        ("_CloudSunScale", n(top.sun_color_scale)),
        ("_CloudSunLerpScale", n(bottom.sun_color_lerp_scale)),
    ]);
    color(mat, "_CloudSunColor", &bottom.sun_color);
    let star_st = [stars.stars_tiling_x, stars.stars_tiling_y, stars.stars_offset_x, stars.stars_offset_y];
    mat.extend([
        ("_CloudTopDiffuse", tex(&top.clouds_texture_file)),
        ("_CloudTopNormal", tex(&top.clouds_normal_texture_file)),
        ("_CloudTopDiffuse_ST", v(&[top.tiling_x, top.tiling_y, top.offset_x, top.offset_y])),
        ("_CloudDiffuse", tex(&bottom.clouds_texture_file)),
        ("_CloudNormal", tex(&bottom.clouds_normal_texture_file)),
        ("_CloudDiffuse_ST", v(&[bottom.tiling_x, bottom.tiling_y, bottom.offset_x, bottom.offset_y])),
        ("_StarTex", tex(&stars.stars_texture_file)),
        ("_StarTex_ST", v(&star_st)),
        ("_StarTwinkleTex", tex(&stars.stars_twinkle_texture_file)),
        ("_StarTwinkleTex_ST", v(&star_st)),
        ("_TwinkleTex", tex(&stars.twinkle_texture_file)),
        (
            "_TwinkleTex_ST",
            v(&[stars.twinkle_tiling_x, stars.twinkle_tiling_y, stars.stars_offset_x, stars.stars_offset_y]),
        ),
        ("_MoonTex", tex(&masser.moon_texture_file)),
        ("_MoonTex_ST", v(&[masser.tiling_x, masser.tiling_y, masser.offset_x, masser.offset_y])),
        ("_SecundaTex", tex(&secunda.moon_texture_file)),
        ("_SecundaTex_ST", v(&[secunda.tiling_x, secunda.tiling_y, secunda.offset_x, secunda.offset_y])),
        ("_StarBending", n(stars.star_bending)),
        ("_TwinkleBoost", n(stars.twinkle_boost)),
        ("_TwinkleSpeed", n(stars.twinkle_speed * TIMESCALE_FACTOR)),
    ]);
    color(mat, "_MoonColor", &masser.moon_color);
    mat.extend([
        ("_MoonMinSize", n(masser.min_size)),
        ("_MoonMaxSize", n(masser.max_size)),
        ("_MoonSemiMinAxis", n(masser.semi_min_axis)),
        ("_MoonSemiMajAxis", n(masser.semi_maj_axis)),
        ("_MoonPhaseOption", n(masser.auto_phase)),
        ("_MoonSpinOption", n(masser.spin)),
        ("_MasserTidalAngle", v(&masser.tidal_angle)),
        ("_MoonSpinSpeed", v(&masser.spin_speed.map(|x| x * TIMESCALE_FACTOR))),
    ]);
    color(mat, "_SecundaColor", &secunda.moon_color);
    mat.extend([
        ("_SecundaMinSize", n(secunda.min_size)),
        ("_SecundaMaxSize", n(secunda.max_size)),
        ("_SecundaSemiMinAxis", n(secunda.semi_min_axis)),
        ("_SecundaSemiMajAxis", n(secunda.semi_maj_axis)),
        ("_SecundaSpinOption", n(secunda.spin)),
        ("_SecundaTidalAngle", v(&secunda.tidal_angle)),
        ("_SecundaSpinSpeed", v(&secunda.spin_speed)),
    ]);
}

/// Every texture slot the shader samples.
pub const TEXTURE_SLOTS: [&str; 9] = [
    "_CloudTopDiffuse",
    "_CloudTopNormal",
    "_CloudDiffuse",
    "_CloudNormal",
    "_StarTex",
    "_StarTwinkleTex",
    "_TwinkleTex",
    "_MoonTex",
    "_SecundaTex",
];

/// How a texture file is sampled: "point" or "bilinear", mipmapped, sRGB, a normal map.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TextureImport {
    pub filter: &'static str,
    pub mips: bool,
    pub srgb: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub normal: bool,
}
const fn imp(filter: &'static str, mips: bool, srgb: bool) -> TextureImport {
    TextureImport { filter, mips, srgb, normal: false }
}
/// The import settings per file. The star fields are bilinear, a departure from the mod's Point: magnified, Point
/// shows their dithered background as dark blocks.
pub const TEXTURE_IMPORTS: [(&str, TextureImport); 19] = [
    ("CdMSunny", imp("point", true, true)),
    ("CdMSunny2", imp("point", true, true)),
    ("CdMCloudsNormal", TextureImport { filter: "bilinear", mips: false, srgb: false, normal: true }),
    ("CdMCloudy", imp("point", true, true)),
    ("CdMRain", imp("point", true, true)),
    ("CdMOvercast2", imp("point", true, true)),
    ("CdMThunder", imp("point", true, true)),
    ("CdMSnow", imp("point", true, true)),
    ("VanillaStars", imp("bilinear", true, true)),
    ("VanillaStarsTwinkleMask", imp("point", true, true)),
    ("NLstarsHighlight", imp("point", true, true)),
    ("DefaultStars", imp("bilinear", false, true)),
    ("DefaultStarsTwinkleMask", imp("point", false, false)),
    ("DefaultStarsTwinkleNoise", imp("point", true, true)),
    ("NLStarsBlack", imp("bilinear", true, true)),
    ("NLStarsThiefTwinkleMask", imp("point", true, true)),
    ("PixelMars", imp("point", false, true)),
    ("PixelEnceladus", imp("point", true, true)),
    ("PixelSnow", imp("point", false, true)),
];

/// What a slot shows until its file lands: the shader's own default, as RGBA bytes.
pub const SLOT_DEFAULT_TEXEL: [(&str, [u8; 4]); 9] = [
    ("_CloudTopDiffuse", [0, 0, 0, 255]),
    ("_CloudTopNormal", [128, 128, 255, 128]),
    ("_CloudDiffuse", [0, 0, 0, 255]),
    ("_CloudNormal", [128, 128, 255, 128]),
    ("_StarTex", [0, 0, 0, 255]),
    ("_StarTwinkleTex", [0, 0, 0, 255]),
    ("_TwinkleTex", [0, 0, 0, 255]),
    ("_MoonTex", [255, 255, 255, 255]),
    ("_SecundaTex", [255, 255, 255, 255]),
];

// ---- the day parts ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayPart {
    None = 0,
    Dawn = 1,
    DawnEnd = 2,
    Morning = 3,
    Midday = 4,
    Dusk = 5,
    DuskEnd = 6,
    Evening = 7,
    Night = 8,
}
pub const DAY_PARTS: [(&str, DayPart); 9] = [
    ("None", DayPart::None),
    ("Dawn", DayPart::Dawn),
    ("DawnEnd", DayPart::DawnEnd),
    ("Morning", DayPart::Morning),
    ("Midday", DayPart::Midday),
    ("Dusk", DayPart::Dusk),
    ("DuskEnd", DayPart::DuskEnd),
    ("Evening", DayPart::Evening),
    ("Night", DayPart::Night),
];

/// The part of the day an hour is in, in Update's test order.
pub fn day_part_of_hour(hour: f64) -> DayPart {
    if (4.0..6.0).contains(&hour) {
        DayPart::Dawn
    } else if hour == 6.0 {
        DayPart::DawnEnd
    } else if (16.0..18.0).contains(&hour) {
        DayPart::Dusk
    } else if hour == 18.0 {
        DayPart::DuskEnd
    } else if (0.0..4.0).contains(&hour) {
        DayPart::Night
    } else if (7.0..12.0).contains(&hour) {
        DayPart::Morning
    } else if (12.0..16.0).contains(&hour) {
        DayPart::Midday
    } else if hour >= 19.0 {
        DayPart::Evening
    } else {
        DayPart::None
    }
}
/// getWeatherIndex: 1 in the Evening and the Night (the shipped presets have no night variant, so it changes nothing).
pub fn weather_index_of(part: DayPart) -> u8 {
    u8::from(matches!(part, DayPart::Evening | DayPart::Night))
}
/// Update's `dayTime` flag per part.
pub fn day_time_of(part: DayPart) -> bool {
    matches!(part, DayPart::DawnEnd | DayPart::Dusk | DayPart::Morning | DayPart::Midday)
}

// ---- the moons ----

/// LunarPhaseStates: a phase's X angle; None for no phase.
pub fn lunar_phase_x(phase: LunarPhase) -> Option<f64> {
    Some(match phase {
        LunarPhase::New => 180.0,
        LunarPhase::OneWax => 135.0,
        LunarPhase::HalfWax => 90.0,
        LunarPhase::ThreeWax => 45.0,
        LunarPhase::Full => 0.0,
        LunarPhase::ThreeWane => -45.0,
        LunarPhase::HalfWane => -90.0,
        LunarPhase::OneWane => -135.0,
        LunarPhase::None => return None,
    })
}
/// GetLunarPhaseLength, in days.
pub fn lunar_phase_length(phase: LunarPhase) -> f64 {
    match phase {
        LunarPhase::ThreeWane | LunarPhase::HalfWane | LunarPhase::OneWane => 5.0,
        LunarPhase::OneWax | LunarPhase::HalfWax => 6.0,
        LunarPhase::ThreeWax => 3.0,
        LunarPhase::Full | LunarPhase::New | LunarPhase::None => 1.0,
    }
}
/// GetPhaseDayOffset: the day within the phase from the 32-day ratio.
pub fn phase_day_offset(moon_ratio: f64) -> f64 {
    let r = moon_ratio;
    if r == 0.0 || r == 16.0 {
        0.0
    } else if r <= 5.0 {
        r - 1.0
    } else if r <= 10.0 {
        r - 6.0
    } else if r <= 15.0 {
        r - 11.0
    } else if r <= 22.0 {
        r - 17.0
    } else if r <= 28.0 {
        r - 23.0
    } else if r <= 31.0 {
        r - 29.0
    } else {
        0.0
    }
}
/// GetNextLunarPhase.
pub fn next_lunar_phase(phase: LunarPhase) -> LunarPhase {
    use LunarPhase::*;
    match phase {
        New => OneWax,
        OneWax => HalfWax,
        HalfWax => ThreeWax,
        ThreeWax => Full,
        Full => ThreeWane,
        ThreeWane => HalfWane,
        HalfWane => OneWane,
        OneWane => New,
        None => None,
    }
}
/// InterpolateAngle: the short way round.
pub fn interpolate_angle(start: f64, end: f64, t: f64) -> f64 {
    let mut delta = end - start;
    if delta > 180.0 {
        delta -= 360.0;
    } else if delta < -180.0 {
        delta += 360.0;
    }
    start + t * delta
}

/// One moon's phase, its progress through it and the X angle toward the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LunarPhaseState {
    pub phase: LunarPhase,
    pub progress: f64,
    pub interpolated_x: f64,
    pub moon_ratio: f64,
}

/// One moon's half of ChangeLunarPhases: Masser (`masser`) or Secunda.
pub fn lunar_phase_state(date: &GameDate, masser: bool) -> LunarPhaseState {
    let phase = lunar_phase(date, masser);
    let total_seconds_in_day = 86400.0;
    let current_second_of_day = date.hour * 3600.0 + date.minute * 60.0 + date.second.trunc();
    let phase_length = lunar_phase_length(phase);
    let offset = if masser { 3.0 } else { -1.0 };
    let moon_ratio = (day_of_year(date) + date.year * MONTHS_PER_YEAR * DAYS_PER_MONTH + offset) % 32.0;
    let day_offset = phase_day_offset(moon_ratio);
    let progress = (day_offset * total_seconds_in_day + current_second_of_day) / (phase_length * total_seconds_in_day);
    let interpolated_x = match (lunar_phase_x(phase), lunar_phase_x(next_lunar_phase(phase))) {
        (Some(x), Some(nx)) => interpolate_angle(x, nx, progress),
        _ => 0.0,
    };
    LunarPhaseState { phase, progress, interpolated_x, moon_ratio }
}

/// ApplyOrbitCalculations: the orbit angles, speeds, offsets and phases both moons take, as material properties.
pub fn orbit_parameters(masser: &LunarPhaseState, secunda: &LunarPhaseState) -> Material {
    let orbit_speed = 0.0000725;
    let mut masser_offset = masser.interpolated_x + 180.0;
    let mut secunda_offset = secunda.interpolated_x + 180.0;
    if masser.phase == LunarPhase::OneWane {
        masser_offset += 15.0 * masser.progress;
    } else if masser.phase == LunarPhase::New {
        masser_offset -= 5.0;
    }
    if secunda.phase == LunarPhase::OneWane {
        secunda_offset += 20.0 * secunda.progress;
    } else if secunda.phase == LunarPhase::New {
        secunda_offset -= 5.0;
    }
    let deg2rad = std::f64::consts::PI / 180.0;
    let mut masser_z = -20.0 * sin(deg2rad * masser.interpolated_x);
    let mut secunda_z = -30.0 * sin(deg2rad * secunda.interpolated_x);
    if masser.phase == LunarPhase::OneWane {
        masser_z += 15.0 * masser.progress;
    }
    if secunda.phase == LunarPhase::OneWane {
        secunda_z += 20.0 * secunda.progress;
    }
    Material::from([
        ("_MoonOrbitAngle", v(&[270.0, 90.0, masser_z, 0.0])),
        ("_MoonOrbitSpeed", n(orbit_speed)),
        ("_MoonOrbitOffset", n(masser_offset)),
        ("_SecundaOrbitAngle", v(&[270.0, 90.0, secunda_z, 0.0])),
        ("_SecundaOrbitSpeed", n(orbit_speed)),
        ("_SecundaOrbitOffset", n(secunda_offset)),
        ("_MoonPhase", v(&[masser.interpolated_x, 0.0, 0.0, 0.0])),
        ("_SecundaPhase", v(&[secunda.interpolated_x, 0.0, 0.0, 0.0])),
    ])
}

/// ChangeLunarPhases and ApplyOrbitCalculations for one date, written into the material; Masser's state, then
/// Secunda's.
pub fn apply_lunar_phases(mat: &mut Material, date: &GameDate) -> (LunarPhaseState, LunarPhaseState) {
    let masser = lunar_phase_state(date, true);
    let secunda = lunar_phase_state(date, false);
    mat.extend(orbit_parameters(&masser, &secunda));
    (masser, secunda)
}

// ---- the moons' places (the shader's MoonFunctions.cginc, for the world's moonlight) ----

type V3 = [f64; 3];
fn norm3(a: V3) -> V3 {
    let l = dfo_motor::jsmath::hypot3(a[0], a[1], a[2]);
    // `|| 1`: a zero or NaN length divides by 1
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [a[0] / l, a[1] / l, a[2] / l]
}
fn cross3(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot3(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// RotateWorldPosition: the cginc's row-major rotation by radians `rot`.
pub fn rotate_world_position(p: V3, rot: V3) -> V3 {
    let (cx, sx, cy, sy, cz, sz) = (cos(rot[0]), sin(rot[0]), cos(rot[1]), sin(rot[1]), cos(rot[2]), sin(rot[2]));
    let r0 = [cy * cz, -cy * sz, sy];
    let r1 = [cx * sz + sx * sy * cz, cx * cz - sx * sy * sz, -sx * cy];
    let r2 = [sx * sz - cx * sy * cz, sx * cz + cx * sy * sz, cx * cy];
    [dot3(r0, p), dot3(r1, p), dot3(r2, p)]
}
/// ElipsePosition.
pub fn ellipse_position(maj_min: [f64; 2], angle: f64) -> V3 {
    norm3([maj_min[0] * cos(angle), 0.0, maj_min[1] * sin(angle)])
}
/// GetOrbitPosition, the offset angles in degrees.
pub fn orbit_position(orbit_offset_angles: V3, maj_min: [f64; 2], angle: f64) -> V3 {
    let d = std::f64::consts::PI / 180.0;
    rotate_world_position(ellipse_position(maj_min, angle), orbit_offset_angles.map(|a| a * d))
}
/// RotateArbitraryAxis: the axis-angle rotation, degrees.
pub fn rotate_arbitrary_axis(p: V3, angle_deg: f64, axis: V3) -> V3 {
    let r = (angle_deg * std::f64::consts::PI) / 180.0;
    let (c, s) = (cos(r), sin(r));
    let t = 1.0 - c;
    let [ax, ay, az] = axis;
    let r0 = [c + ax * ax * t, ax * ay * t - az * s, ax * az * t + ay * s];
    let r1 = [ay * ax * t + az * s, c + ay * ay * t, ay * az * t - ax * s];
    let r2 = [az * ax * t - ay * s, az * ay * t + ax * s, c + az * az * t];
    [dot3(r0, p), dot3(r1, p), dot3(r2, p)]
}

/// Which moon: the material's property prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moon {
    Masser,
    Secunda,
}

fn mat_num(mat: &Material, key: &str) -> f64 {
    match mat.get(key) {
        Some(Mat::Num(x)) => *x,
        _ => f64::NAN,
    }
}
fn mat_vec3(mat: &Material, key: &str) -> V3 {
    match mat.get(key) {
        Some(Mat::Vec(x)) if x.len() >= 3 => [x[0], x[1], x[2]],
        _ => [f64::NAN; 3],
    }
}

/// Where a moon is, as the fragment shader places it, at `world_time` (the material's `_WorldTime` when None).
pub fn moon_direction(mat: &Material, which: Moon, world_time: Option<f64>) -> V3 {
    let p = match which {
        Moon::Masser => "Moon",
        Moon::Secunda => "Secunda",
    };
    let key = |k: &str| format!("_{p}{k}");
    let world_time = world_time.unwrap_or_else(|| mat_num(mat, "_WorldTime"));
    let angle = world_time * mat_num(mat, &key("OrbitSpeed"));
    let maj_min = [mat_num(mat, &key("SemiMajAxis")), mat_num(mat, &key("SemiMinAxis"))];
    let orbit = mat_vec3(mat, &key("OrbitAngle"));
    let current = orbit_position(orbit, maj_min, angle);
    let prev = orbit_position(orbit, maj_min, angle - 1.0);
    let up = norm3(cross3(current, prev));
    norm3(rotate_arbitrary_axis(current, mat_num(mat, &key("OrbitOffset")), up))
}

// ---- time, sun, fog colour ----

fn wrap_day(minute_of_day: f64) -> f64 {
    ((minute_of_day % 1440.0) + 1440.0) % 1440.0
}

/// UpdateWorldTime: `_WorldTime`, the seconds of the day.
pub fn world_time_seconds(minute_of_day: f64) -> f64 {
    wrap_day(minute_of_day) * 60.0
}

/// SunlightManager's curve time over the whole minute, unclamped.
pub fn sun_curve_time(minute_of_day: f64) -> f64 {
    let dawn = DAWN_HOUR * MINUTES_PER_HOUR;
    let day_range = DUSK_HOUR * MINUTES_PER_HOUR - dawn;
    (wrap_day(minute_of_day).floor() - dawn) / day_range
}

/// The direction to the sun the sky sees: it keeps turning under the horizon all night.
pub fn sun_light_direction(minute_of_day: f64) -> V3 {
    let t = sun_curve_time(minute_of_day);
    let a = std::f64::consts::PI * t;
    [cos(a), sin(a), 0.0]
}

/// worldClock.evaluateCurve: Hermite between keys, clamped at the ends. None where the JS throws (no keys, or keys
/// out of order).
fn evaluate_curve(keys: &[[f64; 4]], t: f64) -> Option<f64> {
    let first = keys.first()?;
    if t <= first[0] {
        return Some(first[1]);
    }
    let last = keys.last()?;
    if t >= last[0] {
        return Some(last[1]);
    }
    let mut i = 0;
    while t > keys.get(i + 1)?[0] {
        i += 1;
    }
    let [t0, v0, _, out_slope] = keys[i];
    let [t1, v1, in_slope, _] = *keys.get(i + 1)?;
    let dt = t1 - t0;
    let s = (t - t0) / dt;
    let s2 = s * s;
    let s3 = s2 * s;
    let h00 = 2.0 * s3 - 3.0 * s2 + 1.0;
    let h10 = s3 - 2.0 * s2 + s;
    let h01 = -2.0 * s3 + 3.0 * s2;
    let h11 = s3 - s2;
    Some(h00 * v0 + h10 * dt * out_slope + h01 * v1 + h11 * dt * in_slope)
}

/// `_LightColor0` in the skybox pass: the sun's linear colour times its curve-driven intensity. None where the
/// curve cannot be read.
pub fn sun_light_color(minute_of_day: f64, light_curve: &[[f64; 4]], weather_scale: f64) -> Option<V3> {
    let t = clamp01(sun_curve_time(minute_of_day));
    let intensity = SUN_RIG_INTENSITY * evaluate_curve(light_curve, t)? * weather_scale;
    Some(SUN_RIG_COLOR.map(|c| srgb_to_linear(c) * intensity))
}

/// Mathf.SmoothStep.
pub fn mathf_smooth_step(from: f64, to: f64, t: f64) -> f64 {
    let t = clamp01(t);
    let t = -2.0 * t * t * t + 3.0 * t * t;
    to * t + from * (1.0 - t)
}

/// setFogColor: the preset's day fog colour darkened as the sun sinks, sRGB. None when the colour does not parse.
pub fn fog_color_now(setting: &SkyboxSetting, atmosphere_lerp_duration: f64, sun_y: f64) -> Option<V3> {
    let day = parse_html_color(setting.fog_day_color.as_deref()?)?;
    let lerp_scale = mathf_smooth_step(atmosphere_lerp_duration, 0.0, sun_y);
    let lerp_scale = clamp01(lerp_scale / 0.66);
    let t = clamp01(lerp_scale * lerp_scale);
    Some([day[0] * (1.0 - t), day[1] * (1.0 - t), day[2] * (1.0 - t)])
}

// ---- lightning ----

/// The flash's point light while it is on: place, range, and colour times intensity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlashLight {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub range: f64,
    pub color: V3,
}

#[derive(Clone, Debug)]
struct Routine {
    t: f64,
    // (light on, seconds)
    steps: Vec<(bool, f64)>,
    step: Option<usize>,
    player_pos: V3,
}

/// LightningFlash: a point light over the player when a Thunder sky plays an ambient effect. `rng` gives 0..1 draws
/// in the order the JS takes Math.random's. Overlapping routines behave as Unity's coroutines.
pub struct LightningFlash<R: FnMut() -> f64> {
    rng: R,
    pub flash_duration: f64,
    pub time_scale: f64,
    light: (V3, f64, V3, f64),
    pub enabled: bool,
    routines: Vec<Routine>,
    live_pos: Option<V3>,
}

impl<R: FnMut() -> f64> LightningFlash<R> {
    /// The flash with its duration (the mod's 0.2) and time scale (1).
    pub fn new(rng: R, flash_duration: f64, time_scale: f64) -> Self {
        LightningFlash {
            rng,
            flash_duration,
            time_scale,
            light: ([0.0; 3], 0.0, [1.0; 3], 0.0),
            enabled: false,
            routines: Vec::new(),
            live_pos: None,
        }
    }

    fn range(&mut self, min: f64, max: f64) -> f64 {
        min + (self.rng)() * (max - min)
    }

    /// StartFlash: half the time a flash, a third of those double. True when one starts.
    pub fn start_flash(&mut self, player_pos: Option<V3>) -> bool {
        let Some(player_pos) = player_pos else { return false };
        if (self.rng)() >= 0.5 / self.time_scale {
            return false;
        }
        let steps = if (self.rng)() < 0.33 / self.time_scale {
            let half = (self.flash_duration * self.time_scale) / 2.0;
            vec![(true, half), (false, 0.1 * self.time_scale), (true, half)]
        } else {
            vec![(true, self.flash_duration * self.time_scale)]
        };
        self.routines.push(Routine { t: 0.0, steps, step: None, player_pos });
        true
    }

    fn flash_once(&mut self, p: V3) {
        let color = [self.range(0.8, 1.0), self.range(0.8, 1.0), self.range(0.8, 1.0)];
        let intensity = self.range(0.5, 1.5);
        let range = self.range(500.0, 1000.0);
        let x = p[0] + self.range(-10.0, 10.0);
        let y = p[1] + self.range(20.0, 40.0);
        let z = p[2] + self.range(-10.0, 10.0);
        self.light = ([x, y, z], range, color, intensity);
        self.enabled = true;
    }

    /// Advance the routines by a frame; the light while it is on. A routine's first frame turns the light on and is
    /// not charged, so every flash shows for at least one frame.
    pub fn tick(&mut self, dt: f64, player_pos: Option<V3>) -> Option<FlashLight> {
        self.live_pos = player_pos;
        let mut routines = std::mem::take(&mut self.routines);
        for r in &mut routines {
            let Some(mut step) = r.step else {
                r.step = Some(0);
                r.t = 0.0;
                self.enter(r, 0);
                continue;
            };
            r.t += dt;
            while step < r.steps.len() && r.t >= r.steps[step].1 {
                r.t -= r.steps[step].1;
                if r.steps[step].0 {
                    self.enabled = false;
                }
                step += 1;
                if step < r.steps.len() {
                    self.enter(r, step);
                }
            }
            r.step = Some(step);
        }
        routines.retain(|r| r.step.is_none_or(|s| s < r.steps.len()));
        self.routines = routines;
        if !self.enabled {
            return None;
        }
        let ([x, y, z], range, color, intensity) = self.light;
        Some(FlashLight { x, y, z, range, color: color.map(|c| c * intensity) })
    }

    fn enter(&mut self, r: &Routine, step: usize) {
        if r.steps[step].0 {
            self.flash_once(self.live_pos.unwrap_or(r.player_pos));
        }
    }

    /// StopAllCoroutines and the light off.
    pub fn stop_all(&mut self) {
        self.routines.clear();
        self.enabled = false;
    }
}

/// getWindDirection: Random.Range(0, 360) from a 0..1 roll.
pub fn wind_direction_roll(roll: f64) -> f64 {
    roll * 360.0
}

/// InitSnow's pixel-snow numbers: sizes as viewport fractions, the count (never applied by the mod). None takes the
/// mod's default.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PixelSnow {
    pub min_particle_size: f64,
    pub max_particle_size: f64,
    pub max_particles: f64,
}
pub fn pixel_snow_settings(min_size: Option<f64>, max_size: Option<f64>, max_particles: Option<f64>) -> PixelSnow {
    PixelSnow {
        min_particle_size: min_size.unwrap_or(100.0) / 100000.0,
        max_particle_size: max_size.unwrap_or(300.0) / 100000.0,
        max_particles: (max_particles.unwrap_or(20.0) * 1000.0).trunc(),
    }
}
