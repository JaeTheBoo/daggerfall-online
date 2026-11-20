//! The weather's look (src/world/weather.js, src/systems/ambientEffects.js, src/scenes/shared.js outdoorFogColor): the fog a
//! word wears, the sun's scale under it, what falls, which ambience plays. The word itself is the server's (the
//! weather field is a rule); this only shows it.

use dfo_render::precip::PrecipMode;

/// WEATHER_TYPES: DFU's seven words, then the port's sandstorm and ashfall.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weather {
    #[default]
    Sunny,
    Cloudy,
    Overcast,
    Fog,
    Rain,
    Thunder,
    Snow,
    Sandstorm,
    Ashfall,
}

impl Weather {
    pub const ALL: [Weather; 9] = [
        Weather::Sunny,
        Weather::Cloudy,
        Weather::Overcast,
        Weather::Fog,
        Weather::Rain,
        Weather::Thunder,
        Weather::Snow,
        Weather::Sandstorm,
        Weather::Ashfall,
    ];

    /// The JS's word for it.
    pub fn word(self) -> &'static str {
        match self {
            Weather::Sunny => "sunny",
            Weather::Cloudy => "cloudy",
            Weather::Overcast => "overcast",
            Weather::Fog => "fog",
            Weather::Rain => "rain",
            Weather::Thunder => "thunder",
            Weather::Snow => "snow",
            Weather::Sandstorm => "sandstorm",
            Weather::Ashfall => "ashfall",
        }
    }

    pub fn from_word(w: &str) -> Option<Weather> {
        Weather::ALL.into_iter().find(|x| x.word() == w)
    }
}

/// One of WeatherManager's fog settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FogMode {
    Linear { start: f64, end: f64 },
    Exp { density: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogSetting {
    pub mode: FogMode,
    /// The sky stays clear of it (a linear haze, the rain's and the snow's fog).
    pub exclude_sky: bool,
}

const fn linear(end: f64) -> FogSetting {
    FogSetting { mode: FogMode::Linear { start: 0.0, end }, exclude_sky: true }
}
const fn exp(density: f64, exclude_sky: bool) -> FogSetting {
    FogSetting { mode: FogMode::Exp { density }, exclude_sky }
}

pub const FOG_SUNNY: FogSetting = linear(2400.0);
pub const FOG_OVERCAST: FogSetting = linear(2400.0);
pub const FOG_RAINY: FogSetting = exp(0.003, true);
pub const FOG_SNOWY: FogSetting = exp(0.005, true);
pub const FOG_HEAVY: FogSetting = exp(0.05, false);
pub const FOG_INTERIOR: FogSetting = exp(0.001, false);
pub const FOG_DUNGEON: FogSetting = exp(0.005, false);
pub const FOG_SANDSTORM: FogSetting = exp(0.09, false);
pub const FOG_ASHFALL: FogSetting = exp(0.006, true);

/// scaleFogForDistance: the linear haze reaches out with the streamed horizon (Land View Distance past 3); the
/// exponential rows are weather and stay.
pub fn scale_fog_for_distance(f: FogSetting, terrain_distance: f64) -> FogSetting {
    match f.mode {
        FogMode::Linear { start, end } if terrain_distance > 3.0 => {
            FogSetting { mode: FogMode::Linear { start, end: end * (terrain_distance / 3.0) }, ..f }
        }
        _ => f,
    }
}

/// SetWeather's fog choice.
pub fn fog_for_weather(w: Weather) -> FogSetting {
    match w {
        Weather::Overcast => FOG_OVERCAST,
        Weather::Fog => FOG_HEAVY,
        Weather::Rain | Weather::Thunder => FOG_RAINY,
        Weather::Snow => FOG_SNOWY,
        Weather::Sandstorm => FOG_SANDSTORM,
        Weather::Ashfall => FOG_ASHFALL,
        Weather::Sunny | Weather::Cloudy => FOG_SUNNY,
    }
}

/// SetSunlightScale: winter first, the weather over it.
pub fn weather_sunlight_scale(w: Weather, winter: bool) -> f64 {
    match w {
        Weather::Rain | Weather::Snow => 0.45,
        Weather::Thunder => 0.25,
        Weather::Overcast | Weather::Fog => 0.65,
        Weather::Sandstorm => 0.35,
        Weather::Ashfall => 0.4,
        Weather::Sunny | Weather::Cloudy if winter => 0.65,
        Weather::Sunny | Weather::Cloudy => 1.0,
    }
}

/// WeatherManager's four public flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WeatherFlags {
    pub raining: bool,
    pub storming: bool,
    pub snowing: bool,
    pub overcast: bool,
}

pub fn weather_flags(w: Weather) -> WeatherFlags {
    use Weather::*;
    WeatherFlags {
        raining: matches!(w, Rain | Thunder),
        storming: w == Thunder,
        snowing: w == Snow,
        overcast: !matches!(w, Sunny | Cloudy),
    }
}

/// What falls (precipitationForWeather). The renderer's classic lane draws rain and snow; a storm shares the rain's
/// look; the sand and the ash are the enhanced lane's dry falls, which dfo-render does not draw yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fall {
    Rain,
    Storm,
    Snow,
    Sand,
    Ash,
}

impl Fall {
    /// The classic particle pass that draws it, if any.
    pub fn precip(self) -> Option<PrecipMode> {
        match self {
            Fall::Rain | Fall::Storm => Some(PrecipMode::Rain),
            Fall::Snow => Some(PrecipMode::Snow),
            Fall::Sand | Fall::Ash => None,
        }
    }
}

pub fn fall_for_weather(w: Weather) -> Option<Fall> {
    match w {
        Weather::Rain => Some(Fall::Rain),
        Weather::Thunder => Some(Fall::Storm),
        Weather::Snow => Some(Fall::Snow),
        Weather::Sandstorm => Some(Fall::Sand),
        Weather::Ashfall => Some(Fall::Ash),
        _ => None,
    }
}

/// The exterior ambience's preset (WeatherManager.SetAmbientEffects): dfo-audio's loop and one-shots pick by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ambience {
    Rain,
    Storm,
    ClearNight,
    SunnyDay,
}

pub fn ambience_for_exterior(w: Weather, night: bool) -> Ambience {
    match w {
        Weather::Rain => Ambience::Rain,
        Weather::Thunder => Ambience::Storm,
        _ if night => Ambience::ClearNight,
        _ => Ambience::SunnyDay,
    }
}

/// How clear the air is at `distance`: 1 clear, 0 fully fogged (Unity's linear and exponential laws).
pub fn fog_factor(f: FogSetting, distance: f64) -> f64 {
    match f.mode {
        FogMode::Linear { start, end } if end <= start => 1.0,
        FogMode::Linear { start, end } => ((end - distance) / (end - start)).clamp(0.0, 1.0),
        FogMode::Exp { density } => (-density * distance).exp(),
    }
}

pub const RAINY_FOG_DENSITY: f64 = 0.003;
pub const GRAY_FOG_COLOR: [f64; 3] = [0.5; 3];
pub const GRAY_FOG_FULL_DENSITY: f64 = 0.005;

/// SetSkyFogColor: the sky's clear colour, eased to grey from the rain's density to the snow's.
pub fn outdoor_fog_color(f: FogSetting, sky_clear: [f64; 3]) -> [f64; 3] {
    let density = match f.mode {
        FogMode::Exp { density } if density > RAINY_FOG_DENSITY => density,
        _ => return sky_clear,
    };
    let t = ((density - RAINY_FOG_DENSITY) / (GRAY_FOG_FULL_DENSITY - RAINY_FOG_DENSITY)).min(1.0);
    if t >= 1.0 {
        return GRAY_FOG_COLOR;
    }
    let k = t * t * (3.0 - 2.0 * t);
    std::array::from_fn(|c| sky_clear[c] + (GRAY_FOG_COLOR[c] - sky_clear[c]) * k)
}
