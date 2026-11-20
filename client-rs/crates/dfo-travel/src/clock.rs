//! The game's clock and calendar (src/systems/gameDate.js), a page's day turn (src/net/dayTurn.js), the journey's time
//! scale (src/systems/timeScale.js), and the shared and sky clocks online (src/net/wire.js, src/net/skyLaw.js,
//! src/systems/skyCalendar.js).
//!
//! Every number is an `f64`, as in the JS: the clock runs in fractional classic minutes, and `%` keeps the dividend's
//! sign in both languages.

use crate::js;

pub const SECONDS_PER_MINUTE: f64 = 60.0;
pub const MINUTES_PER_HOUR: f64 = 60.0;
pub const MINUTES_PER_DAY: f64 = 1440.0;
pub const HOURS_PER_DAY: f64 = 24.0;
pub const DAYS_PER_WEEK: f64 = 7.0;
pub const DAYS_PER_MONTH: f64 = 30.0;
pub const MONTHS_PER_YEAR: f64 = 12.0;
pub const DAYS_PER_YEAR: f64 = DAYS_PER_MONTH * MONTHS_PER_YEAR;
pub const SECONDS_PER_WEEK: f64 = 7.0 * 86400.0;
pub const DAWN_HOUR: f64 = 6.0;
pub const DUSK_HOUR: f64 = 18.0;
/// Seconds from year 0 to classic minute 0.
pub const CLASSIC_EPOCH_IN_SECONDS: f64 = 12_566_016_000.0;
/// The classic minute a new game starts on.
pub const CLASSIC_GAME_START_TIME: f64 = 523_530.0;

/// A calendar date. `month` and `day` count from 0; every field is whole except `second`, which keeps a fractional
/// minute's remainder.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GameDate {
    pub year: f64,
    pub month: f64,
    pub day: f64,
    pub hour: f64,
    pub minute: f64,
    pub second: f64,
}

pub const DAY_NAMES: [&str; 7] = ["Sundas", "Morndas", "Tirdas", "Middas", "Turdas", "Fredas", "Loredas"];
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
pub const BIRTH_SIGN_NAMES: [&str; 12] = [
    "The Ritual",
    "The Lover",
    "The Lord",
    "The Mage",
    "The Shadow",
    "The Steed",
    "The Apprentice",
    "The Warrior",
    "The Lady",
    "The Tower",
    "The Atronach",
    "The Thief",
];

/// The seasons, by DFU's numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Season {
    Fall = 0,
    Spring = 1,
    Summer = 2,
    Winter = 3,
}
pub const SEASON_NAMES: [&str; 4] = ["Fall", "Spring", "Summer", "Winter"];

pub fn date_to_seconds(d: &GameDate) -> f64 {
    d.year * (DAYS_PER_YEAR * HOURS_PER_DAY * MINUTES_PER_HOUR * SECONDS_PER_MINUTE)
        + d.month * (DAYS_PER_MONTH * HOURS_PER_DAY * MINUTES_PER_HOUR * SECONDS_PER_MINUTE)
        + d.day * (HOURS_PER_DAY * MINUTES_PER_HOUR * SECONDS_PER_MINUTE)
        + d.hour * (MINUTES_PER_HOUR * SECONDS_PER_MINUTE)
        + d.minute * SECONDS_PER_MINUTE
        + d.second.trunc()
}

pub fn date_from_seconds(time: f64) -> GameDate {
    let seconds_per_day = HOURS_PER_DAY * MINUTES_PER_HOUR * SECONDS_PER_MINUTE;
    let dayclock = time % seconds_per_day;
    let mut dayno = (time / seconds_per_day).floor();
    let second = dayclock % SECONDS_PER_MINUTE;
    let minute = ((dayclock % (MINUTES_PER_HOUR * SECONDS_PER_MINUTE)) / SECONDS_PER_MINUTE).floor();
    let hour = (dayclock / (MINUTES_PER_HOUR * SECONDS_PER_MINUTE)).floor();
    let year = (dayno / DAYS_PER_YEAR).floor();
    dayno -= year * DAYS_PER_YEAR;
    let month = (dayno / DAYS_PER_MONTH).floor();
    let day = dayno - month * DAYS_PER_MONTH;
    GameDate { year, month, day, hour, minute, second }
}

pub fn date_to_classic_minutes(d: &GameDate) -> f64 {
    ((date_to_seconds(d) - CLASSIC_EPOCH_IN_SECONDS) / SECONDS_PER_MINUTE).floor()
}
pub fn date_from_classic_minutes(minutes: f64) -> GameDate {
    date_from_seconds(CLASSIC_EPOCH_IN_SECONDS + minutes * SECONDS_PER_MINUTE)
}
pub fn classic_game_start_date() -> GameDate {
    date_from_classic_minutes(CLASSIC_GAME_START_TIME)
}

pub fn day_of_year(d: &GameDate) -> f64 {
    d.month * DAYS_PER_MONTH + (d.day + 1.0)
}
pub fn day_of_year_from_minutes(game_minutes: f64) -> f64 {
    ((game_minutes % (DAYS_PER_YEAR * MINUTES_PER_DAY)) / MINUTES_PER_DAY).floor() + 1.0
}
pub fn month_of_year(d: &GameDate) -> f64 {
    d.month + 1.0
}
pub fn day_of_month(d: &GameDate) -> f64 {
    d.day + 1.0
}
pub fn minute_of_day(d: &GameDate) -> f64 {
    d.hour * MINUTES_PER_HOUR + d.minute
}

/// A moon's phase, by DFU's numbers; `None` (-1) before year 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LunarPhase {
    None = -1,
    New = 0,
    OneWax = 1,
    HalfWax = 2,
    ThreeWax = 3,
    Full = 4,
    ThreeWane = 5,
    HalfWane = 6,
    OneWane = 7,
}

/// Masser's phase (`masser`) or Secunda's.
pub fn lunar_phase(d: &GameDate, masser: bool) -> LunarPhase {
    if d.year < 0.0 {
        return LunarPhase::None;
    }
    let offset = if masser { 3.0 } else { -1.0 };
    let r = (day_of_year(d) + d.year * MONTHS_PER_YEAR * DAYS_PER_MONTH + offset) % 32.0;
    if r == 0.0 {
        LunarPhase::Full
    } else if r == 16.0 {
        LunarPhase::New
    } else if r <= 5.0 {
        LunarPhase::ThreeWane
    } else if r <= 10.0 {
        LunarPhase::HalfWane
    } else if r <= 15.0 {
        LunarPhase::OneWane
    } else if r <= 22.0 {
        LunarPhase::OneWax
    } else if r <= 28.0 {
        LunarPhase::HalfWax
    } else {
        LunarPhase::ThreeWax
    }
}

/// Masser's and Secunda's phases at a classic minute.
pub fn lunar_phases_from_minutes(game_minutes: f64) -> (LunarPhase, LunarPhase) {
    let d = date_from_classic_minutes(game_minutes);
    (lunar_phase(&d, true), lunar_phase(&d, false))
}

/// The phase as a smooth number in 0..8 (4 is full), for the sky's moons.
pub fn lunar_phase_fraction(d: &GameDate, minute_of_day: f64, masser: bool) -> f64 {
    if d.year < 0.0 {
        return 0.0;
    }
    let offset = if masser { 3.0 } else { -1.0 };
    let ratio = ((day_of_year(d) + d.year * MONTHS_PER_YEAR * DAYS_PER_MONTH + offset) % 32.0)
        + (((minute_of_day % MINUTES_PER_DAY) + MINUTES_PER_DAY) % MINUTES_PER_DAY) / MINUTES_PER_DAY;
    (4.0 + ratio / 4.0) % 8.0
}
pub fn lunar_phase_fractions_from_minutes(game_minutes: f64) -> (f64, f64) {
    let d = date_from_classic_minutes(game_minutes);
    let mod_day = ((game_minutes % MINUTES_PER_DAY) + MINUTES_PER_DAY) % MINUTES_PER_DAY;
    (lunar_phase_fraction(&d, mod_day, true), lunar_phase_fraction(&d, mod_day, false))
}

pub fn is_day_from_minutes(game_minutes: f64) -> bool {
    let hour = date_from_classic_minutes(game_minutes).hour;
    (DAWN_HOUR..DUSK_HOUR).contains(&hour)
}
pub fn is_full_moon_from_minutes(game_minutes: f64) -> bool {
    let (m, s) = lunar_phases_from_minutes(game_minutes);
    m == LunarPhase::Full || s == LunarPhase::Full
}
/// The midnight that starts the night a minute stands in (dusk to dawn), or `None` by day.
pub fn night_date_minutes(game_minutes: f64) -> Option<f64> {
    let day = (game_minutes / MINUTES_PER_DAY).floor();
    let into = game_minutes - day * MINUTES_PER_DAY;
    if into >= DUSK_HOUR * 60.0 {
        Some(day * MINUTES_PER_DAY)
    } else if into < DAWN_HOUR * 60.0 {
        Some((day - 1.0) * MINUTES_PER_DAY)
    } else {
        None
    }
}
pub fn is_full_moon_night_from_minutes(game_minutes: f64) -> bool {
    night_date_minutes(game_minutes).is_some_and(is_full_moon_from_minutes)
}

fn name_at(list: &[&'static str], i: f64) -> &'static str {
    if i >= 0.0 && i.trunc() == i {
        list.get(i as usize).copied().unwrap_or("")
    } else {
        ""
    }
}
pub fn day_name(d: &GameDate) -> &'static str {
    name_at(&DAY_NAMES, d.day - (d.day / DAYS_PER_WEEK).floor() * DAYS_PER_WEEK)
}
pub fn month_name(d: &GameDate) -> &'static str {
    name_at(&MONTH_NAMES, d.month)
}
pub fn birth_sign_name(d: &GameDate) -> &'static str {
    name_at(&BIRTH_SIGN_NAMES, d.month)
}

pub fn season_value(d: &GameDate) -> Season {
    match d.month as i64 {
        _ if d.month.trunc() != d.month => Season::Summer,
        11 | 0 | 1 => Season::Winter,
        2..=4 => Season::Spring,
        5..=7 => Season::Summer,
        8..=10 => Season::Fall,
        _ => Season::Summer,
    }
}
pub fn season_name(d: &GameDate) -> &'static str {
    SEASON_NAMES[season_value(d) as usize]
}

pub fn day_suffix(day_of_month: f64) -> &'static str {
    if day_of_month == 1.0 || day_of_month == 21.0 {
        "st"
    } else if day_of_month == 2.0 || day_of_month == 22.0 {
        "nd"
    } else if day_of_month == 3.0 || day_of_month == 23.0 {
        "rd"
    } else {
        "th"
    }
}

/// "Middas the 4th of Morning Star".
pub fn date_string(d: &GameDate) -> String {
    let dom = day_of_month(d);
    format!("{} the {}{} of {}", day_name(d), js::num_str(dom), day_suffix(dom), month_name(d))
}
/// "13:30:30 on 4th of Morning Star, 3E405".
pub fn date_time_string(d: &GameDate) -> String {
    format!(
        "{}:{}:{} on {}{} of {}, 3E{}",
        js::zeros(d.hour, 2),
        js::zeros(d.minute, 2),
        js::zeros(d.second, 2),
        js::num_str(d.day + 1.0),
        day_suffix(d.day + 1.0),
        month_name(d),
        js::num_str(d.year)
    )
}
/// "13:30:30 04 Morning Star 3E405".
pub fn mid_date_time_string(d: &GameDate) -> String {
    format!(
        "{}:{}:{} {} {} 3E{}",
        js::zeros(d.hour, 2),
        js::zeros(d.minute, 2),
        js::zeros(d.second, 2),
        js::zeros(d.day + 1.0, 2),
        month_name(d),
        js::num_str(d.year)
    )
}

// ---- a page's day turn ----

/// The span past 00:00 UTC a page's day turns in.
pub const DAY_TURN_SPREAD_MS: f64 = 600_000.0;
const DAY_MS: f64 = 86_400_000.0;

/// A page's moment in the day's turn, from one roll in 0..1 (`Math.random()`): chosen once a page, and the page keeps
/// it. A roll that is not a number turns at midnight.
pub fn day_turn_ms(roll: f64) -> f64 {
    let r = if roll.is_nan() { 0.0 } else { roll };
    (r.clamp(0.0, 1.0) * DAY_TURN_SPREAD_MS).floor() % DAY_TURN_SPREAD_MS
}
/// The day a book holds answers for at `ms`: the UTC day, turned `turn_ms` past its midnight.
pub fn turned_day_of(ms: f64, turn_ms: f64) -> f64 {
    ((ms - turn_ms) / DAY_MS).floor()
}

// ---- the journey's time scale ----

/// The scale a journey may never exceed.
pub const MAX_TIME_SCALE: f64 = 100.0;
/// `setTimeScale`'s clamp: a number in 0.01..100, or 1 for anything not a number.
pub fn clamp_time_scale(n: f64) -> f64 {
    if n.is_finite() {
        n.clamp(0.01, MAX_TIME_SCALE)
    } else {
        1.0
    }
}

// ---- the shared clock and the sky's ----

/// The real millisecond the online world's clock starts on (2026-09-14 00:00 UTC).
pub const ONLINE_EPOCH_MS: f64 = 1_789_344_000_000.0;
/// The classic minute it reads then.
pub const ONLINE_EPOCH_MINUTES: f64 = 523_530.0;
/// Classic minutes a real millisecond online.
pub const ONLINE_MINUTES_PER_MS: f64 = 12.0 / 60.0 / 1000.0;

/// The online world's clock, classic minutes, at a real instant.
pub fn shared_classic_minutes(now_ms: f64) -> f64 {
    ONLINE_EPOCH_MINUTES + (now_ms - ONLINE_EPOCH_MS) * ONLINE_MINUTES_PER_MS
}
/// The real millisecond the shared clock reads a classic minute.
pub fn wall_ms_for_classic_minutes(classic_minutes: f64) -> f64 {
    ONLINE_EPOCH_MS + (classic_minutes - ONLINE_EPOCH_MINUTES) / ONLINE_MINUTES_PER_MS
}

/// One stretch of the sky's clock: from a real instant, at its own rate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkySegment {
    pub from_ms: f64,
    pub minutes_per_ms: f64,
}
/// The sky's segments (src/net/skyLaw.js SKY_SEGMENTS): from 2026-10-03 17:07:30 UTC the sky runs at twice the shared rate.
pub const SKY_SEGMENTS: [SkySegment; 1] =
    [SkySegment { from_ms: 1_791_047_250_000.0, minutes_per_ms: 24.0 / 60.0 / 1000.0 }];

/// The sky's clock over its segments: before the first it is the shared clock.
#[derive(Clone, Debug)]
pub struct SkyLaw {
    segments: Vec<SkySegment>,
    starts: Vec<f64>,
}
impl SkyLaw {
    pub fn new(segments: &[SkySegment]) -> Self {
        let mut starts: Vec<f64> = Vec::with_capacity(segments.len());
        for (i, s) in segments.iter().enumerate() {
            let start = if i == 0 {
                shared_classic_minutes(s.from_ms)
            } else {
                starts[i - 1] + (s.from_ms - segments[i - 1].from_ms) * segments[i - 1].minutes_per_ms
            };
            starts.push(start);
        }
        SkyLaw { segments: segments.to_vec(), starts }
    }
    fn segment_at(&self, now_ms: f64) -> Option<usize> {
        (0..self.segments.len()).rev().find(|&i| now_ms >= self.segments[i].from_ms)
    }
    /// The sky's classic minutes at a real instant.
    pub fn minutes_at(&self, now_ms: f64) -> f64 {
        match self.segment_at(now_ms) {
            Some(i) => self.starts[i] + (now_ms - self.segments[i].from_ms) * self.segments[i].minutes_per_ms,
            None => shared_classic_minutes(now_ms),
        }
    }
    /// The real instant the sky reads a classic minute.
    pub fn wall_ms_at(&self, classic_minutes: f64) -> f64 {
        for i in (0..self.segments.len()).rev() {
            if classic_minutes >= self.starts[i] {
                return self.segments[i].from_ms + (classic_minutes - self.starts[i]) / self.segments[i].minutes_per_ms;
            }
        }
        wall_ms_for_classic_minutes(classic_minutes)
    }
    /// The sky's rate at a real instant.
    pub fn rate_at(&self, now_ms: f64) -> f64 {
        self.segment_at(now_ms).map_or(ONLINE_MINUTES_PER_MS, |i| self.segments[i].minutes_per_ms)
    }
}
impl Default for SkyLaw {
    fn default() -> Self {
        SkyLaw::new(&SKY_SEGMENTS)
    }
}

/// The sky's minute for an event stamped on the shared clock (src/systems/skyCalendar.js skyOfEventLaw).
pub fn sky_of_event(law: &SkyLaw, event_minutes: f64) -> f64 {
    law.minutes_at(wall_ms_for_classic_minutes(event_minutes))
}
/// The shared clock's minute for a sky minute (src/systems/skyCalendar.js eventOfSkyLaw).
pub fn event_of_sky(law: &SkyLaw, sky_minutes: f64) -> f64 {
    shared_classic_minutes(law.wall_ms_at(sky_minutes))
}
