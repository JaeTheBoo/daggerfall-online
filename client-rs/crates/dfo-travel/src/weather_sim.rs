//! The weather simulation's state beyond the zones' rolls (src/systems/weather/weatherSim.js): the one sky the player
//! wears - the day's zone slot drained on the exterior frame, a respawn's roll, the weather field's and the world
//! weather map's word at the player, the ground's law (no rain over snow), the air's phase law, the jumps and crossings
//! the hosts read, and the weather the ear hears. The lanes (enhanced skin, prefs, page doors) come in as switches.

// `!(a > b)` keeps the JS answer for NaN; signatures mirror the JS.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::too_many_arguments, clippy::large_enum_variant)]

use crate::air::{snow_share_of, Air, Fall};
use crate::clock::{date_from_classic_minutes, season_value, sky_of_event, Season, SkyLaw};
use crate::travel::climate;
use crate::v8math::{hypot, max, min};
use crate::weather::{
    day_rolls, evolve_zone_weathers, roll_weather, weather_table_for, zone_of, WEATHER_TYPES, ZONE_CLIMATES,
};
use crate::weather_field::{field_at, pixel_of_field, px_i, FieldCell, FIELD_RANGE_M};
use crate::weather_map::{
    approach_at, sky_cells, word_name, worn_among, GroundLaw, SkyCell, Standing, WeatherMap, Worn,
};

pub const STALE_DRAIN_MINUTES: f64 = 30.0;
pub const MAP_JUMP_M: f64 = 2000.0;
const MAP_REFIND_M: f64 = 250.0;
pub const PHASE_INTENSITY: f64 = 0.6;
const SUNNY: usize = 0;
const RAIN: usize = 4;
const THUNDER: usize = 5;
const SNOW: usize = 6;

/// A word's number in WEATHER_TYPES (sunny for none).
pub fn enum_of(name: &str) -> usize {
    WEATHER_TYPES.iter().position(|&w| w == name).unwrap_or(SUNNY)
}
fn is_wet(name: &str) -> bool {
    matches!(name, "rain" | "thunder" | "snow")
}
/// src/formats/mapsFile.js getWorldClimateSettings: a climate's base type and ground archive.
pub fn climate_settings(c: Option<i64>) -> (i64, i64) {
    match c {
        Some(climate::OCEAN) | Some(climate::RAINFOREST) | Some(climate::SWAMP) => (400, 402),
        Some(climate::DESERT) | Some(climate::DESERT2) | Some(climate::SUBTROPICAL) => (0, 2),
        Some(climate::MOUNTAIN) => (100, 102),
        Some(climate::MOUNTAIN_WOODS) => (300, 102),
        _ => (300, 302),
    }
}
/// The word off a snow share: a wet system falls as snow from a half up, else as its own (a snow system's as rain).
pub fn phase_round(raw: &str, share: f64) -> &str {
    if share >= 0.5 {
        "snow"
    } else if raw == "snow" {
        "rain"
    } else {
        raw
    }
}

/// Where the sim reads the world on the field's and the map's lanes: the weather map (its land) and the air.
#[derive(Clone, Copy)]
pub struct SimWorld<'a> {
    pub map: &'a WeatherMap<'a>,
    pub air: &'a Air,
}
/// A player's place: field metres (x, z) and their height above the sea where the host says it.
pub type At = (f64, f64, Option<f64>);

/// The clouds' cells at the last sample: the field's or the map's.
#[derive(Clone, Debug, Default)]
pub enum SimCells {
    #[default]
    None,
    Field(Vec<FieldCell>, Option<FieldCell>),
    Map(Vec<SkyCell>, Option<SkyCell>),
}

/// The sim's one sky.
#[derive(Clone)]
pub struct WeatherSim {
    // the lanes, as the hosts resolve them
    pub shared: bool,
    pub field_on: bool,
    pub map_on: bool,
    pub snow_ground_on: bool,
    pub precip_on: bool,
    pub evolution_on: bool,
    pub sky: Option<SkyLaw>,
    /// SNOWLESS1: a winter ground archive drawn without snow.
    pub snowless: Option<fn(i64) -> bool>,
    pub climate_weathers: [usize; 6],
    pub current: usize,
    pub raw: usize,
    pub rolled: bool,
    pub valid: bool,
    pub update_from_array: bool,
    pub last_climate_base: i64,
    pub jumps: u64,
    pub crossings: u64,
    pub arrivals: u64,
    pub systems: u64,
    pub phase_flip: bool,
    pub snow_share: f64,
    pub cells: SimCells,
    pub rolled_at: Option<f64>,
    pub zone_changed_at: [Option<f64>; 6],
    pub evolve_hour: Option<f64>,
    heard: Option<String>,
    heard_gain: f64,
    heard_at_jump: i64,
    heard_fall: Option<(f64, f64)>,
    map_at: Option<(f64, f64)>,
    map_sampled_at: Option<f64>,
    pub map_near: Vec<Standing>,
    map_near_at: Option<(f64, f64)>,
    map_near_minute: Option<f64>,
    pub map_intensity: f64,
    pub map_approach: f64,
}

impl Default for WeatherSim {
    fn default() -> Self {
        WeatherSim {
            shared: false,
            field_on: false,
            map_on: false,
            snow_ground_on: false,
            precip_on: false,
            evolution_on: false,
            sky: None,
            snowless: None,
            climate_weathers: [SUNNY; 6],
            current: SUNNY,
            raw: SUNNY,
            rolled: false,
            valid: false,
            update_from_array: false,
            last_climate_base: -1,
            jumps: 0,
            crossings: 0,
            arrivals: 0,
            systems: 0,
            phase_flip: false,
            snow_share: 0.0,
            cells: SimCells::None,
            rolled_at: None,
            zone_changed_at: [None; 6],
            evolve_hour: None,
            heard: None,
            heard_gain: 1.0,
            heard_at_jump: -1,
            heard_fall: None,
            map_at: None,
            map_sampled_at: None,
            map_near: Vec::new(),
            map_near_at: None,
            map_near_minute: None,
            map_intensity: 0.0,
            map_approach: 0.0,
        }
    }
}

/// The ground law at a place for every reader of the map's words (mapGround): the air's phase on the law's lane,
/// else no rain over a ground that wears snow.
pub struct SimGround<'a> {
    pub sim: &'a WeatherSim,
    pub world: SimWorld<'a>,
}
impl GroundLaw for SimGround<'_> {
    fn word(&self, word: usize, x: f64, z: f64, minutes: f64) -> usize {
        let name = word_name(word);
        if !is_wet(name) {
            return word;
        }
        let out = if self.sim.precip_on {
            self.sim.phase_word(self.world.air, name, x, z, minutes, None, None).to_string()
        } else {
            let p = px_i(pixel_of_field(x, z));
            let c = self.world.map.land.climate_at(p.0, p.1);
            WEATHER_TYPES[self.sim.over_ground(enum_of(name), c, minutes)].to_string()
        };
        crate::weather_map::word_of(&out).unwrap_or(word)
    }
    fn has_air(&self) -> bool {
        self.sim.precip_on
    }
    fn air_share(&self, x: f64, z: f64, fall: &Fall, minutes: f64, alt: Option<f64>) -> f64 {
        self.sim.snow_share_at(self.world.air, x, z, minutes, alt, Some(fall))
    }
}
impl SimGround<'_> {
    /// Whether a storm strikes at field (x, z).
    pub fn strikes(&self, x: f64, z: f64, minutes: f64) -> bool {
        self.sim.precip_on || self.word(crate::weather_map::THUNDER, x, z, minutes) == crate::weather_map::THUNDER
    }
}

fn clip_holds(clip: &Option<(f64, f64, f64, crate::weather_map::Shape)>, x: f64, z: f64) -> bool {
    match clip {
        None => true,
        Some((cx, cz, cr, sh)) => {
            hypot(cx - x, cz - z) / crate::weather_map::shape_factor(Some(sh), x - cx, z - cz) < *cr
        }
    }
}

impl WeatherSim {
    fn sky_minute(&self, m: f64) -> f64 {
        match &self.sky {
            Some(l) if m.is_finite() => sky_of_event(l, m),
            _ => m,
        }
    }
    fn season(&self, now: f64) -> Season {
        season_value(&date_from_classic_minutes(self.sky_minute(now)))
    }
    pub fn current_weather(&self) -> &'static str {
        WEATHER_TYPES[self.current]
    }
    pub fn current_weather_raw(&self) -> &'static str {
        WEATHER_TYPES[self.raw]
    }
    /// The snow share at field (x, z) at event minute `minutes`.
    pub fn snow_share_at(&self, air: &Air, x: f64, z: f64, minutes: f64, alt: Option<f64>, fall: Option<&Fall>) -> f64 {
        snow_share_of(air.temperature(x, z, alt, minutes, self.sky_minute(minutes), fall))
    }
    /// The word a wet system's word falls as there (phaseWord).
    pub fn phase_word<'w>(
        &self,
        air: &Air,
        word: &'w str,
        x: f64,
        z: f64,
        minutes: f64,
        alt: Option<f64>,
        fall: Option<&Fall>,
    ) -> &'w str {
        if !is_wet(word) {
            return word;
        }
        let own = Fall {
            intensity: PHASE_INTENSITY,
            snow: if word == "snow" { PHASE_INTENSITY } else { 0.0 },
            snow_whole: false,
            cover: Some(1.0),
        };
        phase_round(word, self.snow_share_at(air, x, z, minutes, alt, Some(fall.unwrap_or(&own))))
    }
    /// The word the sky may wear over this ground now: rain or a storm on a ground that wears snow is snow.
    pub fn over_ground(&self, word: usize, c: Option<i64>, now: f64) -> usize {
        if !self.snow_ground_on || !(word == RAIN || word == THUNDER || word == SNOW) || !now.is_finite() {
            return word;
        }
        let (base, archive) = climate_settings(c);
        let winter = self.season(now) == Season::Winter;
        let snowy = base != 0 && winter && !self.snowless.is_some_and(|f| f(archive + 1));
        if word == SNOW {
            return if snowy { word } else { RAIN };
        }
        if snowy {
            SNOW
        } else {
            word
        }
    }
    pub fn current_snow_share(&self) -> f64 {
        if self.precip_on {
            self.snow_share
        } else if self.current == SNOW {
            1.0
        } else {
            0.0
        }
    }
    pub fn system_word_of<'w>(&self, word: &'w str) -> &'w str {
        if self.precip_on && word == WEATHER_TYPES[self.current] {
            WEATHER_TYPES[self.raw]
        } else {
            word
        }
    }
    fn set(
        &mut self,
        next: usize,
        c: Option<i64>,
        now: f64,
        at: Option<At>,
        worn: Option<&Worn>,
        air: Option<&Air>,
    ) -> bool {
        let (prev_raw, prev) = (self.raw, self.current);
        self.raw = next;
        let (word, changed);
        match (at, air) {
            (Some(at), Some(air)) if self.precip_on && now.is_finite() => {
                let raw = WEATHER_TYPES[next];
                if is_wet(raw) {
                    self.snow_share = match worn.and_then(|w| w.share) {
                        Some(s) => s,
                        None => {
                            let fall = worn.map(|w| w.fall.air());
                            self.snow_share_at(air, at.0, at.1, now, at.2.filter(|a| a.is_finite()), fall.as_ref())
                        }
                    };
                    word = enum_of(phase_round(raw, self.snow_share));
                } else {
                    word = next;
                }
                changed = next != prev_raw;
            }
            _ => {
                word = self.over_ground(next, c, now);
                self.snow_share = if word == SNOW { 1.0 } else { 0.0 };
                changed = word != prev;
            }
        }
        if word != prev {
            self.phase_flip = !changed;
        }
        self.current = word;
        if changed {
            self.systems += 1;
        }
        changed
    }
    /// A word taken whole (setWeather).
    pub fn set_weather(&mut self, name: &str) -> bool {
        let Some(w) = WEATHER_TYPES.iter().position(|&t| t == name) else { return false };
        self.current = w;
        self.raw = w;
        self.snow_share = if w == SNOW { 1.0 } else { 0.0 };
        self.systems += 1;
        self.phase_flip = false;
        true
    }
    /// The zone slot a climate reads, or the current weather for a climate with none.
    pub fn weather_for_climate(&self, c: Option<i64>) -> usize {
        c.and_then(zone_of).map_or(self.current, |z| self.climate_weathers[z])
    }
    fn set_climate_weathers(&mut self, season: Season, mut roll: impl FnMut() -> f64) {
        self.climate_weathers = crate::weather::roll_zone_weathers(Some(season), &mut roll);
        self.valid = true;
        self.zone_changed_at = [None; 6];
    }
    fn stamp_roll(&mut self, now: f64) -> f64 {
        if !self.shared {
            return now;
        }
        let day = (now / 1440.0).floor();
        self.evolve_hour = Some(day * 24.0 - 1.0);
        day * 1440.0
    }
    fn roll_day(&mut self, now: f64, rolls: &mut dyn FnMut() -> f64) {
        let season = self.season(now);
        if self.shared {
            let mut r = day_rolls(now, 0.0);
            self.set_climate_weathers(season, || r.next_f64());
        } else {
            self.set_climate_weathers(season, rolls);
        }
    }
    /// The day change's weather member: roll the six zones, raise the drain.
    pub fn roll_climate_weathers_for_day(&mut self, now: f64, rolls: &mut dyn FnMut() -> f64) {
        self.roll_day(now, rolls);
        self.rolled = true;
        self.update_from_array = true;
        self.rolled_at = Some(self.stamp_roll(now));
    }
    fn apply_from_array(&mut self, c: Option<i64>, now: f64) -> bool {
        let w = self.weather_for_climate(c);
        self.set(w, c, now, None, None, None)
    }
    /// The exterior frame's drain (and the boot's one-shot roll). True when the applied weather changed.
    pub fn tick_weather(&mut self, now: f64, c: Option<i64>, rolls: &mut dyn FnMut() -> f64) -> bool {
        if !self.rolled {
            self.roll_day(now, rolls);
            self.rolled = true;
            self.update_from_array = true;
            self.rolled_at = Some(self.stamp_roll(now));
        }
        if !self.update_from_array || self.map_on {
            return false;
        }
        self.update_from_array = false;
        let changed = self.apply_from_array(c, now);
        let zone = c.and_then(zone_of);
        let rolled_at = zone.and_then(|z| self.zone_changed_at[z]).or(self.rolled_at);
        if changed && rolled_at.is_some_and(|r| now - r > STALE_DRAIN_MINUTES) {
            self.jumps += 1;
        }
        changed
    }
    /// A travel arrival: the destination's slot (or the map's or the field's word there), a jump.
    pub fn apply_climate_weather(&mut self, c: Option<i64>, now: f64, at: Option<At>, world: Option<SimWorld>) -> bool {
        if let (Some(at), Some(w)) = (at, world) {
            if self.map_on && !now.is_nan() {
                return self.sample_map(now, c, at, w, true);
            }
        }
        let mut changed = self.apply_from_array(c, now);
        if changed {
            self.jumps += 1;
        }
        if let (Some(at), Some(w)) = (at, world) {
            if self.sample_weather_field(now, c, at, w, if changed { "drain" } else { "jump" }) {
                changed = true;
            }
        }
        changed
    }
    /// A respawn into a different climate base rolls directly for it; on the map's or field's lane it lands under
    /// their word there.
    pub fn weather_respawn(
        &mut self,
        now: f64,
        c: Option<i64>,
        rolls: &mut dyn FnMut() -> f64,
        at: Option<At>,
        world: Option<SimWorld>,
    ) -> bool {
        let base = climate_settings(c).0;
        if let (Some(at), Some(w)) = (at, world) {
            if self.map_on {
                self.last_climate_base = base;
                return self.sample_map(now, c, at, w, true);
            }
        }
        if base == self.last_climate_base {
            return false;
        }
        self.last_climate_base = base;
        if let (Some(at), Some(w)) = (at, world) {
            if self.field_on {
                return self.sample_weather_field(now, c, at, w, "jump");
            }
        }
        let season = self.season(now);
        let ci = c.unwrap_or(-1);
        let next = if c.and_then(weather_table_for).is_none() {
            SUNNY
        } else if self.shared {
            let mut r = day_rolls(now, 1.0 + ci as f64);
            roll_weather(ci, Some(season), r.next_f64())
        } else {
            roll_weather(ci, Some(season), rolls())
        };
        if !self.set(next, c, now, None, None, None) {
            return false;
        }
        self.jumps += 1;
        true
    }
    /// The save's restore: the word whole, the day stamped rolled, a jump.
    pub fn restore_weather(&mut self, weather: Option<&str>) {
        if let Some(w) = weather {
            self.set_weather(w);
        }
        self.rolled = true;
        self.update_from_array = false;
        self.jumps += 1;
        self.map_at = None;
        self.evolve_hour = None;
        self.valid = false;
    }
    /// The classic save's six zones (already converted).
    pub fn import_climate_weathers(&mut self, converted: &[usize]) -> bool {
        let Ok(a) = <[usize; 6]>::try_from(converted) else { return false };
        self.climate_weathers = a.map(|v| v % 256);
        self.rolled = true;
        self.valid = true;
        self.zone_changed_at = [None; 6];
        self.update_from_array = true;
        true
    }
    /// The hourly evolution, from the tick after the day roll. True when a zone changed.
    pub fn evolve_climate_weathers(&mut self, now: f64) -> bool {
        let hour = (now / 60.0).floor();
        if self.map_on {
            self.evolve_hour = Some(hour);
            return false;
        }
        let last = match self.evolve_hour {
            Some(h) if self.evolution_on && self.valid && !(hour < h) => h,
            _ => {
                self.evolve_hour = Some(hour);
                return false;
            }
        };
        if hour == last {
            return false;
        }
        let season = self.season(now);
        let changes = evolve_zone_weathers(&mut self.climate_weathers, last, now, Some(season));
        for &(zone, at) in &changes {
            self.zone_changed_at[zone] = Some(at);
        }
        self.evolve_hour = Some(hour);
        if changes.is_empty() {
            return false;
        }
        self.update_from_array = true;
        true
    }
    /// The field sampled at the player (`how`: "live", "drain" or "jump").
    pub fn sample_weather_field(&mut self, now: f64, c: Option<i64>, at: At, world: SimWorld, how: &str) -> bool {
        if !self.field_on {
            return false;
        }
        if self.map_on {
            return self.sample_map(now, c, at, world, how == "jump");
        }
        if !self.valid && !self.rolled {
            return false;
        }
        let (zones, cur) = (self.climate_weathers, self.current);
        let f = field_at((now / 1440.0).floor(), now % 1440.0, (at.0, at.1), world.map.land, &|cl| {
            WEATHER_TYPES[cl.and_then(zone_of).map_or(cur, |z| zones[z])].to_string()
        });
        self.cells = SimCells::Field(f.cells, f.inside);
        let changed = self.set(enum_of(&f.word), c, now, Some(at), None, Some(world.air));
        if changed && how == "live" {
            self.crossings += 1;
        } else if changed && how == "jump" {
            self.jumps += 1;
        }
        changed
    }
    /// The indoor tick's sample of the map over the place the player is inside: each change a jump.
    pub fn sample_weather_indoors(&mut self, now: f64, c: Option<i64>, at: At, world: SimWorld) -> bool {
        self.map_on && self.sample_map(now, c, at, world, true)
    }
    fn sample_map(&mut self, now: f64, c: Option<i64>, at: At, world: SimWorld, jump: bool) -> bool {
        let minute = now.floor();
        let refind = self.map_near_minute != Some(minute)
            || self.map_near_at.is_none_or(|n| hypot(at.0 - n.0, at.1 - n.1) > MAP_REFIND_M);
        if refind {
            self.map_near =
                world.map.systems_near(at.0, at.1, minute, FIELD_RANGE_M + MAP_REFIND_M, &[0, 1, 2, 3, 4, 5, 6, 7]);
            self.map_near_at = Some((at.0, at.1));
            self.map_near_minute = Some(minute);
        }
        let law = self.precip_on;
        let alt = at.2.filter(|a| a.is_finite());
        let ground = SimGround { sim: self, world };
        let word_law = |w: usize, cx: f64, cz: f64| ground.word(w, cx, cz, now);
        let air_law = |ax: f64, az: f64, f: &Fall| ground.air_share(ax, az, f, now, alt);
        let air_none = |ax: f64, az: f64, f: &Fall| ground.air_share(ax, az, f, now, None);
        let near = &self.map_near;
        let worn = if law {
            worn_among(near, at.0, at.1, None, Some(&air_law))
        } else {
            worn_among(near, at.0, at.1, Some(&word_law), None)
        };
        let mut cells: Vec<SkyCell> = sky_cells(near, at.0, at.1, if law { None } else { Some(&word_law) })
            .into_iter()
            .filter(|c| c.d - c.r <= FIELD_RANGE_M)
            .collect();
        dfo_js::sort_by(&mut cells, |a, b| b.imp - a.imp);
        let inside;
        if law {
            let mine = worn.system.as_ref().map(|s| format!("{}:{}", s.born.id, word_name(worn.raw)));
            for cell in cells.iter_mut() {
                if !is_wet(word_name(cell.raw)) {
                    continue;
                }
                let (nx, nz) = cell.near.unwrap_or((cell.x, cell.z));
                let snow = match worn.share {
                    Some(s) if Some(&cell.id) == mine.as_ref() => s,
                    _ => match worn_among(near, nx, nz, None, Some(&air_none)).share {
                        Some(s) => s,
                        None => {
                            let fall = cell.fall.unwrap_or(0.0);
                            let f = Fall {
                                intensity: fall,
                                snow: if word_name(cell.raw) == "snow" { fall } else { 0.0 },
                                snow_whole: false,
                                cover: Some(1.0),
                            };
                            self.snow_share_at(world.air, nx, nz, now, None, Some(&f))
                        }
                    },
                };
                cell.snow = Some(snow);
                cell.word = crate::weather_map::word_of(phase_round(word_name(cell.raw), snow)).unwrap_or(cell.raw);
            }
            inside = cells.iter().find(|c| Some(&c.id) == mine.as_ref()).cloned();
        } else {
            inside =
                cells.iter().find(|c| c.d < c.r && clip_holds(&c.clip, at.0, at.1) && c.word == worn.word).cloned();
        }
        self.map_approach = approach_at(near, at.0, at.1);
        self.map_intensity = worn.intensity;
        self.cells = SimCells::Map(cells, inside);
        let away = self.map_sampled_at.is_none_or(|s| minute < s || minute - s > STALE_DRAIN_MINUTES)
            || self.map_at.is_none_or(|m| hypot(at.0 - m.0, at.1 - m.1) > MAP_JUMP_M);
        self.map_at = Some((at.0, at.1));
        self.map_sampled_at = Some(minute);
        let next = enum_of(word_name(worn.raw));
        let changed = self.set(next, c, now, Some(at), if law { Some(&worn) } else { None }, Some(world.air));
        if jump || away {
            self.arrivals += 1;
        }
        if changed && (jump || away) {
            self.jumps += 1;
        } else if changed {
            self.crossings += 1;
        }
        changed
    }
    /// The map's word at the player on an exterior frame (sampleWeatherField on the map's lane).
    pub fn sample_weather_map(&mut self, now: f64, c: Option<i64>, at: At, world: SimWorld, how: &str) -> bool {
        self.field_on && self.sample_map(now, c, at, world, how == "jump")
    }
    /// What the street heard (setHeardWeather).
    pub fn set_heard_weather(&mut self, word: Option<&str>, rain_gain: f64, fall: Option<(f64, Option<f64>)>) {
        self.heard = word.map(str::to_string);
        self.heard_gain = if rain_gain.is_finite() { max(0.0, min(1.0, rain_gain)) } else { 1.0 };
        self.heard_at_jump = self.jumps as i64;
        self.heard_fall = match fall {
            Some((i, Some(s))) if i.is_finite() => Some((max(0.0, min(1.0, i)), max(0.0, min(1.0, s)))),
            _ => None,
        };
    }
    fn heard_stands(&self) -> bool {
        self.heard.is_some() && self.heard_at_jump == self.jumps as i64
    }
    pub fn heard_weather(&self) -> String {
        if self.heard_stands() {
            self.heard.clone().unwrap_or_default()
        } else {
            self.current_weather().to_string()
        }
    }
    pub fn heard_rain_gain(&self) -> f64 {
        if self.heard_stands() {
            self.heard_gain
        } else {
            1.0
        }
    }
    /// What falls on the player: the street's word, level and snow; `shown` where it holds none.
    pub fn falling_weather(&self, shown: &str) -> (String, f64, Option<f64>) {
        if self.heard_stands() {
            (
                self.heard.clone().unwrap_or_default(),
                self.heard_fall.map_or(self.heard_gain, |f| f.0),
                self.heard_fall.map(|f| f.1),
            )
        } else {
            (shown.to_string(), 1.0, None)
        }
    }
    pub fn current_wind_approach(&self) -> f64 {
        if self.map_on {
            self.map_approach
        } else {
            0.0
        }
    }
    pub fn current_weather_intensity(&self) -> Option<f64> {
        self.map_on.then_some(self.map_intensity)
    }
    /// The zones' climates, for a host's table.
    pub fn zone_climates() -> [i64; 6] {
        ZONE_CLIMATES
    }
}
