//! The world's sky as the online client shows it: the hour, the season, the weather word and the sky's WeatherStyle.
//! No frame carries them. Online the world's time is a function of wall time read through the relay's clock offset
//! (`src/net/wire.js` sharedClassicMinutes, `src/net/skyLaw.js` skyClassicMinutes), and every client rolls the same weather off it
//! (`src/systems/weather/weatherSim.js` setSharedWeather, its classic lane). [`Sky::at`] is the glue `src/scenes/world.js` runs each exterior
//! frame (the drain, the day's roll, applyWeather's sky pick) over the ported rules in `dfo-travel`.

use dfo_travel::clock::{date_from_classic_minutes, season_value, shared_classic_minutes, SkyLaw};
use dfo_travel::weather_sim::WeatherSim;

/// What the sky shows at one instant.
#[derive(Clone, Debug, PartialEq)]
pub struct SkyNow {
    /// The sky's minute of the day, 0..1440.
    pub minute: u16,
    /// The sky's season (src/systems/gameDate.js SEASONS: 0 fall, 1 spring, 2 summer, 3 winter).
    pub season: u8,
    /// The weather word (`sunny`, `rain`, `snow` ...).
    pub weather: &'static str,
    /// The sky's WeatherStyle (0 normal, 4/5 rain, 6/7 snow).
    pub style: u8,
}

/// `src/formats/umRandom.js` UMRandom (Unity.Mathematics.Random): the sky's 50/50 picks draw from `weatherRng(1)`.
#[derive(Clone, Debug)]
struct UmRandom(u32);

impl UmRandom {
    fn new(seed: u32) -> Self {
        let mut r = UmRandom(if seed == 0 { 1 } else { seed });
        r.next_state();
        r
    }
    fn next_state(&mut self) -> u32 {
        let t = self.0;
        let mut s = t;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.0 = s;
        t
    }
    fn next_float(&mut self) -> f64 {
        f64::from(f32::from_bits(0x3f80_0000 | (self.next_state() >> 9))) - 1.0
    }
}

/// `src/world/weather.js` skyOffsetForWeather: the WeatherStyle for a weather word.
fn sky_offset_for_weather(weather: &str, rng: &mut UmRandom) -> u8 {
    match weather {
        "rain" | "thunder" | "fog" => {
            if rng.next_float() > 0.5 {
                4
            } else {
                5
            }
        }
        "snow" => {
            if rng.next_float() > 0.5 {
                6
            } else {
                7
            }
        }
        _ => 0,
    }
}

/// The online sky: the relay's clock offset, the shared weather sim and the sky's pick.
// shortcut: the classic lane only (no weather field, map or hourly evolution: they need the climate map and the
// player's field metres); hand Sky a SimWorld when the app gives dfo-net the map.
#[derive(Clone)]
pub struct Sky {
    offset_ms: f64,
    law: SkyLaw,
    sim: WeatherSim,
    /// The shared clock's day at the last reading: src/systems/worldTick.js rolls the days crossed since it, so a clock set
    /// back rolls its day turn again.
    day: Option<f64>,
    /// The relay's clock moved by more than a second: the arrival rolls the day again.
    arrive: bool,
    /// applyWeather's word and the sim's system stamp it was applied at.
    shown: &'static str,
    seen: u64,
    style: u8,
    rng: UmRandom,
    // pkg-winrows-timers
    /// The relay's clock has been heard (world.js `_sharedClockHeard`): until then the offset is nought.
    heard: bool,
}

impl std::fmt::Debug for Sky {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sky").field("offset_ms", &self.offset_ms).field("shown", &self.shown).finish()
    }
}

impl Default for Sky {
    fn default() -> Self {
        let mut sim = WeatherSim::default();
        sim.shared = true;
        sim.sky = Some(SkyLaw::default());
        let mut rng = UmRandom::new(1);
        let shown = sim.current_weather();
        let style = sky_offset_for_weather(shown, &mut rng);
        Sky {
            offset_ms: 0.0,
            law: SkyLaw::default(),
            seen: sim.systems,
            sim,
            day: None,
            arrive: false,
            shown,
            style,
            rng,
            heard: false, // pkg-winrows-timers
        }
    }
}

impl Sky {
    /// The relay's clock at wall instant `wall_ms` (`relayNow()`), ms.
    pub fn relay_now(&self, wall_ms: f64) -> f64 {
        wall_ms + self.offset_ms
    }

    /// The sky's classic minutes at wall instant `wall_ms` (world.js skyMinutes): the world's calendar and hour.
    pub fn minutes_at(&self, wall_ms: f64) -> f64 {
        self.law.minutes_at(wall_ms + self.offset_ms)
    }

    /// The storms' approach the sim keeps (`currentWindApproach`).
    pub(crate) fn wind_approach(&self) -> f64 {
        self.sim.current_wind_approach()
    }

    // pkg-winrows-timers
    /// Whether the relay's clock has been heard (world.js `_sharedClockHeard`).
    pub fn clock_heard(&self) -> bool {
        self.heard
    }

    /// The relay's clock minus the wall clock (`online.onClock`).
    pub fn heard_clock(&mut self, offset_ms: f64) {
        if !offset_ms.is_finite() {
            return;
        }
        if (offset_ms - self.offset_ms).abs() > 1000.0 {
            self.arrive = true;
        }
        self.offset_ms = offset_ms;
        self.heard = true; // pkg-winrows-timers
    }

    /// The sky at wall instant `wall_ms` (`Date.now()`) over MAPS climate `climate` at the player's pixel.
    pub fn at(&mut self, wall_ms: f64, climate: Option<u16>) -> SkyNow {
        let now = wall_ms + self.offset_ms;
        let event = shared_classic_minutes(now).floor();
        let day = (event / 1440.0).floor();
        // the shared lane rolls off the day's seed, never the caller's draws
        let mut no_draws = || 0.0;
        if self.arrive || self.day.is_some_and(|d| day > d) {
            self.sim.roll_climate_weathers_for_day(event, &mut no_draws);
        }
        self.arrive = false;
        self.day = Some(day);
        self.sim.tick_weather(event, climate.map(i64::from), &mut no_draws);
        let w = self.sim.current_weather();
        if w != self.shown || self.sim.systems != self.seen {
            self.shown = w;
            self.seen = self.sim.systems;
            self.style = sky_offset_for_weather(w, &mut self.rng);
        }
        let sky = self.law.minutes_at(now);
        let minute = (sky % 1440.0).floor();
        SkyNow {
            minute: if (0.0..1440.0).contains(&minute) { minute as u16 } else { 0 },
            season: season_value(&date_from_classic_minutes(sky)) as u8,
            weather: w,
            style: self.style,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sky_pick_draws_only_for_wet_words() {
        let mut r = UmRandom::new(1);
        assert_eq!(r.0, 0x42021, "new Random(1) burns one state");
        assert_eq!(sky_offset_for_weather("sunny", &mut r), 0);
        assert_eq!(r.0, 0x42021, "a dry word draws nothing");
        assert!(matches!(sky_offset_for_weather("snow", &mut r), 6 | 7));
    }

    #[test]
    fn a_clock_that_is_not_a_number_is_not_heard() {
        let mut s = Sky::default();
        s.heard_clock(f64::NAN);
        assert_eq!(s.offset_ms, 0.0);
        assert!(!s.arrive);
    }
}
