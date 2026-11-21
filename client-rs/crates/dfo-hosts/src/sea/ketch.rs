//! The Sky-Ketch stations on this screen (src/scenes/ketch/ketchStations.js): where each province's ketch keeps station, at
//! its crown city, and whether this screen frames her ship. The voyages' clock and which theatres keep a station are
//! dfo-events' `ketch::law`.

use dfo_events::ketch::law::{ketch_station_ok, KT_STATION_CITIES};

/// How near a station's city (map pixels, either way) this screen frames her ship: as far as she flies from her station
/// (12,500 m over 819.2 m a pixel, rounded up) and a pixel more.
pub const KT_STATION_REACH_PX: i32 = 17;
/// A station's city's middle within its pixel past the Bay (metres east and north of its south-west corner).
pub const KT_STATION_MIDDLE: f64 = 819.2 / 2.0;
/// The Bay's crown stations by theatre: Daggerfall (High Rock, 0) and Sentinel (Hammerfell, 2), their map pixels.
pub const KT_BAY_STATION_PIXELS: [(u32, (i32, i32)); 2] = [(0, (207, 213)), (2, (397, 343))];

/// The map pixel of theatre `theatre`'s station city (`ketchStationPixel`): a Bay crown's own; past the Bay the place
/// of its seat's name in its province, which `stood(city, theatre)` finds among the places past the Bay standing now
/// (None while they do not stand). None for a theatre with no station.
pub fn ketch_station_pixel(theatre: u32, stood: impl Fn(&str, u32) -> Option<(i32, i32)>) -> Option<(i32, i32)> {
    if !ketch_station_ok(theatre as f64) {
        return None;
    }
    if let Some((_, px)) = KT_BAY_STATION_PIXELS.iter().find(|(t, _)| *t == theatre) {
        return Some(*px);
    }
    let city = KT_STATION_CITIES.get(theatre as usize).copied().flatten()?;
    stood(city, theatre)
}

/// Whether map pixel (px, py) is within [`KT_STATION_REACH_PX`] of theatre `theatre`'s station city.
pub fn ketch_station_near(theatre: u32, px: i32, py: i32, stood: impl Fn(&str, u32) -> Option<(i32, i32)>) -> bool {
    ketch_station_pixel(theatre, stood).is_some_and(|s| (s.0 - px).abs().max((s.1 - py).abs()) <= KT_STATION_REACH_PX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bay_crowns_and_provinces() {
        let none = |_: &str, _: u32| None;
        assert_eq!(ketch_station_pixel(0, none), Some((207, 213)));
        assert!(ketch_station_near(2, 397 + 17, 343 - 17, none));
        assert!(!ketch_station_near(2, 397 + 18, 343, none));
        // a theatre past the Bay: its seat's place among the stood places
        let past = (0..9u32).find(|t| ketch_station_ok(*t as f64) && *t != 0 && *t != 2);
        if let Some(t) = past {
            assert_eq!(ketch_station_pixel(t, none), None);
            assert_eq!(ketch_station_pixel(t, |_, _| Some((-40, 900))), Some((-40, 900)));
        }
        assert_eq!(ketch_station_pixel(99, |_, _| Some((1, 1))), None);
    }
}
