//! When and where the night sky wears an aurora (`src/world/tamriel/skyrimAurora.js`): the nights' rolls and slow
//! swell, the dark by the sun's depth (`auroraDark`), the cover's share (`auroraClear`), Skyrim's rows on the land in
//! use, a sea pixel's sky (the nearest land's), the latitude under Skyrim's sky, `auroraSky` and `auroraTarget`.
//! dfo-hosts `land::aurora` eases and lights what this asks for; the pass is the render thread's.
//!
//! The land comes in through [`AuroraLand`] (dfo-terrain `tamriel_land` holds a trace's law; the page's live fit is the
//! caller's). The JS keeps two caches in module state (Skyrim's rows by land version, the last sea pixel's theatre);
//! [`AuroraSky`] holds them.
//!
//! TAMRIEL-WIDE: pixels are keyed by `world_pixel_key`; a pixel past the Bay at sea reads the nearest land's sky.

use dfo_motor::jsmath;
use dfo_travel::world::{in_bay, in_world_grid, world_pixel_key};

/// `AURORA_DIALS`.
pub mod dials {
    pub const SUN_FROM: f64 = -6.0;
    pub const SUN_FULL: f64 = -16.0;
    pub const COVER_FROM: f64 = 0.6;
    pub const COVER_GONE: f64 = 0.9;
    pub const DECKS_FROM: f64 = 0.35;
    pub const DECKS_GONE: f64 = 0.55;
    pub const SOUTH: f64 = 0.6;
    pub const HANG_SOUTH: f64 = 3.2;
    pub const HANG_NORTH: f64 = 0.4;
    pub const SWELL_MINUTES: f64 = 150.0;
    pub const SWELL: f64 = 0.2;
    pub const SEA_REACH: f64 = 10.0;
}

/// `AURORA_NIGHTS`: each tier's share and its strength range.
pub const AURORA_NIGHTS: [(f64, f64, f64); 3] = [(0.2, 0.3, 0.5), (0.55, 0.6, 0.85), (0.25, 0.9, 1.0)];

/// `THEATRE_KEYS.indexOf('Skyrim')`.
pub const SKYRIM_THEATRE: i32 = 3;

const MINUTES_PER_DAY: f64 = 1440.0;
// src/systems/gameDate.js DAWN_HOUR, DUSK_HOUR
const DAWN_MINUTE: f64 = 6.0 * 60.0;
const DUSK_MINUTE: f64 = 18.0 * 60.0;
const PICTURE_W: f64 = 320.0;
const PICTURE_H: f64 = 200.0;

/// An aurora a frame wants: `weight` 0..1 and `hang`, how far north its arcs stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aurora {
    pub weight: f64,
    pub hang: f64,
}

/// `NO_AURORA`.
pub const NO_AURORA: Aurora = Aurora { weight: 0.0, hang: dials::HANG_NORTH };

fn clamp01(x: f64) -> f64 {
    // NaN and -0 pass through, as the JS's two compares let them
    x.clamp(0.0, 1.0)
}

/// src/systems/mathf.js `smoothstep(a, b, x)`.
fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let u = jsmath::min(1.0, jsmath::max(0.0, (x - a) / (b - a)));
    u * u * (3.0 - 2.0 * u)
}

/// `auroraRoll(n, salt)`: a whole number's salted roll in [0, 1).
pub fn aurora_roll(n: f64, salt: f64) -> f64 {
    f64::from(dfo_js::hash32(&[n, salt])) / 4_294_967_296.0
}

/// `auroraNight(skyMinutes)`: the night a sky minute belongs to (changing at noon).
pub fn aurora_night(sky_minutes: f64) -> f64 {
    jsmath::floor((sky_minutes + MINUTES_PER_DAY / 2.0) / MINUTES_PER_DAY)
}

/// `auroraNightBase(night)`: a night's own strength.
pub fn aurora_night_base(night: f64) -> f64 {
    let mut r = aurora_roll(night, 0x51a7 as f64);
    let mut tier = AURORA_NIGHTS[AURORA_NIGHTS.len() - 1];
    for t in AURORA_NIGHTS {
        if r < t.0 {
            tier = t;
            break;
        }
        r -= t.0;
    }
    tier.1 + (tier.2 - tier.1) * aurora_roll(night, 0x0b0e as f64)
}

/// `auroraNightStrength(skyMinutes)`: the night's strength, swelling slowly through it.
pub fn aurora_night_strength(sky_minutes: f64) -> f64 {
    let night = aurora_night(sky_minutes);
    let pi = std::f64::consts::PI;
    let phase = 2.0 * pi * aurora_roll(night, 0x5e11 as f64);
    aurora_night_base(night)
        * (1.0 - dials::SWELL
            + dials::SWELL * 0.5 * (1.0 + jsmath::sin((2.0 * pi * sky_minutes) / dials::SWELL_MINUTES + phase)))
}

/// `auroraDark(minuteOfDay)`: how dark it is for the aurora, by the sun's depth (worldClock.js dayFraction's arc).
pub fn aurora_dark(minute_of_day: f64) -> f64 {
    let m = ((minute_of_day % MINUTES_PER_DAY) + MINUTES_PER_DAY) % MINUTES_PER_DAY;
    let day_fraction = (m - DAWN_MINUTE) / (DUSK_MINUTE - DAWN_MINUTE);
    let pi = std::f64::consts::PI;
    let elev = (jsmath::asin(jsmath::sin(pi * day_fraction)) * 180.0) / pi;
    let dark = smoothstep(dials::SUN_FROM, dials::SUN_FULL, elev);
    if dark.is_finite() {
        dark
    } else {
        0.0
    }
}

/// `auroraClear(cover, decks)`: how much of the aurora the cloud cover leaves.
pub fn aurora_clear(cover: f64, decks: bool) -> f64 {
    let c = if cover.is_finite() { cover } else { 1.0 };
    if decks {
        1.0 - smoothstep(dials::DECKS_FROM, dials::DECKS_GONE, c)
    } else {
        1.0 - smoothstep(dials::COVER_FROM, dials::COVER_GONE, c)
    }
}

/// The land the sky reads: worldGrid.js `theatreAt` (the Bay's theatre 0, -1 for none), tamrielLand.js `provinceKeyAt`
/// as a theatre index (-1 at sea) and its `tamrielLandVersion`, tamrielFrame.js `bayToPicture` on the live fit.
pub trait AuroraLand {
    fn theatre_at(&self, px: f64, py: f64) -> i32;
    fn theatre_at_picture(&self, x: f64, y: f64) -> i32;
    fn bay_to_picture(&self, x: f64, y: f64) -> (f64, f64);
    fn land_version(&self) -> u64;
}

/// The two caches the JS keeps in module state.
#[derive(Clone, Debug, Default)]
pub struct AuroraSky {
    rows: Option<(u64, f64, f64)>,
    sea: Option<(i64, u64, i32)>,
}

/// `at` for `auroraSky` and `auroraTarget`.
#[derive(Clone, Copy, Debug)]
pub struct AuroraAt {
    pub px: f64,
    pub py: f64,
    pub minute_of_day: f64,
    pub sky_minutes: f64,
    pub cover: f64,
    pub night_sky: bool,
    pub decks: bool,
}

impl AuroraSky {
    /// `skyrimRows()`: Skyrim's north and south picture rows on the land in use.
    pub fn skyrim_rows(&mut self, land: &dyn AuroraLand) -> (f64, f64) {
        let version = land.land_version();
        if self.rows.is_none_or(|r| r.0 != version) {
            let has = |y: f64| {
                let mut x = 0.25;
                while x < PICTURE_W {
                    if land.theatre_at_picture(x, y) == SKYRIM_THEATRE {
                        return true;
                    }
                    x += 0.5;
                }
                false
            };
            let mut north = 0.25;
            let mut south = PICTURE_H - 0.25;
            while north < PICTURE_H && !has(north) {
                north += 0.5;
            }
            while south > north && !has(south) {
                south -= 0.5;
            }
            self.rows = Some((version, north, jsmath::max(south, north + 1.0)));
        }
        let r = self.rows.unwrap();
        (r.1, r.2)
    }

    /// The nearest land's theatre within `seaReach` of a sea pixel, in rings outward; -1 for none.
    fn sea_theatre(&mut self, land: &dyn AuroraLand, px: f64, py: f64) -> i32 {
        let key = world_pixel_key(px as i64, py as i64);
        let version = land.land_version();
        if let Some((k, v, t)) = self.sea {
            if k == key && v == version {
                return t;
            }
        }
        let (cx, cy) = land.bay_to_picture(px + 0.5, py + 0.5);
        let mut theatre = -1;
        let mut r = 0.5;
        while r <= dials::SEA_REACH && theatre < 0 {
            let mut i = -r;
            while i <= r && theatre < 0 {
                for (x, y) in [(cx + i, cy - r), (cx + i, cy + r), (cx - r, cy + i), (cx + r, cy + i)] {
                    let t = land.theatre_at_picture(x, y);
                    if t >= 0 {
                        theatre = t;
                        break;
                    }
                }
                i += 0.5;
            }
            r += 0.5;
        }
        self.sea = Some((key, version, theatre));
        theatre
    }

    /// `skyTheatreAt(px, py)`: the theatre whose sky a pixel stands under.
    pub fn sky_theatre_at(&mut self, land: &dyn AuroraLand, px: f64, py: f64) -> i32 {
        let t = land.theatre_at(px, py);
        // BAY-OWN: a Bay pixel is the Bay's sky; only a pixel past it looks for land
        if t >= 0 || in_bay(px, py) {
            t
        } else {
            self.sea_theatre(land, px, py)
        }
    }

    /// `auroraLatitude(px, py)`: 0 at Skyrim's south edge, 1 on its north coast; None past Skyrim's sky.
    pub fn aurora_latitude(&mut self, land: &dyn AuroraLand, px: f64, py: f64) -> Option<f64> {
        if !in_world_grid(px, py) || self.sky_theatre_at(land, px, py) != SKYRIM_THEATRE {
            return None;
        }
        let (north, south) = self.skyrim_rows(land);
        Some(clamp01((south - land.bay_to_picture(px + 0.5, py + 0.5).1) / (south - north)))
    }

    /// `auroraSky(at)`: the sky's own aurora at a place, before the dark.
    pub fn aurora_sky(&mut self, land: &dyn AuroraLand, at: &AuroraAt) -> Aurora {
        if !at.night_sky {
            return NO_AURORA;
        }
        let Some(lat) = self.aurora_latitude(land, at.px, at.py) else { return NO_AURORA };
        let weight = (dials::SOUTH + (1.0 - dials::SOUTH) * lat)
            * aurora_clear(at.cover, at.decks)
            * aurora_night_strength(at.sky_minutes);
        Aurora {
            weight: if weight.is_finite() { weight } else { 0.0 },
            hang: dials::HANG_SOUTH * (1.0 - lat) + dials::HANG_NORTH * lat,
        }
    }

    /// `auroraTarget(at)`: the sky's own aurora times the dark at its minute of the day.
    pub fn aurora_target(&mut self, land: &dyn AuroraLand, at: &AuroraAt) -> Aurora {
        let sky = self.aurora_sky(land, at);
        let dark = aurora_dark(at.minute_of_day);
        if sky.weight > 0.0 && dark > 0.0 {
            Aurora { weight: sky.weight * dark, hang: sky.hang }
        } else {
            NO_AURORA
        }
    }
}
