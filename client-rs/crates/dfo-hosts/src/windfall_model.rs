//! Windfall's wind model (src/systems/windfall.js, WindMod, WindNaturalPlanner and WindRecordWeights off the mod's
//! assembly): the nature records' response bytes, the day's plan and its natural event, the presentation state, the
//! gusts, the profile the flora sway by, the save record and the console's status. Single precision where the C#
//! runs in float (every `f` below is the JS's Math.fround), so the frames match the JS bit for bit. The answer feeds
//! [`WindFrame`](crate::windfall::WindFrame) and the leaves; it decides nothing.

use dfo_mw::jsmath::{hypot, v8math};
use dfo_render::sky::NetRandom;

use crate::weather::Weather;

fn f(v: f64) -> f64 {
    v as f32 as f64
}
// NaN passes through both, as it does through the JS's comparisons.
fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}
fn clamp_f(v: f64, lo: f64, hi: f64) -> f64 {
    v.clamp(lo, hi)
}
/// src/systems/mathf.js lerpF: Mathf.Lerp in float, t clamped.
fn lerp_f(a: f64, b: f64, t: f64) -> f64 {
    f(a + f(f(b - a) * clamp01(t)))
}
/// Math.max(0, v): NaN stays NaN, as in the JS (Rust's max would answer 0).
fn max0(v: f64) -> f64 {
    if v.is_nan() || v > 0.0 {
        v
    } else {
        0.0
    }
}
/// Math.sign.
fn sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        v
    }
}
/// Mathf.MoveTowards.
fn move_towards(c: f64, t: f64, d: f64) -> f64 {
    if f(t - c).abs() <= d {
        t
    } else {
        f(c + sign(f(t - c)) * d)
    }
}
/// Mathf.Repeat.
fn repeat_f(t: f64, length: f64) -> f64 {
    clamp_f(f(t - f(f(f(t / length).floor()) * length)), 0.0, length)
}

const PI_F: f64 = std::f32::consts::PI as f64;
fn two_pi_f() -> f64 {
    f(PI_F * 2.0)
}

/// src/systems/windfall.js WINDFALL_NATURE: the archives the mod patches.
pub const WINDFALL_NATURE: (i32, i32) = (500, 511);

/// NaturalEventSource.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Natural {
    None = 0,
    WindyPeriod = 1,
    Windstorm = 2,
}

/// WindMod.PresentationState.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presentation {
    Normal = 0,
    Windy = 1,
    Storm = 2,
}

/// WindMod.DebugWindMode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugMode {
    Auto = 0,
    Normal = 1,
    Windy = 2,
    Storm = 3,
}

/// DFU's WeatherType as the mod reads it: the sandstorm is Thunder, the ashfall Overcast.
pub fn windfall_weather(w: Weather) -> i32 {
    match w {
        Weather::Sandstorm => 5,
        Weather::Ashfall => 2,
        w => w as i32,
    }
}
const W_RAIN: i32 = 4;
const W_THUNDER: i32 = 5;
const W_SNOW: i32 = 6;

/// src/systems/windfall.js RESPONSE: Low, Medium, Full.
pub const RESPONSE: [u8; 3] = [89, 166, 255];

/// WindRecordWeights.Weights[archive - 500][record].
#[rustfmt::skip]
pub const RECORD_WEIGHTS: [[u8; 32]; 12] = [
    [0,166,89,255,0,89,89,89,89,166,166,255,255,255,255,255,255,0,255,89,166,166,166,89,166,255,89,166,0,0,255,0],
    [0,166,89,0,0,0,0,89,89,89,0,255,255,255,255,255,255,255,89,0,255,89,0,0,0,89,89,89,89,89,255,166],
    [0,0,0,0,0,0,0,89,89,0,0,0,255,255,255,0,255,255,255,0,166,89,0,166,0,0,89,89,89,89,0,89],
    [0,0,0,0,0,255,0,0,89,0,0,0,0,255,0,0,0,89,0,0,0,0,0,0,89,255,89,166,0,89,0,89],
    [0,166,89,0,0,0,0,89,89,0,0,255,255,255,255,255,255,255,255,0,0,89,89,0,0,255,89,166,166,89,0,0],
    [0,166,89,0,0,0,0,89,89,0,0,255,255,255,255,255,0,255,255,0,0,89,89,0,0,255,89,166,166,89,0,0],
    [0,0,89,0,0,255,0,89,89,166,0,255,255,255,255,255,255,0,0,0,0,89,89,89,0,255,89,166,0,89,255,89],
    [0,0,0,0,0,255,0,89,89,89,0,255,255,255,255,0,255,0,0,0,0,89,89,166,0,255,89,166,0,89,89,89],
    [0,0,89,0,0,0,0,89,89,0,0,0,0,255,89,255,0,0,0,0,0,89,0,0,0,0,89,166,166,89,0,0],
    [0,0,89,0,0,0,0,89,89,0,0,0,0,0,89,0,0,0,0,0,0,89,0,0,0,0,89,166,166,89,0,0],
    [0,0,89,0,0,255,0,89,89,89,0,255,255,255,0,255,0,0,0,0,0,255,89,89,0,255,89,0,0,89,255,0],
    [0,0,0,0,0,255,0,89,89,89,0,255,0,255,0,0,0,0,0,0,0,255,89,166,0,255,89,89,0,89,89,0],
];

/// Seasons of the Iliac Bay's own atlases (SIB_WEIGHTS), keyed by archive and SeasonHelper prefix (SIB_ATLAS).
#[rustfmt::skip]
const SIB: [(i32, char, [u8; 32]); 11] = {
    const HAUNTED_FALL: [u8; 32] = [0,0,0,89,0,0,0,0,89,89,89,255,0,0,255,89,255,0,0,255,0,0,89,0,0,0,0,89,166,166,89,255];
    const HAUNTED_SPRING_WINTER: [u8; 32] = [255,255,0,89,0,0,0,0,89,89,89,255,0,0,255,89,255,0,0,255,0,0,89,0,0,0,0,89,166,166,89,255];
    const HILLS_FALL: [u8; 32] = [255,255,0,89,0,0,255,0,89,166,255,255,255,255,255,255,255,0,0,0,0,89,0,255,89,166,0,89,255,89,255,89];
    const HILLS_SPRING: [u8; 32] = [255,255,0,89,0,0,255,0,89,89,166,255,255,255,255,255,255,255,0,0,0,255,89,89,89,0,255,89,166,0,89,255];
    const HILLS_WINTER: [u8; 32] = [255,255,0,255,0,0,255,0,89,89,0,255,255,255,255,255,255,0,0,0,0,89,0,166,0,255,89,166,0,89,89,255];
    const MOUNTAIN_FALL: [u8; 32] = [0,0,0,89,0,0,255,0,89,89,89,255,255,255,255,0,255,0,0,0,0,0,255,89,89,0,255,89,0,0,89,255];
    const MOUNTAIN_SPRING: [u8; 32] = [255,255,0,89,0,0,255,0,89,89,89,255,255,255,255,0,255,0,0,0,0,0,255,89,89,0,255,89,0,0,89,255];
    const TEMPERATE_FALL: [u8; 32] = [255,255,166,89,0,0,0,0,0,89,89,255,255,255,255,255,255,255,255,255,0,0,89,89,0,0,0,89,166,166,89,255];
    const TEMPERATE_SPRING: [u8; 32] = [89,89,166,89,0,0,0,0,89,0,166,255,255,255,255,255,255,255,255,255,89,89,89,89,0,89,255,89,166,166,89,89];
    const TEMPERATE_WINTER: [u8; 32] = [255,255,0,0,0,0,0,89,255,0,0,255,255,255,255,255,255,255,0,0,0,0,255,89,166,166,89,255,0,255,255,255];
    [
        (504, 'I', TEMPERATE_FALL), (504, 'J', TEMPERATE_SPRING), (505, 'K', TEMPERATE_WINTER),
        (506, 'D', HILLS_FALL), (506, 'E', HILLS_SPRING), (507, 'F', HILLS_WINTER),
        (508, 'A', HAUNTED_FALL), (508, 'B', HAUNTED_SPRING_WINTER), (509, 'C', HAUNTED_SPRING_WINTER),
        (510, 'G', MOUNTAIN_FALL), (510, 'H', MOUNTAIN_SPRING),
    ]
};

/// The name SeasonHelper gives the atlas it builds for `archive` under `prefix`.
pub fn season_helper_atlas_name(prefix: &str, archive: i32) -> String {
    format!("SeasonHelper {prefix} TEXTURE.{archive}")
}

/// WindRecordWeights.GetResponseByte.
pub fn response_byte(archive: i32, record: i32) -> u8 {
    let Some(row) = usize::try_from(archive - 500).ok().and_then(|i| RECORD_WEIGHTS.get(i)) else { return 0 };
    usize::try_from(record).ok().and_then(|r| row.get(r)).copied().unwrap_or(0)
}

/// WindRecordWeights.GetResponseByteForAtlas: an atlas named `SeasonHelper <A-Z> TEXTURE.<archive>` reads its own
/// table, any other the classic one.
pub fn response_byte_for_atlas(archive: i32, record: i32, atlas: &str) -> u8 {
    let parsed = atlas.strip_prefix("SeasonHelper ").and_then(|rest| {
        let mut ch = rest.chars();
        let p = ch.next().filter(|c| c.is_ascii_uppercase())?;
        let num = ch.as_str().strip_prefix(" TEXTURE.")?;
        (!num.is_empty() && num.bytes().all(|b| b.is_ascii_digit())).then_some((p, num.parse::<f64>().ok()?))
    });
    let table = parsed
        .filter(|&(_, n)| n == archive as f64)
        .and_then(|(p, _)| SIB.iter().find(|(a, q, _)| *a == archive && *q == p).map(|t| &t.2));
    match table {
        None => response_byte(archive, record),
        Some(t) => usize::try_from(record).ok().and_then(|r| t.get(r)).copied().unwrap_or(0),
    }
}

/// src/systems/windfall.js windfallResponse: the record's share of the lean, 0 off the nature archives.
pub fn windfall_response(archive: i32, record: i32, season_prefix: Option<&str>) -> f64 {
    if !(WINDFALL_NATURE.0..=WINDFALL_NATURE.1).contains(&archive) {
        return 0.0;
    }
    let b = match season_prefix {
        Some(p) => response_byte_for_atlas(archive, record, &season_helper_atlas_name(p, archive)),
        None => response_byte(archive, record),
    };
    b as f64 / 255.0
}

/// WindNaturalPlanner.StableHash: FNV-1a's offset and prime, a 13-bit xorshift after each multiply.
pub fn planner_stable_hash(values: &[i64]) -> i32 {
    let mut h: u32 = 2166136261;
    for &v in values {
        h ^= v as u32;
        h = h.wrapping_mul(16777619);
        h ^= h >> 13;
    }
    h as i32
}

/// HashUnit: the low 31 bits over 2^31, in float.
pub fn hash_unit(value: i32) -> f64 {
    f((value & 0x7fffffff) as f64) / 2147483648.0
}

fn range_inclusive(min: i64, max: i64, unit: f64) -> i64 {
    if max <= min {
        return min;
    }
    let n = max - min + 1;
    min + (n - 1).min(f(clamp01(unit) * n as f64).floor() as i64)
}

/// The day's plan (WindNaturalPlanner.Build).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub context_key: i32,
    pub daily_roll: f64,
    pub escalation_roll: f64,
    pub planned_source: Natural,
    pub start_minute: i64,
    pub end_minute: i64,
}

/// WindNaturalPlanner.Build.
pub fn build_natural_plan(context_key: i32, windstorm_frequency: f64, minutes_per_day: i64) -> Plan {
    let k = context_key as i64;
    let daily_roll = hash_unit(planner_stable_hash(&[k, 1327217884]));
    let escalation_roll = hash_unit(planner_stable_hash(&[k, 998940193]));
    let storm = clamp01(f(f(0.08) * max0(windstorm_frequency)));
    let source = if escalation_roll < storm { Natural::Windstorm } else { Natural::WindyPeriod };
    let (lo, hi) = if source == Natural::Windstorm { (60, 180) } else { (180, 360) };
    let mut length = range_inclusive(lo, hi, hash_unit(planner_stable_hash(&[k, 1819596163, source as i64])));
    length = length.min(minutes_per_day.max(1)).max(1);
    let start = range_inclusive(
        0,
        (minutes_per_day - length).max(0),
        hash_unit(planner_stable_hash(&[k, 433440687, source as i64])),
    );
    Plan {
        context_key,
        daily_roll,
        escalation_roll,
        planned_source: source,
        start_minute: start,
        end_minute: start + length,
    }
}

/// ComputeEffectiveChance: the product in double, cast to float, clamped.
pub fn effective_chance(authored: f64, overall: f64, season: f64, geography: f64, weather: f64, cooldown: f64) -> f64 {
    clamp01(f(max0(authored) * max0(overall) * max0(season) * max0(geography) * max0(weather) * max0(cooldown)))
}

/// CooldownMultiplier: none the day after a natural event (nor the same day under another context), half the day
/// after that.
pub fn cooldown_multiplier(current_day: i64, context_key: i32, last_day: i64, last_context: i32) -> f64 {
    if last_day < 0 || current_day < last_day {
        return 1.0;
    }
    match current_day - last_day {
        0 if context_key != last_context => 0.0,
        1 => 0.0,
        2 => 0.5,
        _ => 1.0,
    }
}

/// IsWithinWindow.
pub fn is_within_window(plan: &Plan, minute: i64) -> bool {
    minute >= plan.start_minute && minute < plan.end_minute
}
/// ScaleAutomaticDelay: a frequency of 0 is never.
pub fn scale_automatic_delay(delay: f64, frequency: f64) -> f64 {
    if frequency <= 0.0 {
        f64::INFINITY
    } else {
        f(max0(delay) / frequency)
    }
}
/// ScaleGust.
pub fn scale_gust(strength: f64, multiplier: f64) -> f64 {
    clamp01(f(max0(strength) * max0(multiplier)))
}
/// SeasonWindChance (Fall 0, Spring 1, Summer 2, Winter 3).
pub fn season_wind_chance(season: i32) -> f64 {
    match season {
        1 => f(0.11),
        2 => f(0.07),
        0 => f(0.16),
        3 => f(0.18),
        _ => 0.0,
    }
}
/// GeographyWindMultiplier: Ocean (223) through HauntedWoodlands (232).
pub fn geography_wind_multiplier(climate: i32) -> f64 {
    const G: [f64; 10] = [1.5, 1.3, 1.3, 1.7, 0.6, 0.7, 1.0, 1.2, 0.9, 0.9];
    usize::try_from(climate - 223).ok().and_then(|i| G.get(i)).map_or(1.0, |&v| f(v))
}
/// REGION_KEYS: the climate's slot in [`Settings::region`] (ocean, desert, mountain, rainforest, swamp, subtropical,
/// mountainWoods, woodlands, hauntedWoodlands, unknown).
fn region_slot(climate: i32) -> usize {
    const SLOT: [usize; 10] = [0, 1, 1, 2, 3, 4, 5, 6, 7, 8];
    usize::try_from(climate - 223).ok().and_then(|i| SLOT.get(i)).copied().unwrap_or(9)
}

/// A WindProfile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Profile {
    pub strength: f64,
    pub sway_amplitude: f64,
    pub sway_frequency: f64,
    pub shiver_amplitude: f64,
    pub shiver_frequency: f64,
}

impl Profile {
    fn lerp(a: &Profile, b: &Profile, t: f64) -> Profile {
        let t = clamp01(t);
        Profile {
            strength: lerp_f(a.strength, b.strength, t),
            sway_amplitude: lerp_f(a.sway_amplitude, b.sway_amplitude, t),
            sway_frequency: lerp_f(a.sway_frequency, b.sway_frequency, t),
            shiver_amplitude: lerp_f(a.shiver_amplitude, b.shiver_amplitude, t),
            shiver_frequency: lerp_f(a.shiver_frequency, b.shiver_frequency, t),
        }
    }
}

/// The presentation's settings (src/systems/windfallEffects.js reads them).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PresentationSettings {
    pub audio_enabled: bool,
    pub audio_volume: f64,
    pub regular_wind_volume: f64,
    pub gust_volume: f64,
    pub ruffle_volume: f64,
    pub leaves_enabled: bool,
    pub leaf_amount: f64,
    pub ambient_leaf_amount: f64,
    pub snow_flurries_enabled: bool,
    pub snow_flurry_amount: f64,
}

/// WindMod's settings, clamped as LoadSettings clamps them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub wind_direction_degrees: f64,
    pub overall_frequency: f64,
    pub natural_windstorm_frequency: f64,
    pub gust_frequency: f64,
    pub gust_strength: f64,
    pub normal: Profile,
    pub windy: Profile,
    pub gust: Profile,
    pub storm: Profile,
    /// Fall, Spring, Summer, Winter.
    pub season: [f64; 4],
    /// ocean, desert, mountain, rainforest, swamp, subtropical, mountainWoods, woodlands, hauntedWoodlands, unknown.
    pub region: [f64; 10],
    /// sunny, cloudy, overcast, fog, rain, snow.
    pub weather: [f64; 6],
    pub presentation: PresentationSettings,
}

const fn prof(strength: f32, sa: f32, sf: f32, ha: f32, hf: f32) -> Profile {
    Profile {
        strength: strength as f64,
        sway_amplitude: sa as f64,
        sway_frequency: sf as f64,
        shiver_amplitude: ha as f64,
        shiver_frequency: hf as f64,
    }
}

/// src/systems/windfall.js WINDFALL_BUILT_IN: WindMod's own defaults.
pub const WINDFALL_BUILT_IN: Settings = Settings {
    enabled: true,
    wind_direction_degrees: 35.0,
    overall_frequency: 1.0,
    natural_windstorm_frequency: 1.0,
    gust_frequency: 1.0,
    gust_strength: 1.0,
    normal: prof(0.2, 0.014, 0.2, 0.006, 0.6),
    windy: prof(0.2, 0.026, 0.6, 0.012, 1.1),
    gust: prof(0.6, 0.026, 0.8, 0.012, 1.7),
    storm: prof(0.6, 0.026, 0.8, 0.012, 1.7),
    season: [1.0; 4],
    region: [1.0; 10],
    weather: [1.0; 6],
    presentation: PresentationSettings {
        audio_enabled: true,
        audio_volume: 0.5f32 as f64,
        regular_wind_volume: 1.0,
        gust_volume: 1.0,
        ruffle_volume: 1.0,
        leaves_enabled: true,
        leaf_amount: 2.4f32 as f64,
        ambient_leaf_amount: 1.0,
        snow_flurries_enabled: true,
        snow_flurry_amount: 1.0,
    },
};

/// src/systems/windfall.js windfallSettings: the mod's keys read through `num` (a number, NaN when missing) and `flag` (true only
/// when the setting is the boolean true), clamped as LoadSettings clamps them.
pub fn windfall_settings(num: impl Fn(&str) -> f64, flag: impl Fn(&str) -> bool) -> Settings {
    let read = |k: &str| f(num(k));
    let pct = |k: &str| clamp_f(f(read(k) * f(0.01)), 0.0, 2.0);
    let profile = |s: &str| Profile {
        strength: clamp_f(read(&format!("{s}.Strength")), 0.0, 1.5),
        sway_amplitude: clamp_f(f(read(&format!("{s}.SwayAmountPercent")) * f(0.01)), 0.0, f(0.08)),
        sway_frequency: clamp_f(read(&format!("{s}.SwaySpeed")), f(0.05), 1.5),
        shiver_amplitude: clamp_f(f(read(&format!("{s}.ShiverAmountPercent")) * f(0.01)), 0.0, f(0.03)),
        shiver_frequency: clamp_f(read(&format!("{s}.ShiverSpeed")), 0.5, 8.0),
    };
    let region = [
        "Ocean",
        "Desert",
        "Mountain",
        "Rainforest",
        "Swamp",
        "Subtropical",
        "MountainWoods",
        "Woodlands",
        "HauntedWoodlands",
        "Unknown",
    ]
    .map(|r| pct(&format!("Regional Frequency.{r}Frequency")));
    let weather =
        ["Sunny", "Cloudy", "Overcast", "Fog", "Rain", "Snow"].map(|w| pct(&format!("Weather Frequency.{w}Frequency")));
    Settings {
        enabled: flag("Enabled"),
        wind_direction_degrees: read("General.WindDirectionDegrees"),
        overall_frequency: pct("General.OverallWindyPeriodFrequency"),
        natural_windstorm_frequency: pct("General.NaturalWindstormFrequency"),
        gust_frequency: pct("General.GustFrequency"),
        gust_strength: pct("General.GustStrength"),
        normal: profile("Normal"),
        windy: profile("Windy Day"),
        gust: profile("Gust"),
        storm: profile("Storm"),
        season: ["Fall", "Spring", "Summer", "Winter"].map(|s| pct(&format!("Season Frequency.{s}Frequency"))),
        region,
        weather,
        presentation: PresentationSettings {
            audio_enabled: flag("Presentation.AudioEnabled"),
            audio_volume: clamp01(read("Presentation.AudioVolume")),
            regular_wind_volume: pct("Presentation.RegularWindVolume"),
            gust_volume: pct("Presentation.GustVolume"),
            ruffle_volume: pct("Presentation.FoliageRuffleVolume"),
            leaves_enabled: flag("Presentation.LeavesEnabled"),
            leaf_amount: clamp_f(read("Presentation.LeafAmount"), 0.0, 3.0),
            ambient_leaf_amount: clamp_f(read("Presentation.AmbientLeafAmount"), 0.0, 3.0),
            snow_flurries_enabled: flag("Presentation.SnowFlurriesEnabled"),
            snow_flurry_amount: clamp_f(read("Presentation.SnowFlurryAmount"), 0.0, 3.0),
        },
    }
}

/// What the host hands a tick.
#[derive(Clone, Copy, Debug)]
pub struct Frame<'a> {
    /// Game seconds this frame.
    pub dt: f64,
    pub outside: bool,
    pub weather: Weather,
    /// Year, month, day.
    pub date: (i64, i64, i64),
    pub minute_of_day: i64,
    pub absolute_day: i64,
    /// DFU's Seasons.
    pub season: i32,
    /// The map's climate index.
    pub climate: i32,
    pub map_pixel: (i64, i64),
    /// The outdoors' wind's unit heading in scene x, z (None: the mod's own daily heading).
    pub heading: Option<[f64; 2]>,
    pub settings: Option<&'a Settings>,
}

/// A gust this frame started (WindEnvironmentEffects.PlayWindEvent's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GustEvent {
    pub peak: f64,
    pub windy: bool,
    pub storm: bool,
}

/// A tick's answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    pub on: bool,
    pub outside: bool,
    /// The shader's (0 indoors).
    pub strength: f64,
    pub gust: f64,
    /// The gust as the presentation reads it (easing to nothing indoors).
    pub current_gust: f64,
    pub profile: Profile,
    pub sway_phase: f64,
    pub shiver_phase: f64,
    pub direction: [f64; 2],
    pub presentation: Presentation,
    pub windy_day: bool,
    pub storm: bool,
    pub events: Vec<GustEvent>,
}

/// The mod's save record (IHasModSaveData).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SaveData {
    pub version: i64,
    pub last_natural_wind_absolute_day: i64,
    pub last_natural_wind_context_key: i64,
}

/// The numbers the console's status reads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Status {
    pub weather: i32,
    pub season: i32,
    pub climate: i32,
    pub absolute_day: i64,
    pub minute_of_day: i64,
    pub season_chance: f64,
    pub geography: f64,
    pub authored: f64,
    pub season_freq: f64,
    pub region_freq: f64,
    pub weather_freq: f64,
    pub cooldown: f64,
    pub chance: f64,
    pub qualifies: bool,
}

/// WindMod, ticked by the host.
#[derive(Clone, Debug)]
pub struct Windfall {
    s: Settings,
    current: Profile,
    wind_time: f64,
    sway_phase: f64,
    shiver_phase: f64,
    context_key: i32,
    plan: Option<Plan>,
    natural_source: Natural,
    presentation: Presentation,
    presentation_known: bool,
    last_natural_day: i64,
    last_natural_context: i32,
    base_direction: f64,
    direction: f64,
    baseline: f64,
    gust: f64,
    next_gust_time: f64,
    gust_start: f64,
    gust_duration: f64,
    gust_peak: f64,
    gust_offset: f64,
    gust_active: bool,
    pair_pending: bool,
    next_is_pair: bool,
    was_outside: bool,
    random: Option<NetRandom>,
    debug_mode: DebugMode,
    events: Vec<GustEvent>,
    status: Status,
    last_heading: Option<[f64; 2]>,
    last_outside: bool,
}

impl Default for Windfall {
    fn default() -> Self {
        Windfall::new(WINDFALL_BUILT_IN)
    }
}

impl Windfall {
    /// createWindfall.
    pub fn new(settings: Settings) -> Self {
        Windfall {
            s: settings,
            current: settings.normal,
            wind_time: 0.0,
            sway_phase: 0.0,
            shiver_phase: 0.0,
            context_key: i32::MIN,
            plan: None,
            natural_source: Natural::None,
            presentation: Presentation::Normal,
            presentation_known: false,
            last_natural_day: -1,
            last_natural_context: i32::MIN,
            base_direction: 0.0,
            direction: 0.0,
            baseline: 0.0,
            gust: 0.0,
            next_gust_time: f64::INFINITY,
            gust_start: 0.0,
            gust_duration: 0.0,
            gust_peak: 0.0,
            gust_offset: 0.0,
            gust_active: false,
            pair_pending: false,
            next_is_pair: false,
            was_outside: false,
            random: None,
            debug_mode: DebugMode::Auto,
            events: Vec::new(),
            status: Status::default(),
            last_heading: None,
            last_outside: false,
        }
    }

    fn random_range(&mut self, lo: f64, hi: f64) -> f64 {
        let d = self.random.get_or_insert_with(|| NetRandom::new(1)).next_double();
        lerp_f(f(lo), f(hi), f(d))
    }
    fn cancel_gust(&mut self) {
        self.gust_active = false;
        self.pair_pending = false;
        self.next_is_pair = false;
        self.gust = 0.0;
        self.gust_offset = 0.0;
    }
    fn schedule_next_gust(&mut self, minimum: f64, paired: bool) {
        let d = scale_automatic_delay(minimum, self.s.gust_frequency);
        if d == f64::INFINITY {
            self.next_gust_time = f64::INFINITY;
            self.next_is_pair = false;
        } else {
            self.next_gust_time = f(self.wind_time + d);
            self.next_is_pair = paired;
        }
    }
    fn initial_event_delay(&mut self) -> f64 {
        match self.presentation {
            Presentation::Storm => 2.0,
            Presentation::Windy => 5.0,
            Presentation::Normal => self.random_range(20.0, 45.0),
        }
    }
    fn next_event_delay(&mut self) -> f64 {
        match self.presentation {
            Presentation::Storm => self.random_range(6.0, 16.0),
            Presentation::Windy => self.random_range(14.0, 35.0),
            Presentation::Normal => self.random_range(45.0, 105.0),
        }
    }
    fn start_gust(&mut self, is_paired: bool) {
        self.next_is_pair = false;
        self.gust_active = true;
        self.gust_start = self.wind_time;
        let storm = self.presentation == Presentation::Storm;
        let windy = self.presentation == Presentation::Windy;
        let normal = !windy && !storm;
        self.gust_duration = if normal {
            self.random_range(3.0, 6.0)
        } else if storm {
            self.random_range(5.0, 10.0)
        } else {
            self.random_range(4.0, 9.0)
        };
        self.gust_peak = if normal {
            self.random_range(0.12, 0.27)
        } else if storm {
            self.random_range(0.72, 1.0)
        } else {
            self.random_range(0.55, 1.0)
        };
        self.gust_offset = if normal {
            self.random_range(-5.0, 5.0)
        } else if storm {
            self.random_range(-20.0, 20.0)
        } else {
            self.random_range(-10.0, 10.0)
        };
        self.pair_pending = !normal && !is_paired && self.random_range(0.0, 1.0) < f(0.15);
        self.events.push(GustEvent { peak: scale_gust(self.gust_peak, self.s.gust_strength), windy, storm });
    }
    fn update_gust(&mut self, outside: bool, raw_dt: f64) {
        if !outside {
            self.gust = move_towards(self.gust, 0.0, f(raw_dt * 0.5));
            return;
        }
        if !self.gust_active && self.wind_time >= self.next_gust_time {
            self.start_gust(self.next_is_pair);
        }
        if !self.gust_active {
            self.gust = 0.0;
            return;
        }
        let smooth01 = |v: f64| {
            let v = clamp01(v);
            f(f(v * v) * f(3.0 - f(2.0 * v)))
        };
        let t = clamp01(f(f(self.wind_time - self.gust_start) / self.gust_duration));
        let env = if t < 0.25 {
            smooth01(f(t / 0.25))
        } else if t >= f(0.45) || t.is_nan() {
            f(1.0 - smooth01(f(f(t - f(0.45)) / f(0.55))))
        } else {
            1.0
        };
        self.gust = scale_gust(f(env * self.gust_peak), self.s.gust_strength);
        if t >= 1.0 {
            self.gust_active = false;
            self.gust = 0.0;
            self.gust_offset = 0.0;
            if self.pair_pending {
                self.pair_pending = false;
                let d = self.random_range(2.0, 6.0);
                self.schedule_next_gust(d, true);
            } else {
                let d = self.next_event_delay();
                self.schedule_next_gust(d, false);
            }
        }
    }
    fn rebuild_daily_context(&mut self, key: i32) {
        self.context_key = key;
        self.random = Some(NetRandom::new(key & 0x7fffffff));
        self.plan = Some(build_natural_plan(key, self.s.natural_windstorm_frequency, 1440));
        self.base_direction =
            f(f(hash_unit(planner_stable_hash(&[key as i64, 747796405])) * 360.0) + self.s.wind_direction_degrees);
        self.direction = self.base_direction;
        self.natural_source = Natural::None;
        self.presentation_known = false;
        self.cancel_gust();
    }
    fn weather_frequency(&self, weather: i32) -> f64 {
        let w = &self.s.weather;
        match weather - 1 {
            0 => w[1],
            1 => w[2],
            2 => w[3],
            3 => w[4],
            5 => w[5],
            4 => 1.0,
            _ => w[0],
        }
    }
    fn resolve_natural_event(&mut self, fr: &Frame, weather: i32, outside: bool) -> Natural {
        let season_chance = season_wind_chance(fr.season);
        let geography = geography_wind_multiplier(fr.climate);
        let authored = {
            let v = f(season_chance * geography);
            if v.is_nan() || v < f(0.35) {
                v
            } else {
                f(0.35)
            }
        };
        let season_freq = usize::try_from(fr.season).ok().and_then(|i| self.s.season.get(i)).copied().unwrap_or(1.0);
        let region_freq = self.s.region[region_slot(fr.climate)];
        let weather_freq = self.weather_frequency(weather);
        let cooldown =
            cooldown_multiplier(fr.absolute_day, self.context_key, self.last_natural_day, self.last_natural_context);
        let chance =
            effective_chance(authored, self.s.overall_frequency, season_freq, region_freq, weather_freq, cooldown);
        let plan = self.plan.expect("the day's plan is built before its event");
        let qualifies = plan.daily_roll < chance;
        let src =
            if qualifies && is_within_window(&plan, fr.minute_of_day) { plan.planned_source } else { Natural::None };
        self.status = Status {
            weather,
            season: fr.season,
            climate: fr.climate,
            absolute_day: fr.absolute_day,
            minute_of_day: fr.minute_of_day,
            season_chance,
            geography,
            authored,
            season_freq,
            region_freq,
            weather_freq,
            cooldown,
            chance,
            qualifies,
        };
        if self.debug_mode != DebugMode::Auto {
            return Natural::None;
        }
        if outside
            && weather != W_THUNDER
            && src != Natural::None
            && (self.last_natural_day != fr.absolute_day || self.last_natural_context != self.context_key)
        {
            self.last_natural_day = fr.absolute_day;
            self.last_natural_context = self.context_key;
        }
        src
    }
    fn resolve_presentation(&self, weather: i32, src: Natural) -> Presentation {
        match self.debug_mode {
            DebugMode::Windy => return Presentation::Windy,
            DebugMode::Storm => return Presentation::Storm,
            DebugMode::Normal => return Presentation::Normal,
            DebugMode::Auto => {}
        }
        if weather == W_THUNDER {
            return Presentation::Storm;
        }
        match src {
            Natural::Windstorm => Presentation::Storm,
            Natural::WindyPeriod => Presentation::Windy,
            Natural::None => Presentation::Normal,
        }
    }

    /// LoadSettings's side: changed settings re-read the day and the presentation.
    pub fn configure(&mut self, next: &Settings) {
        // The JS compares the settings' JSON, where every NaN is null: equal NaNs are no change.
        if *next == self.s || format!("{next:?}") == format!("{:?}", self.s) {
            self.s = *next;
            return;
        }
        self.s = *next;
        self.context_key = i32::MIN;
        self.presentation_known = false;
    }

    fn off(&self, outside: bool) -> Output {
        Output {
            on: false,
            outside,
            strength: 0.0,
            gust: 0.0,
            current_gust: self.gust,
            profile: self.current,
            sway_phase: self.sway_phase,
            shiver_phase: self.shiver_phase,
            direction: [1.0, 0.0],
            presentation: self.presentation,
            windy_day: false,
            storm: false,
            events: Vec::new(),
        }
    }

    /// One frame (WindMod.TryUpdateEnvironmentalState).
    pub fn tick(&mut self, fr: &Frame) -> Output {
        if let Some(s) = fr.settings {
            self.configure(s);
        }
        self.events.clear();
        let dt = max0(f(fr.dt));
        self.wind_time = f(self.wind_time + dt);
        self.last_outside = fr.outside;
        let outside = fr.outside;
        if !self.s.enabled {
            return self.off(outside);
        }
        let weather = windfall_weather(fr.weather);
        let (y, m, d) = fr.date;
        let key = planner_stable_hash(&[
            y,
            m,
            d,
            fr.map_pixel.0.div_euclid(8),
            fr.map_pixel.1.div_euclid(8),
            fr.climate as i64,
        ]);
        if key != self.context_key {
            self.rebuild_daily_context(key);
        }
        self.natural_source = self.resolve_natural_event(fr, weather, outside);
        let state = self.resolve_presentation(weather, self.natural_source);
        if !self.presentation_known || state != self.presentation {
            self.presentation = state;
            self.presentation_known = true;
            self.cancel_gust();
            let d = if outside { self.initial_event_delay() } else { 10.0 };
            self.schedule_next_gust(d, false);
        }
        if outside && !self.was_outside {
            self.cancel_gust();
            let d = self.initial_event_delay();
            self.schedule_next_gust(d, false);
        }
        self.was_outside = outside;
        self.update_gust(outside, f(fr.dt));
        let storm = self.presentation == Presentation::Storm;
        let windy = self.presentation == Presentation::Windy;
        let mut target = if storm {
            self.s.storm
        } else if windy {
            self.s.windy
        } else {
            self.s.normal
        };
        if !storm && weather == W_RAIN {
            target.strength = f(target.strength * f(1.15));
        } else if !storm && weather == W_SNOW {
            target.strength = f(target.strength * f(1.1));
        }
        target.strength = clamp_f(target.strength, 0.0, 1.5);
        if self.gust > 0.0 {
            target = Profile::lerp(&target, &self.s.gust, self.gust);
        }
        self.current = Profile::lerp(&self.current, &target, f(1.0 - f(v8math::exp(f(-dt * 3.0)))));
        self.baseline = self.current.strength;
        let step = |phase: f64, freq: f64| repeat_f(f(phase + f(f(f(dt * freq) * PI_F) * 2.0)), two_pi_f());
        self.sway_phase = step(self.sway_phase, self.current.sway_frequency);
        self.shiver_phase = step(self.shiver_phase, self.current.shiver_frequency);
        let wander =
            f(f(v8math::sin(f(f(self.wind_time * f(0.011)) + f(f(self.context_key as f64) * f(0.0001))))) * 10.0);
        self.direction = f(f(self.base_direction + wander) + f(self.gust_offset * self.gust));
        self.last_heading = fr.heading;
        let dir = match fr.heading {
            Some(h) if h[0] != 0.0 || h[1] != 0.0 => {
                let turn = (self.direction - self.base_direction) * (std::f64::consts::PI / 180.0);
                let (c, sn) = (v8math::cos(turn), v8math::sin(turn));
                let l = hypot(&[h[0], h[1]]);
                [(h[0] * c - h[1] * sn) / l, (h[0] * sn + h[1] * c) / l]
            }
            _ => {
                let a = f(self.direction * f(std::f64::consts::PI / 180.0));
                [f(v8math::cos(a)), f(v8math::sin(a))]
            }
        };
        Output {
            on: true,
            outside,
            strength: if outside { self.baseline } else { 0.0 },
            gust: if outside { self.gust } else { 0.0 },
            current_gust: self.gust,
            profile: self.current,
            sway_phase: self.sway_phase,
            shiver_phase: self.shiver_phase,
            direction: dir,
            presentation: self.presentation,
            windy_day: windy || storm,
            storm,
            events: std::mem::take(&mut self.events),
        }
    }

    /// newSaveData.
    pub fn new_save_data() -> SaveData {
        SaveData { version: 1, last_natural_wind_absolute_day: -1, last_natural_wind_context_key: i32::MIN as i64 }
    }
    /// getSaveData.
    pub fn save_data(&self) -> SaveData {
        SaveData {
            version: 1,
            last_natural_wind_absolute_day: self.last_natural_day,
            last_natural_wind_context_key: self.last_natural_context as i64,
        }
    }
    /// RestoreSaveData: a record that is not version 1, or names a day with no context, is no record.
    pub fn restore_save_data(&mut self, d: Option<&SaveData>) {
        let ok = d.filter(|d| {
            d.version == 1
                && d.last_natural_wind_absolute_day >= -1
                && i32::try_from(d.last_natural_wind_context_key).is_ok()
                && !(d.last_natural_wind_absolute_day >= 0 && d.last_natural_wind_context_key == i32::MIN as i64)
        });
        self.last_natural_day = ok.map_or(-1, |d| d.last_natural_wind_absolute_day);
        self.last_natural_context = ok.map_or(i32::MIN, |d| d.last_natural_wind_context_key as i32);
        self.context_key = i32::MIN;
        self.presentation_known = false;
        self.cancel_gust();
    }
    /// The console's mode.
    pub fn set_debug_mode(&mut self, mode: DebugMode) {
        self.debug_mode = mode;
        self.cancel_gust();
        self.next_gust_time = f64::INFINITY;
        self.presentation_known = false;
    }
    pub fn debug_mode(&self) -> DebugMode {
        self.debug_mode
    }
    /// TriggerDebugGust: a gust now, as the state stands; (peak, duration, normal).
    pub fn trigger_gust(&mut self) -> (f64, f64, bool) {
        self.cancel_gust();
        self.start_gust(false);
        (
            scale_gust(self.gust_peak, self.s.gust_strength),
            self.gust_duration,
            self.presentation == Presentation::Normal,
        )
    }
    /// The gusts the console started since the last frame.
    pub fn take_events(&mut self) -> Vec<GustEvent> {
        std::mem::take(&mut self.events)
    }
    /// GetDebugStatus, line for line.
    pub fn status_text(&self) -> String {
        let st = &self.status;
        let s = &self.s;
        let since = if self.last_natural_day < 0 {
            "none".to_string()
        } else {
            (st.absolute_day - self.last_natural_day).to_string()
        };
        let next_in = if self.next_gust_time == f64::INFINITY {
            f64::INFINITY
        } else {
            (self.next_gust_time - self.wind_time).max(0.0)
        };
        let next = if next_in == f64::INFINITY { "disabled".to_string() } else { format!("{}s", to_fixed(next_in, 1)) };
        let p = self.plan.unwrap_or(Plan {
            context_key: 0,
            daily_roll: 0.0,
            escalation_roll: 0.0,
            planned_source: Natural::None,
            start_minute: 0,
            end_minute: 0,
        });
        let pct = |v: f64, d: usize| format!("{} %", to_fixed(v * 100.0, d));
        let named = |names: &[&str], i: i64| names.get(i as usize).map_or(i.to_string(), |s| s.to_string());
        const MODES: [&str; 4] = ["auto", "normal", "windy", "storm"];
        const NATURALS: [&str; 3] = ["None", "WindyPeriod", "NaturalWindstorm"];
        const PRESENT: [&str; 3] = ["Normal", "Windy", "Storm"];
        const WEATHERS: [&str; 7] = ["Sunny", "Cloudy", "Overcast", "Fog", "Rain", "Thunder", "Snow"];
        const SEASONS: [&str; 4] = ["Fall", "Spring", "Summer", "Winter"];
        const CLIMATES: [&str; 10] = [
            "Ocean",
            "Desert",
            "Desert2",
            "Mountain",
            "Rainforest",
            "Swamp",
            "Subtropical",
            "MountainWoods",
            "Woodlands",
            "HauntedWoodlands",
        ];
        let climate = if (223..=232).contains(&st.climate) {
            CLIMATES[(st.climate - 223) as usize].to_string()
        } else {
            st.climate.to_string()
        };
        [
            format!(
                "override={} weather={} season={} geography={climate}",
                MODES[self.debug_mode as usize],
                named(&WEATHERS, st.weather as i64),
                named(&SEASONS, st.season as i64)
            ),
            format!(
                "context={} absoluteDay={} minute={} authoredSeason={} geographyMultiplier={} authoredChance={}",
                self.context_key,
                st.absolute_day,
                st.minute_of_day,
                pct(st.season_chance, 1),
                to_fixed(st.geography, 2),
                pct(st.authored, 1)
            ),
            format!(
                "frequency overall={} season={} region={} weather={} cooldown={}",
                pct(s.overall_frequency, 0),
                pct(st.season_freq, 0),
                pct(st.region_freq, 0),
                pct(st.weather_freq, 0),
                to_fixed(st.cooldown, 2)
            ),
            format!(
                "effectiveChance={} dailyRoll={} qualifies={}",
                pct(st.chance, 1),
                to_fixed(p.daily_roll, 4),
                if st.qualifies { "True" } else { "False" }
            ),
            format!(
                "planned={} window={}-{} escalationRoll={} currentNatural={} presentation={}",
                NATURALS[p.planned_source as usize],
                minute_text(p.start_minute),
                minute_text(p.end_minute),
                to_fixed(p.escalation_roll, 4),
                NATURALS[self.natural_source as usize],
                PRESENT[self.presentation as usize]
            ),
            format!(
                "lastNaturalDay={} lastNaturalContext={} daysSince={since}",
                self.last_natural_day, self.last_natural_context
            ),
            format!(
                "baseline={} gust={} gustFrequency={} gustStrength={} direction={} nextGust={next}",
                to_fixed(self.baseline, 2),
                to_fixed(self.gust, 2),
                pct(s.gust_frequency, 0),
                pct(s.gust_strength, 0),
                dfo_mw::jsmath::js_round(self.direction),
            ),
        ]
        .join("\n")
    }

    /// The state the conformance trace reads: (wind time, presentation, gust, direction, next gust time, last natural
    /// day, last natural context, natural source, baseline, context key).
    #[allow(clippy::type_complexity)]
    pub fn peek(&self) -> (f64, Presentation, f64, f64, f64, i64, i32, Natural, f64, i32) {
        (
            self.wind_time,
            self.presentation,
            self.gust,
            self.direction,
            self.next_gust_time,
            self.last_natural_day,
            self.last_natural_context,
            self.natural_source,
            self.baseline,
            self.context_key,
        )
    }
}

fn minute_text(m: i64) -> String {
    let m = m.clamp(0, 1440);
    if m == 1440 {
        "24:00".into()
    } else {
        format!("{:02}:{:02}", m / 60, m % 60)
    }
}

/// Number.prototype.toFixed: the nearest decimal, a tie taking the larger magnitude (Rust's own rounds a tie to
/// even).
fn to_fixed(x: f64, d: usize) -> String {
    if !x.is_finite() {
        return if x.is_nan() {
            "NaN".into()
        } else if x > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    let exact = format!("{:.1100}", x.abs());
    let (int, frac) = exact.split_once('.').unwrap();
    let mut digits: Vec<u8> = int.bytes().chain(frac.bytes().take(d)).map(|b| b - b'0').collect();
    let rest = &frac[d..];
    let up = rest.as_bytes().first().is_some_and(|&b| b >= b'5');
    if up {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, 1);
                break;
            }
            i -= 1;
            if digits[i] == 9 {
                digits[i] = 0;
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    let n_int = digits.len() - d;
    let mut s: String = digits[..n_int].iter().map(|&b| (b + b'0') as char).collect();
    if d > 0 {
        s.push('.');
        s.extend(digits[n_int..].iter().map(|&b| (b + b'0') as char));
    }
    if x < 0.0 {
        s.insert(0, '-');
    }
    s
}
