//! The felt temperature's breakdown (`src/systems/survival/temperature.js` `temperatureBreakdown`, `hourBand` and
//! the names it says), the rows the pack's temperature card (`src/ui/temperatureCard.js` packTemperature) shows
//! under its reading. The reading, its words and the felt temperature are dfo-rulesc's and dfo-travel's; the card's
//! lines are dfo-ui-cards'. English only: the month's name is DFU's English list.

use dfo_rulesc::systems::survival::status::signed_degrees;
use dfo_travel::felt::Felt;
use dfo_travel::survival::{natural_parts, WarmthAt};

/// One row of the breakdown: what adds to the felt temperature, and a note ("+16° dry", "hot metal").
#[derive(Clone, Debug, PartialEq)]
pub struct BreakdownRow {
    pub key: &'static str,
    pub label: String,
    pub value: f64,
    pub note: Option<String>,
}

/// The surroundings the reading was taken in, as the breakdown reads them.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct BreakdownEnv {
    pub climate: i64,
    /// `env.month ?? 0`.
    pub month: f64,
    pub hour: Option<f64>,
    pub weather: String,
    pub inside_building: bool,
    pub inside_dungeon: bool,
    /// A castle's halls, not underground.
    pub castle: bool,
}

/// `CLIMATE_NAMES`: the climates as the breakdown names them.
pub fn climate_name(climate: i64) -> Option<&'static str> {
    Some(match climate {
        223 => "Sea",
        224 => "Desert",
        225 => "Deep desert",
        226 => "Mountains",
        227 => "Rainforest",
        228 => "Swamp",
        229 => "Subtropics",
        230 => "Mountain woods",
        231 => "Woodlands",
        232 => "Haunted woods",
        _ => return None,
    })
}

/// `WEATHER_NAMES`.
pub fn weather_name(w: &str) -> Option<&'static str> {
    Some(match w {
        "sunny" => "Clear sky",
        "cloudy" => "Cloudy",
        "overcast" => "Overcast",
        "fog" => "Fog",
        "rain" => "Rain",
        "thunder" => "Thunderstorm",
        "snow" => "Snow",
        "sandstorm" => "Sandstorm",
        "ashfall" => "Ashfall",
        _ => return None,
    })
}

/// src/systems/gameDate.js `monthNames()` (English).
pub const MONTH_NAMES: [&str; 12] = [
    "Morning Star",
    "Sun's Dawn",
    "First Seed",
    "Rain's Hand",
    "Second Seed",
    "Midyear",
    "Sun's Height",
    "Last Seed",
    "Hearthfire",
    "Frostfall",
    "Sun's Dusk",
    "Evening Star",
];

/// `hourBand(hour)`: 'day' 8-15, 'evening' 16-19, 'dawn' 4-7, else 'night' (a hour that is not a number too).
pub fn hour_band(hour: Option<f64>) -> &'static str {
    let h = ((hour.unwrap_or(12.0).floor() % 24.0) + 24.0) % 24.0;
    if (8.0..=15.0).contains(&h) {
        "day"
    } else if (16.0..=19.0).contains(&h) {
        "evening"
    } else if (4.0..=7.0).contains(&h) {
        "dawn"
    } else {
        "night"
    }
}

/// `HOUR_NAMES`.
pub fn hour_name(band: &str) -> &'static str {
    match band {
        "day" => "Daytime",
        "evening" => "Evening",
        "dawn" => "Dawn",
        _ => "Night",
    }
}

/// `temperatureBreakdown(env, temp)`: the climate always, then every part that moved the felt temperature. Empty with
/// no reading.
pub fn temperature_breakdown(env: &BreakdownEnv, temp: Option<&Felt>) -> Vec<BreakdownRow> {
    let Some(t) = temp else { return vec![] };
    let p = natural_parts(&WarmthAt {
        climate: env.climate,
        month: env.month,
        hour: env.hour,
        weather: env.weather.clone(),
        inside_building: env.inside_building,
        inside_dungeon: env.inside_dungeon,
    });
    let mut out = vec![BreakdownRow {
        key: "climate",
        label: climate_name(env.climate).unwrap_or("The land").into(),
        value: p.climate,
        note: None,
    }];
    let mut add = |key: &'static str, label: &str, value: f64, note: Option<String>| {
        // `if (value)`: nought and NaN say nothing
        if value != 0.0 && !value.is_nan() {
            out.push(BreakdownRow { key, label: label.into(), value, note });
        }
    };
    let m = ((env.month % 12.0) + 12.0) % 12.0;
    let month = if m.fract() == 0.0 && m >= 0.0 { MONTH_NAMES.get(m as usize).copied() } else { None };
    add("season", month.unwrap_or("The season"), p.season, None);
    add("hour", hour_name(hour_band(env.hour)), p.hour, None);
    add("weather", weather_name(&env.weather).unwrap_or("The weather"), p.weather, None);
    add("roof", "Shelter", p.roof, None);
    add("ground", if env.castle { "Castle walls" } else { "Underground" }, t.dungeon, None);
    add("resist", "Resistances", t.world_resist, None);
    add("race", "Your race", t.race, None);
    let dry = (t.clothes_dry > t.clothes && t.wet > 0.0).then(|| format!("{} dry", signed_degrees(t.clothes_dry)));
    add("clothes", "Clothing", t.clothes, dry);
    let metal = if t.metal > 0.0 {
        Some("hot metal".to_string())
    } else if t.metal < 0.0 {
        Some("cold metal".to_string())
    } else {
        None
    };
    add("armour", "Armour", t.armour, metal);
    add("fire", "A fire", t.fire, None);
    add("wet", "Wet through", -t.water, None);
    add("skin", "Heat loss", t.naked, None);
    add("drink", "Water to hand", t.water_cools, None);
    add("garment", "Enchanted garment", t.degrees, None);
    out
}
