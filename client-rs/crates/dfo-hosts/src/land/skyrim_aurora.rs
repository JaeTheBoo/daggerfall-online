//! When and where the night sky wears an aurora (src/world/tamriel/skyrimAurora.js): the night's roll and swell, the
//! dark by the sun's depth, the cloud cover's veil, and Skyrim's latitude from the land past the Bay. The land is read
//! through [`AuroraLand`] (dfo-terrain's trace law and fit, `tamrielLand.js provinceKeyAt` and `tamrielFrame.js
//! bayToPicture`), so this file stays pure but for the two caches the JS keeps (Skyrim's rows, the last sea pixel).

use crate::clock::{day_fraction, MINUTES_PER_DAY};
use dfo_terrain::tamriel_land::{PICTURE_H, PICTURE_W};

/// skyrimAurora.js AURORA_DIALS.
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
/// skyrimAurora.js AURORA_NIGHTS: (share, from, to).
pub const AURORA_NIGHTS: [(f64, f64, f64); 3] = [(0.2, 0.3, 0.5), (0.55, 0.6, 0.85), (0.25, 0.9, 1.0)];

/// The land past the Bay as the aurora reads it.
pub trait AuroraLand {
    /// tamrielLand.js provinceKeyAt: the province under a picture point, None at sea.
    fn province_key_at(&self, x: f64, y: f64) -> Option<&str>;
    /// tamrielFrame.js bayToPicture.
    fn bay_to_picture(&self, x: f64, y: f64) -> (f64, f64);
    /// tamrielLand.js tamrielLandVersion: changes when the trace lands.
    fn version(&self) -> u64;
}

/// src/systems/mathf.js smoothstep.
pub fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// auroraRoll: a whole number's roll in [0, 1), salted.
pub fn aurora_roll(n: f64, salt: f64) -> f64 {
    dfo_js::hash32(&[n, salt]) as f64 / 4294967296.0
}

/// auroraNight: the night a sky minute belongs to, changing at noon.
pub fn aurora_night(sky_minutes: f64) -> f64 {
    let d = MINUTES_PER_DAY as f64;
    ((sky_minutes + d / 2.0) / d).floor()
}

/// auroraNightBase: a night's own strength.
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

/// auroraNightStrength: the night's strength swelling slowly through it.
pub fn aurora_night_strength(sky_minutes: f64) -> f64 {
    use std::f64::consts::PI;
    let night = aurora_night(sky_minutes);
    let phase = 2.0 * PI * aurora_roll(night, 0x5e11 as f64);
    aurora_night_base(night)
        * (1.0 - SWELL + SWELL * 0.5 * (1.0 + ((2.0 * PI * sky_minutes) / SWELL_MINUTES + phase).sin()))
}

/// auroraDark: how dark it is for the aurora at a minute of the day, by the sun's depth.
pub fn aurora_dark(minute_of_day: f64) -> f64 {
    let elev = (std::f64::consts::PI * day_fraction(minute_of_day)).sin().asin().to_degrees();
    let dark = smoothstep(SUN_FROM, SUN_FULL, elev);
    if dark.is_finite() {
        dark
    } else {
        0.0
    }
}

/// auroraClear: how much of the aurora the cloud cover leaves (`decks`: the sky's own cloud decks).
pub fn aurora_clear(cover: f64, decks: bool) -> f64 {
    let c = if cover.is_finite() { cover } else { 1.0 };
    if decks {
        1.0 - smoothstep(DECKS_FROM, DECKS_GONE, c)
    } else {
        1.0 - smoothstep(COVER_FROM, COVER_GONE, c)
    }
}

/// src/render/enhancedSky.js WEATHER_SKY's cover by the weather word (sunny for an unknown or empty one).
pub fn weather_cover(weather: &str) -> f64 {
    match weather {
        "cloudy" => 0.55,
        "overcast" => 0.94,
        "fog" => 0.98,
        "rain" => 0.97,
        "snow" => 0.95,
        "thunder" => 1.0,
        "sandstorm" => 0.9,
        "ashfall" => 0.96,
        _ => 0.32,
    }
}

/// The aurora's reading of the land, with the JS's two caches.
#[derive(Clone, Debug, Default)]
pub struct AuroraPlace {
    rows: Option<(u64, f64, f64)>,
    sea: Option<((i32, i32), u64, Option<bool>)>,
}

impl AuroraPlace {
    /// skyrimRows: Skyrim's [north, south] picture rows on the land in use.
    pub fn skyrim_rows(&mut self, land: &dyn AuroraLand) -> (f64, f64) {
        let v = land.version();
        if let Some((rv, n, s)) = self.rows {
            if rv == v {
                return (n, s);
            }
        }
        let has = |y: f64| {
            let mut x = 0.25;
            while x < PICTURE_W as f64 {
                if land.province_key_at(x, y) == Some("Skyrim") {
                    return true;
                }
                x += 0.5;
            }
            false
        };
        let (mut north, mut south) = (0.25, PICTURE_H as f64 - 0.25);
        while north < PICTURE_H as f64 && !has(north) {
            north += 0.5;
        }
        while south > north && !has(south) {
            south -= 0.5;
        }
        let south = south.max(north + 1.0);
        self.rows = Some((v, north, south));
        (north, south)
    }

    /// seaTheatre, asked only whether the nearest land within the reach is Skyrim (None: no land).
    fn sea_is_skyrim(&mut self, land: &dyn AuroraLand, px: i32, py: i32) -> Option<bool> {
        let v = land.version();
        if let Some((k, sv, t)) = self.sea {
            if k == (px, py) && sv == v {
                return t;
            }
        }
        let (cx, cy) = land.bay_to_picture(px as f64 + 0.5, py as f64 + 0.5);
        let mut found = None;
        let mut r = 0.5;
        'rings: while r <= SEA_REACH {
            let mut i = -r;
            while i <= r {
                for (x, y) in [(cx + i, cy - r), (cx + i, cy + r), (cx - r, cy + i), (cx + r, cy + i)] {
                    if let Some(k) = land.province_key_at(x, y) {
                        found = Some(k == "Skyrim");
                        break 'rings;
                    }
                }
                i += 0.5;
            }
            r += 0.5;
        }
        self.sea = Some(((px, py), v, found));
        found
    }

    /// auroraLatitude: 0 at Skyrim's south edge, 1 on its north coast, None past Skyrim's sky.
    pub fn latitude(&mut self, land: &dyn AuroraLand, px: i32, py: i32) -> Option<f64> {
        if !dfo_terrain::in_world_grid(px, py) || dfo_terrain::in_bay(px, py) {
            return None;
        }
        let (x, y) = land.bay_to_picture(px as f64 + 0.5, py as f64 + 0.5);
        let skyrim = match land.province_key_at(x, y) {
            Some(k) => k == "Skyrim",
            None => self.sea_is_skyrim(land, px, py) == Some(true),
        };
        if !skyrim {
            return None;
        }
        let (north, south) = self.skyrim_rows(land);
        Some(((south - y) / (south - north)).clamp(0.0, 1.0))
    }

    /// auroraSky: the sky's own aurora at a place, before the dark: (weight, hang).
    #[allow(clippy::too_many_arguments)]
    pub fn sky(
        &mut self,
        land: &dyn AuroraLand,
        px: i32,
        py: i32,
        sky_minutes: f64,
        cover: f64,
        night_sky: bool,
        decks: bool,
    ) -> (f64, f64) {
        if !night_sky {
            return (0.0, HANG_NORTH);
        }
        let Some(lat) = self.latitude(land, px, py) else { return (0.0, HANG_NORTH) };
        let w = (SOUTH + (1.0 - SOUTH) * lat) * aurora_clear(cover, decks) * aurora_night_strength(sky_minutes);
        (if w.is_finite() { w } else { 0.0 }, HANG_SOUTH * (1.0 - lat) + HANG_NORTH * lat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A land of Skyrim's rows 20..40 across the picture, the Bay's pixels mapped one to one.
    struct Strip;
    impl AuroraLand for Strip {
        fn province_key_at(&self, _x: f64, y: f64) -> Option<&str> {
            (20.0..=40.0).contains(&y).then_some("Skyrim")
        }
        fn bay_to_picture(&self, x: f64, y: f64) -> (f64, f64) {
            (x / 10.0, y / 10.0)
        }
        fn version(&self) -> u64 {
            1
        }
    }

    #[test]
    fn the_dark_and_the_cover() {
        assert_eq!(aurora_dark(12.0 * 60.0), 0.0); // noon
        assert!((aurora_dark(0.0) - 1.0).abs() < 1e-9); // midnight: the sun far under
        assert_eq!(aurora_clear(0.32, false), 1.0);
        assert_eq!(aurora_clear(0.94, false), 0.0);
        assert_eq!(aurora_clear(f64::NAN, true), 0.0);
        assert_eq!(weather_cover(""), 0.32);
    }

    #[test]
    fn nights_change_at_noon_and_stay_in_their_tiers() {
        assert_eq!(aurora_night(719.0), 0.0);
        assert_eq!(aurora_night(720.0), 1.0);
        for n in 0..200 {
            let b = aurora_night_base(n as f64);
            assert!((0.3..=1.0).contains(&b), "{b}");
            let s = aurora_night_strength(n as f64 * 1440.0 + 60.0);
            assert!(s <= b + 1e-12 && s >= b * (1.0 - SWELL) - 1e-12);
        }
    }

    #[test]
    fn latitude_runs_south_to_north_and_the_bay_has_none() {
        let mut p = AuroraPlace::default();
        assert_eq!(p.latitude(&Strip, 10, 10), None); // the Bay
        let lat = |p: &mut AuroraPlace, py| p.latitude(&Strip, 1500, py).unwrap();
        assert!(lat(&mut p, 395) < 0.05);
        assert!(lat(&mut p, 205) > 0.95);
        assert_eq!(p.latitude(&Strip, 1500, 1000), None); // far south, the nearest land past the reach
                                                          // at sea just north of the coast: the nearest land's sky
        assert_eq!(p.latitude(&Strip, 1500, 195), Some(1.0));
        let (w, hang) = p.sky(&Strip, 1500, 205, 0.0, 0.32, true, false);
        assert!(w > 0.0 && hang < 0.6);
        assert_eq!(p.sky(&Strip, 1500, 205, 0.0, 0.32, false, false).0, 0.0);
    }
}
