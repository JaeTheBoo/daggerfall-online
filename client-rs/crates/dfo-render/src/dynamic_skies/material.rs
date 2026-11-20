//! The skybox material (src/systems/dynamicSkies/dynamicSkies.js MATERIAL_DEFAULTS, initMaterial, applySkyboxSettings): every property the
//! BLBProceduralSkybox shader reads, by its shader name. Colours are sRGB (SetColor), vectors and floats raw, texture
//! slots the preset's file name. The mod's quirks are kept and marked QUIRK.

use super::presets::{parse_html_color, SkyboxSetting, TIMESCALE_FACTOR};
use std::collections::BTreeMap;

/// One material property.
#[derive(Clone, Debug, PartialEq)]
pub enum Prop {
    F(f64),
    V(Vec<f64>),
    /// A texture slot's file name (None: unassigned, the shader's own default).
    T(Option<String>),
}

/// The material, by property name.
#[derive(Clone, Debug, PartialEq)]
pub struct Material(pub BTreeMap<String, Prop>);

impl Material {
    pub fn f(&self, k: &str) -> f64 {
        match self.0.get(k) {
            Some(Prop::F(v)) => *v,
            _ => f64::NAN,
        }
    }
    pub fn v(&self, k: &str) -> &[f64] {
        match self.0.get(k) {
            Some(Prop::V(v)) => v,
            _ => &[],
        }
    }
    pub fn set_f(&mut self, k: &str, v: f64) {
        self.0.insert(k.to_string(), Prop::F(v));
    }
    pub fn set_v(&mut self, k: &str, v: &[f64]) {
        self.0.insert(k.to_string(), Prop::V(v.to_vec()));
    }
    fn set_t(&mut self, k: &str, v: &Option<String>) {
        self.0.insert(k.to_string(), Prop::T(v.clone()));
    }
    /// A colour that fails to parse leaves the slot as it was (the `if (TryParseHtmlString)` guards).
    fn color(&mut self, k: &str, hex: &Option<String>) {
        if let Some(c) = parse_html_color(hex.as_deref()) {
            self.set_v(k, &c);
        }
    }
}

/// BLBSkyboxMaterial.mat as it ships: (name, value) before any preset.
pub fn material_defaults() -> Material {
    use Prop::*;
    let t = |s: &str| T(Some(s.to_string()));
    let rows: Vec<(&str, Prop)> = vec![
        ("_SunSize", F(0.1)),
        ("_SunSizeConvergence", F(10.0)),
        ("_AtmosphereLerpDuration", F(0.66)),
        ("_AtmosphereNormalThickness", F(0.75)),
        ("_AtmosphereDawnDuskThickness", F(1.5)),
        ("_AtmosphereLerp", F(1.0)),
        ("_SkyTint", V(vec![0.3803922, 0.4627451, 0.8627451, 1.0])),
        ("_GroundColor", V(vec![0.2980392, 0.2980392, 0.2980392, 1.0])),
        ("_Exposure", F(1.5)),
        ("_NightStartHeight", F(0.01)),
        ("_NightEndHeight", F(-0.01)),
        ("_SkyFadeStart", F(-0.01)),
        ("_SkyFadeEnd", F(-0.04)),
        ("_stepSize", F(0.015)),
        ("_FogColor", V(vec![0.116297, 0.1280244, 0.1788433, 1.0])),
        ("_FogDayColor", V(vec![0.4666667, 0.5137255, 0.7176471, 1.0])),
        ("_FogNightColor", V(vec![0.0, 0.0, 0.0, 1.0])),
        ("_FogDistance", F(1500.0)),
        ("_MoonNightColor", V(vec![0.0, 0.0, 0.1529412, 1.0])),
        ("_CloudFadeHeight", F(0.2)),
        ("_CloudTopColor", V(vec![0.7803922, 0.7803922, 0.7803922, 1.0])),
        ("_CloudTopNightColor", V(vec![0.1882353, 0.1882353, 0.1882353, 1.0])),
        ("_CloudTopAlphaCutoff", F(0.02)),
        ("_CloudTopAlphaMax", F(0.757)),
        ("_CloudTopColorBoost", F(0.665)),
        ("_CloudTopNormalEffect", F(0.329)),
        ("_CloudTopOpacity", F(0.797)),
        ("_CloudTopBending", F(0.0)),
        ("_CloudTopSunScale", F(1.0)),
        ("_CloudTopSunLerpScale", F(1.0)),
        ("_CloudTopSunColor", V(vec![0.09803922, 0.09803922, 0.09803922, 1.0])),
        ("_CloudColor", V(vec![0.7803922, 0.7803922, 0.7803922, 1.0])),
        ("_CloudNightColor", V(vec![0.1372549, 0.1372549, 0.1607843, 1.0])),
        ("_CloudAlphaCutoff", F(0.02)),
        ("_CloudAlphaMax", F(0.757)),
        ("_CloudColorBoost", F(0.665)),
        ("_CloudNormalEffect", F(0.665)),
        ("_CloudNormalSpeed", F(0.0)),
        ("_CloudOpacity", F(0.557)),
        ("_CloudSpeed", F(0.000104125)),
        ("_CloudDirection", F(0.0)),
        ("_CloudBending", F(0.15)),
        ("_CloudBlendSpeed", F(0.0)),
        ("_CloudBlendScale", F(0.0)),
        ("_CloudBlendLB", F(0.0)),
        ("_CloudBlendUB", F(0.0)),
        ("_CloudSunScale", F(1.0)),
        ("_CloudSunLerpScale", F(1.0)),
        ("_CloudSunColor", V(vec![0.1019608, 0.1019608, 0.1019608, 1.0])),
        ("_StarBending", F(1.0)),
        ("_TwinkleBoost", F(1.0)),
        ("_TwinkleSpeed", F(0.004165)),
        ("_MoonColor", V(vec![0.6705883, 0.6705883, 0.6705883, 1.0])),
        ("_MoonMaxSize", F(0.11)),
        ("_MoonMinSize", F(0.11)),
        ("_MoonOrbitAngle", V(vec![270.0, 90.0, 18.21058, 0.0])),
        ("_MoonOrbitOffset", F(65.57854)),
        ("_MoonOrbitSpeed", F(0.0000725)),
        ("_MoonSemiMajAxis", F(1.0)),
        ("_MoonSemiMinAxis", F(1.0)),
        ("_MoonPhaseOption", F(0.0)),
        ("_MoonPhase", V(vec![-114.4215, 0.0, 0.0, 0.0])),
        ("_MoonSpinOption", F(0.0)),
        ("_MoonTidalAngle", V(vec![0.0, 300.0, 0.0, 0.0])),
        ("_MoonSpinSpeed", V(vec![0.00833, 0.0, 0.0, 0.0])),
        ("_SecundaColor", V(vec![0.6705883, 0.6705883, 0.6705883, 1.0])),
        ("_SecundaMaxSize", F(0.07)),
        ("_SecundaMinSize", F(0.07)),
        ("_SecundaOrbitAngle", V(vec![270.0, 90.0, 29.38951, 0.0])),
        ("_SecundaOrbitOffset", F(101.5785)),
        ("_SecundaOrbitSpeed", F(0.0000725)),
        ("_SecundaSemiMajAxis", F(0.6)),
        ("_SecundaSemiMinAxis", F(0.9)),
        ("_SecundaPhaseOption", F(0.0)),
        ("_SecundaPhase", V(vec![-78.42146, 0.0, 0.0, 0.0])),
        ("_SecundaSpinOption", F(0.0)),
        ("_SecundaTidalAngle", V(vec![30.0, 160.0, -30.0, 0.0])),
        ("_SecundaSpinSpeed", V(vec![0.1, 0.0, 0.0, 0.0])),
        ("_WorldTime", F(0.0)),
        ("_CloudTopDiffuse", t("CdMSunny")),
        ("_CloudTopDiffuse_ST", V(vec![0.2, 0.2, 0.0, 0.0])),
        ("_CloudTopNormal", t("CdMCloudsNormal")),
        ("_CloudTopNormal_ST", V(vec![1.0, 1.0, 0.0, 0.0])),
        ("_CloudDiffuse", t("CdMSunny2")),
        ("_CloudDiffuse_ST", V(vec![0.25, 0.25, 0.5, 0.0])),
        ("_CloudNormal", t("CdMCloudsNormal")),
        ("_CloudNormal_ST", V(vec![1.0, 1.0, 0.0, 0.0])),
        ("_StarTex", t("VanillaStars")),
        ("_StarTex_ST", V(vec![0.25, 0.25, 0.0, 0.0])),
        ("_StarTwinkleTex", t("VanillaStarsTwinkleMask")),
        ("_StarTwinkleTex_ST", V(vec![0.25, 0.25, 0.0, 0.0])),
        ("_TwinkleTex", t("NLstarsHighlight")),
        ("_TwinkleTex_ST", V(vec![1.0, 1.0, 0.0, 0.0])),
        ("_MoonTex", t("PixelMars")),
        ("_MoonTex_ST", V(vec![0.0, 0.0, 0.0, 0.0])),
        ("_SecundaTex", t("PixelEnceladus")),
        ("_SecundaTex_ST", V(vec![0.0, 0.0, 0.0, 0.0])),
    ];
    Material(rows.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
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

/// A texture's import: (name, bilinear, mips, sRGB, normal map). The star FIELD is filtered (a departure: Point
/// magnified the field's authored stipple into dark blocks); the masks and the noise stay Point.
pub const TEXTURE_IMPORTS: [(&str, bool, bool, bool, bool); 19] = [
    ("CdMSunny", false, true, true, false),
    ("CdMSunny2", false, true, true, false),
    ("CdMCloudsNormal", true, false, false, true),
    ("CdMCloudy", false, true, true, false),
    ("CdMRain", false, true, true, false),
    ("CdMOvercast2", false, true, true, false),
    ("CdMThunder", false, true, true, false),
    ("CdMSnow", false, true, true, false),
    ("VanillaStars", true, true, true, false),
    ("VanillaStarsTwinkleMask", false, true, true, false),
    ("NLstarsHighlight", false, true, true, false),
    ("DefaultStars", true, false, true, false),
    ("DefaultStarsTwinkleMask", false, false, false, false),
    ("DefaultStarsTwinkleNoise", false, true, true, false),
    ("NLStarsBlack", true, true, true, false),
    ("NLStarsThiefTwinkleMask", false, true, true, false),
    ("PixelMars", false, false, true, false),
    ("PixelEnceladus", false, true, true, false),
    ("PixelSnow", false, false, true, false),
];

/// The shader's own default texel for an unassigned slot ("black", "bump", "white").
pub fn slot_default_texel(slot: &str) -> [u8; 4] {
    match slot {
        "_CloudTopNormal" | "_CloudNormal" => [128, 128, 255, 128],
        "_MoonTex" | "_SecundaTex" => [255, 255, 255, 255],
        _ => [0, 0, 0, 255],
    }
}

/// initMaterial: the values Init writes before the first preset; `wind_direction` is getWindDirection's roll.
pub fn init_material(wind_direction: f64) -> Material {
    let mut m = material_defaults();
    m.set_f("_AtmosphereNormalThickness", 0.75);
    m.set_f("_AtmosphereDawnDuskThickness", 0.75);
    m.set_f("_AtmosphereLerp", 0.0);
    m.set_v("_SkyTint", &[0.5294118, 0.8078431, 0.9215686, 1.0]);
    m.set_f("_SunSize", 0.04);
    m.set_f("_SunSizeConvergence", 2.0);
    m.set_f("_SkyFadeStart", -0.01);
    m.set_f("_SkyFadeEnd", -0.04);
    m.set_f("_NightStartHeight", 0.01);
    m.set_f("_NightEndHeight", -0.01);
    m.set_f("_CloudDirection", wind_direction);
    m
}

/// applySkyboxSettings: ApplySkyboxSettings with refreshTextures and updateMoons (always true).
pub fn apply_skybox_settings(m: &mut Material, s: &SkyboxSetting) {
    let (top, bot, st, ma, se) = (&s.top_clouds, &s.bottom_clouds, &s.stars, &s.masser, &s.secunda);
    m.set_f("_SunSize", s.sun_size);
    m.set_f("_SunSizeConvergence", s.sun_size_convergence.trunc());
    m.set_f("_AtmosphereLerpDuration", s.atmosphere_lerp_duration);
    m.set_f("_AtmosphereLerp", s.atmosphere_lerp);
    m.set_f("_AtmosphereNormalThickness", s.atmosphere_normal_thickness);
    m.set_f("_AtmosphereDawnDuskThickness", s.atmosphere_dawn_dusk_thickness);
    m.color("_SkyTint", &s.sky_tint);
    m.color("_GroundColor", &s.ground_color);
    // AmbientColor / AmbientIntensity: parsed and never applied
    m.set_f("_Exposure", s.exposure);
    m.set_f("_NightStartHeight", s.night_start_height);
    m.set_f("_NightEndHeight", s.night_end_height);
    m.set_f("_SkyFadeStart", s.sky_fade_start);
    m.set_f("_SkyFadeEnd", s.sky_end_start);
    m.set_f("_stepSize", s.step_size);
    m.color("_FogDayColor", &s.fog_day_color);
    m.color("_FogNightColor", &s.fog_night_color);
    m.set_f("_FogDistance", s.fog_distance);
    m.color("_MoonNightColor", &s.moon_night_color);
    m.set_f("_CloudFadeHeight", s.cloud_fade_height);
    m.color("_CloudTopColor", &top.day_color);
    m.color("_CloudTopNightColor", &top.night_color);
    m.set_f("_CloudTopAlphaCutoff", top.alpha_treshold);
    m.set_f("_CloudTopAlphaMax", top.alpha_max);
    m.set_f("_CloudTopColorBoost", top.color_boost);
    m.set_f("_CloudTopOpacity", top.opacity);
    m.set_f("_CloudTopNormalEffect", top.normal_effect);
    m.set_f("_CloudTopBending", top.bending);
    m.set_f("_CloudTopSunScale", top.sun_color_scale);
    m.set_f("_CloudTopSunLerpScale", top.sun_color_lerp_scale);
    m.color("_CloudTopSunColor", &top.sun_color);
    m.color("_CloudColor", &bot.day_color);
    m.color("_CloudNightColor", &bot.night_color);
    m.set_f("_CloudAlphaCutoff", bot.alpha_treshold);
    m.set_f("_CloudAlphaMax", bot.alpha_max);
    m.set_f("_CloudColorBoost", bot.color_boost);
    m.set_f("_CloudNormalEffect", bot.normal_effect);
    m.set_f("_CloudOpacity", bot.opacity);
    m.set_f("_CloudSpeed", bot.speed * TIMESCALE_FACTOR);
    m.set_f("_CloudDirection", bot.direction); // QUIRK: the preset's 0 overwrites Init's random wind
    m.set_f("_CloudBending", bot.bending);
    m.set_f("_CloudBlendSpeed", bot.blend_speed * TIMESCALE_FACTOR);
    m.set_f("_CloudBlendScale", bot.blend_scale);
    m.set_f("_CloudBlendLB", bot.blend_lb);
    m.set_f("_CloudBlendUB", bot.blend_ub);
    m.set_f("_CloudSunScale", top.sun_color_scale); // QUIRK: TopClouds, verbatim
    m.set_f("_CloudSunLerpScale", bot.sun_color_lerp_scale);
    m.color("_CloudSunColor", &bot.sun_color);
    // refreshTextures
    m.set_t("_CloudTopDiffuse", &top.clouds_texture_file);
    m.set_t("_CloudTopNormal", &top.clouds_normal_texture_file);
    m.set_v("_CloudTopDiffuse_ST", &[top.tiling_x, top.tiling_y, top.offset_x, top.offset_y]);
    m.set_t("_CloudDiffuse", &bot.clouds_texture_file);
    m.set_t("_CloudNormal", &bot.clouds_normal_texture_file);
    m.set_v("_CloudDiffuse_ST", &[bot.tiling_x, bot.tiling_y, bot.offset_x, bot.offset_y]);
    let stars_st = [st.stars_tiling_x, st.stars_tiling_y, st.stars_offset_x, st.stars_offset_y];
    m.set_t("_StarTex", &st.stars_texture_file);
    m.set_v("_StarTex_ST", &stars_st);
    m.set_t("_StarTwinkleTex", &st.stars_twinkle_texture_file);
    m.set_v("_StarTwinkleTex_ST", &stars_st);
    m.set_t("_TwinkleTex", &st.twinkle_texture_file);
    // QUIRK: the stars' offset
    m.set_v("_TwinkleTex_ST", &[st.twinkle_tiling_x, st.twinkle_tiling_y, st.stars_offset_x, st.stars_offset_y]);
    m.set_t("_MoonTex", &ma.moon_texture_file);
    m.set_v("_MoonTex_ST", &[ma.tiling_x, ma.tiling_y, ma.offset_x, ma.offset_y]);
    m.set_t("_SecundaTex", &se.moon_texture_file);
    m.set_v("_SecundaTex_ST", &[se.tiling_x, se.tiling_y, se.offset_x, se.offset_y]);
    m.set_f("_StarBending", st.star_bending);
    m.set_f("_TwinkleBoost", st.twinkle_boost);
    m.set_f("_TwinkleSpeed", st.twinkle_speed * TIMESCALE_FACTOR);
    // updateMoons
    m.color("_MoonColor", &ma.moon_color);
    m.set_f("_MoonMinSize", ma.min_size);
    m.set_f("_MoonMaxSize", ma.max_size);
    m.set_f("_MoonSemiMinAxis", ma.semi_min_axis);
    m.set_f("_MoonSemiMajAxis", ma.semi_maj_axis);
    m.set_f("_MoonPhaseOption", ma.auto_phase);
    m.set_f("_MoonSpinOption", ma.spin);
    // QUIRK: not a shader property; _MoonTidalAngle keeps the material's
    m.set_v("_MasserTidalAngle", &ma.tidal_angle);
    m.set_v("_MoonSpinSpeed", &ma.spin_speed.map(|v| v * TIMESCALE_FACTOR));
    m.color("_SecundaColor", &se.moon_color);
    m.set_f("_SecundaMinSize", se.min_size);
    m.set_f("_SecundaMaxSize", se.max_size);
    m.set_f("_SecundaSemiMinAxis", se.semi_min_axis);
    m.set_f("_SecundaSemiMajAxis", se.semi_maj_axis);
    m.set_f("_SecundaSpinOption", se.spin);
    m.set_v("_SecundaTidalAngle", &se.tidal_angle);
    m.set_v("_SecundaSpinSpeed", &se.spin_speed); // not timescaled, verbatim
}
