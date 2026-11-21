//! The weather a climate rolls by season (src/systems/weather/weatherTable.js, DFU's WeatherTable). The weather the
//! world shows is the server's; this is the table a client rolls offline and the forecast reads.

use crate::clock::Season;
use crate::js::JsMath;
use crate::travel::climate;

/// The weathers, by their enum numbers.
pub const WEATHER_TYPES: [&str; 9] =
    ["sunny", "cloudy", "overcast", "fog", "rain", "thunder", "snow", "sandstorm", "ashfall"];
pub const SUNNY: usize = 0;

/// The table's columns, in DFU's order: sunny, cloudy, overcast, fog, rain, snow, thunder.
const COMPILED_TYPES: [usize; 7] = [0, 1, 2, 3, 4, 6, 5];

/// A climate's chances, one row a season (Fall, Spring, Summer, Winter), in percent.
pub type WeatherRows = [[u8; 7]; 4];
const DESERT: WeatherRows =
    [[80, 15, 0, 0, 3, 0, 2], [75, 15, 0, 0, 5, 0, 5], [85, 15, 0, 0, 0, 0, 0], [75, 15, 0, 3, 5, 0, 2]];
const MOUNTAINS: WeatherRows =
    [[30, 18, 20, 2, 20, 0, 10], [30, 23, 15, 2, 20, 0, 10], [45, 25, 15, 0, 10, 0, 5], [18, 20, 25, 2, 0, 35, 0]];
const JUNGLE: WeatherRows =
    [[20, 20, 20, 0, 25, 0, 15], [20, 15, 10, 3, 37, 0, 15], [35, 20, 10, 0, 25, 0, 10], [15, 20, 25, 3, 25, 0, 12]];
const SWAMP: WeatherRows =
    [[15, 15, 15, 20, 20, 0, 15], [10, 10, 20, 20, 25, 0, 15], [25, 15, 15, 15, 20, 0, 10], [15, 20, 25, 25, 0, 15, 0]];
const SUBTROPICAL: WeatherRows =
    [[25, 20, 15, 0, 25, 0, 15], [30, 15, 10, 3, 27, 0, 15], [40, 15, 10, 0, 20, 0, 15], [20, 20, 20, 5, 25, 0, 10]];
const WOODLANDS: WeatherRows =
    [[25, 15, 20, 10, 20, 0, 10], [35, 15, 10, 5, 25, 0, 10], [60, 20, 5, 0, 10, 0, 5], [25, 15, 20, 5, 10, 25, 0]];

/// A climate's table, or none for a climate it does not know (which is sunny).
pub fn weather_table_for(c: i64) -> Option<&'static WeatherRows> {
    match c {
        climate::DESERT | climate::DESERT2 => Some(&DESERT),
        climate::MOUNTAIN | climate::MOUNTAIN_WOODS => Some(&MOUNTAINS),
        climate::RAINFOREST => Some(&JUNGLE),
        climate::OCEAN | climate::SWAMP => Some(&SWAMP),
        climate::SUBTROPICAL => Some(&SUBTROPICAL),
        climate::WOODLANDS | climate::HAUNTED_WOODLANDS => Some(&WOODLANDS),
        _ => None,
    }
}

/// The season by its number (src/systems/gameDate.js SEASONS), if it is one.
pub fn season_of(n: i64) -> Option<Season> {
    match n {
        0 => Some(Season::Fall),
        1 => Some(Season::Spring),
        2 => Some(Season::Summer),
        3 => Some(Season::Winter),
        _ => None,
    }
}

/// The weather (an index into `WEATHER_TYPES`) a roll in 0..1 picks for a climate and season.
pub fn roll_weather(c: i64, season: Option<Season>, roll01: f64) -> usize {
    let (Some(table), Some(season)) = (weather_table_for(c), season) else { return SUNNY };
    let mut rand = roll01 * 100.0;
    for (i, &p) in table[season as usize].iter().enumerate() {
        rand -= f64::from(p);
        if rand <= 0.0 {
            return COMPILED_TYPES[i];
        }
    }
    SUNNY
}

// ---- the zones' weather (src/systems/weather/weatherSim.js): the day's roll and the hourly turns ----

/// mulberry32 (src/systems/wind/wind.js `seededRng`): the same draws as the JS for the same seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeededRng(u32);
impl SeededRng {
    /// A generator from a seed already folded to 32 bits.
    pub fn new(seed: u32) -> Self {
        SeededRng(seed)
    }
    /// The next draw in 0..1.
    pub fn next_f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// The six zones' climates, in the roll's order.
pub const ZONE_CLIMATES: [i64; 6] =
    [climate::DESERT, climate::MOUNTAIN, climate::RAINFOREST, climate::SWAMP, climate::SUBTROPICAL, climate::WOODLANDS];
const SHARED_WEATHER_SEED: i32 = 0x5745_4154;
const EVOLVE_SEED: i32 = 0x5EED;
/// A zone's chance an hour to turn, on top of the day's roll.
pub const EVOLVE_CHANCE_PER_HOUR: f64 = 0.12;

/// The zone a climate's weather is kept under (none for a climate outside the table).
pub fn zone_of(c: i64) -> Option<usize> {
    usize::try_from(c - climate::OCEAN).ok().and_then(|i| crate::travel::CLIMATE_INDICES.get(i)).map(|&z| z as usize)
}

/// The shared clock's generator for a day (and a salt): every client rolls the same sky.
pub fn day_rolls(now_minutes: f64, salt: f64) -> SeededRng {
    let day = (now_minutes / 1440.0).floor();
    SeededRng::new((crate::js::to_int32(day * 31.0 + salt) ^ SHARED_WEATHER_SEED) as u32)
}

/// Each zone's weather for a season, drawn in the zones' order.
pub fn roll_zone_weathers(season: Option<Season>, mut roll: impl FnMut() -> f64) -> [usize; 6] {
    // A climate or season with no row draws nothing, as the JS's table.
    ZONE_CLIMATES.map(|c| match (weather_table_for(c), season) {
        (Some(_), Some(_)) => roll_weather(c, season, roll()),
        _ => SUNNY,
    })
}

/// The day's zone weathers under the shared clock (`season`: the sky's season at `now_minutes`).
pub fn day_zone_weathers(now_minutes: f64, season: Option<Season>) -> [usize; 6] {
    let mut r = day_rolls(now_minutes, 0.0);
    roll_zone_weathers(season, || r.next_f64())
}

/// The hours past `last_hour` up to the hour of `now_minutes` (at most a day of them) turn the zones' skies. Answers
/// each change as (zone, the minute of its hour).
pub fn evolve_zone_weathers(
    weathers: &mut [usize; 6],
    last_hour: f64,
    now_minutes: f64,
    season: Option<Season>,
) -> Vec<(usize, f64)> {
    let hour = (now_minutes / 60.0).floor();
    let mut changes = Vec::new();
    if hour <= last_hour {
        return changes;
    }
    let mut h = (last_hour + 1.0).js_max(hour - 23.0);
    while h <= hour {
        for (zone, w) in weathers.iter_mut().enumerate() {
            let mut r = SeededRng::new((crate::js::to_int32(h * 6.0 + zone as f64) ^ EVOLVE_SEED) as u32);
            if r.next_f64() >= EVOLVE_CHANCE_PER_HOUR {
                continue;
            }
            let next = roll_weather(ZONE_CLIMATES[zone], season, r.next_f64());
            if next != *w {
                *w = next;
                changes.push((zone, h * 60.0));
            }
        }
        h += 1.0;
    }
    changes
}

/// The hour the shared clock's evolution replays from after a day's roll: the hour before the day's first.
pub fn shared_evolve_anchor(now_minutes: f64) -> f64 {
    (now_minutes / 1440.0).floor() * 24.0 - 1.0
}
