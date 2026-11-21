//! `src/systems/ambientText.js`: Ambient Text (Regnier's mod): every so often, by real time and a percentage roll, a
//! line of the author's prose for where and when the player is - the key built from the dungeon's kind, or the
//! place's kind with the climate, the time of day or the weather.

use serde_json::{Map, Value};

/// The mod's settings section.
pub const AMBIENT_TEXT_SECTION: &str = "AmbientText";
/// The mod's vendor id.
pub const AMBIENT_TEXT_VENDOR: &str = "ambient-text";

/// The author's lines by key (`vendor/ambient-text/ambientTexts.json`), parsed once.
pub fn bundled_texts() -> &'static Map<String, Value> {
    static T: std::sync::OnceLock<Map<String, Value>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../vendor/ambient-text/ambientTexts.json")).unwrap_or_default()
    })
}

/// The mod's settings as read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmbientSettings {
    pub text_chance: f64,
    pub std_interval: f64,
    pub post_text_interval: f64,
    pub text_display_time: f64,
}

/// `readAmbientTextSettings(get)`.
pub fn read_ambient_text_settings(get: impl Fn(&str) -> Option<Value>) -> AmbientSettings {
    let int = |k: &str| f64::from(crate::js::to_int32(crate::js::to_number(get(k).as_ref())));
    let num = |k: &str| crate::js::to_number(get(k).as_ref());
    AmbientSettings {
        text_chance: int("textChance"),
        std_interval: num("interval"),
        post_text_interval: num("postTextInterval"),
        text_display_time: int("textDisplayTime"),
    }
}

/// `weatherKey(weatherFlags(weather))`.
pub fn weather_key_for_weather(weather: &str) -> &'static str {
    match weather {
        "rain" | "thunder" => "Rainy",
        "snow" => "Snowy",
        "overcast" | "fog" | "sandstorm" | "ashfall" => "Cloudy",
        _ => "Clear",
    }
}

/// `CLIMATE_KEYS`: climates 224..232.
pub const CLIMATE_KEYS: [&str; 9] =
    ["Desert", "Desert", "Mountains", "Swamp", "Swamp", "Desert", "Woods", "Woods", "Woods"];

/// `climateKey(climateIndex)`: Ocean past the table.
pub fn climate_key(climate_index: f64) -> &'static str {
    let i = i64::from(crate::js::to_int32(climate_index)) - 224;
    usize::try_from(i).ok().and_then(|i| CLIMATE_KEYS.get(i)).copied().unwrap_or("Ocean")
}

/// `src/formats/mapsFile.js` LOCATION_TYPES, by value.
pub const LOCATION_TYPES: [(&str, f64); 16] = [
    ("TownCity", 0.),
    ("TownHamlet", 1.),
    ("TownVillage", 2.),
    ("HomeFarms", 3.),
    ("DungeonLabyrinth", 4.),
    ("ReligionTemple", 5.),
    ("Tavern", 6.),
    ("DungeonKeep", 7.),
    ("HomeWealthy", 8.),
    ("ReligionCult", 9.),
    ("DungeonRuin", 10.),
    ("HomePoor", 11.),
    ("Graveyard", 12.),
    ("Coven", 13.),
    ("HomeYourShips", 14.),
    ("None", 65535.),
];
/// `src/formats/mapsFile.js` DUNGEON_TYPES, by value.
pub const DUNGEON_TYPES: [(&str, f64); 20] = [
    ("Crypt", 0.),
    ("OrcStronghold", 1.),
    ("HumanStronghold", 2.),
    ("Prison", 3.),
    ("DesecratedTemple", 4.),
    ("Mine", 5.),
    ("NaturalCave", 6.),
    ("Coven", 7.),
    ("VampireHaunt", 8.),
    ("Laboratory", 9.),
    ("HarpyNest", 10.),
    ("RuinedCastle", 11.),
    ("SpiderNest", 12.),
    ("GiantStronghold", 13.),
    ("DragonsDen", 14.),
    ("BarbarianStronghold", 15.),
    ("VolcanicCaves", 16.),
    ("ScorpionNest", 17.),
    ("Cemetery", 18.),
    ("NoDungeon", 255.),
];

fn enum_name(table: &[(&str, f64)], v: f64) -> String {
    table.iter().find(|(_, x)| *x == v).map_or_else(|| crate::js::num_str(v), |(n, _)| n.to_string())
}

/// Where and when the player is.
#[derive(Debug, Clone, PartialEq)]
pub struct Where {
    pub inside_dungeon: bool,
    pub dungeon_type: f64,
    pub in_location_rect: bool,
    pub location_type: f64,
    pub is_day: bool,
    pub climate_index: f64,
    pub weather: String,
}

impl Default for Where {
    fn default() -> Self {
        Self {
            inside_dungeon: false,
            dungeon_type: 255.0,
            in_location_rect: false,
            location_type: 65535.0,
            is_day: true,
            climate_index: 223.0,
            weather: "sunny".into(),
        }
    }
}

/// `ambientTextKey({ ...where, index, tail })`: tail 0 the climate, 1 the time of day, 2 the time and the weather.
pub fn ambient_text_key(w: &Where, index: f64, tail: f64) -> String {
    let i = crate::js::num_str(index);
    if w.inside_dungeon {
        return format!("{}{i}", enum_name(&DUNGEON_TYPES, w.dungeon_type));
    }
    let loc = enum_name(&LOCATION_TYPES, if w.in_location_rect { w.location_type } else { 65535.0 });
    let time = if w.is_day { "Day" } else { "Night" };
    if tail == 0.0 {
        format!("{loc}{}{i}", climate_key(w.climate_index))
    } else if tail == 1.0 {
        format!("{loc}{time}{i}")
    } else {
        format!("{loc}{time}{}{i}", weather_key_for_weather(&w.weather))
    }
}

/// `createAmbientText(...)`'s clock.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AmbientText {
    pub last_tick_time: f64,
    pub tick_time_interval: f64,
    pub last_index: f64,
    pub started: bool,
}

/// What the host tells the clock each frame.
pub struct AmbientHost<'a> {
    pub ready: bool,
    pub paused: bool,
    pub enabled: bool,
    pub inside_building: bool,
    pub settings: AmbientSettings,
    pub at: &'a Where,
    pub texts: &'a Map<String, Value>,
}

impl AmbientText {
    pub fn new() -> Self {
        Self { last_index: -1.0, ..Self::default() }
    }
    /// `start(unscaledTime)`.
    pub fn start(&mut self, now: f64, s: &AmbientSettings) {
        self.last_tick_time = now;
        self.tick_time_interval = s.std_interval;
        self.started = true;
    }
    /// `selectAmbientText()`: a line for a fresh index, or None where the key has none.
    pub fn select(&mut self, at: &Where, texts: &Map<String, Value>, rolls: &mut dyn FnMut() -> f64) -> Option<String> {
        let mut index;
        loop {
            index = (rolls() * 10.0).floor();
            if index != self.last_index {
                break;
            }
        }
        let tail = if at.inside_dungeon { 0.0 } else { (rolls() * 3.0).floor() };
        let key = ambient_text_key(at, index, tail);
        let text = texts.get(&key)?;
        self.last_index = index;
        Some(crate::js::js_string(text))
    }
    /// `update(unscaledTime)`: the line said (with how long to show it), if any.
    pub fn update(&mut self, now: f64, host: &AmbientHost, rolls: &mut dyn FnMut() -> f64) -> Option<(String, f64)> {
        if !host.ready || host.paused {
            return None;
        }
        if !self.started {
            self.start(now, &host.settings);
            return None;
        }
        if !host.enabled || host.inside_building || !(now > self.last_tick_time + self.tick_time_interval) {
            return None;
        }
        let s = host.settings;
        self.last_tick_time = now;
        self.tick_time_interval = s.std_interval;
        if !((rolls() * 100.0).floor() < s.text_chance) {
            return None;
        }
        let text = self.select(host.at, host.texts, rolls)?;
        if crate::js::trim(&text).is_empty() {
            return None;
        }
        self.tick_time_interval = s.post_text_interval;
        Some((text, s.text_display_time))
    }
}
