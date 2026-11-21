//! Where a start past the Bay stands now (src/scenes/bootStartHost.js farPixelOf): by its map id (the registry's
//! place, a country place's own pixel, an isle's centre), else by name in its region. The boot's waits and the Bay's
//! guard are wiring.

use dfo_events::starfall::sites::REGION_NAMES;
use dfo_travel::world::in_bay;

/// A registry place as farPixelOf reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct FarPlace {
    pub map_id: i64,
    pub px: i64,
    pub py: i64,
    pub name: String,
    pub region: usize,
}

/// farPixelOf: `places` the registry in its listed order (None: no registry yet); `country` world/tamrielCountry.js
/// countryPixelOfId, `isle` world/etherPlaces.js etherPlacePixelOfId.
pub fn far_pixel_of(
    id: Option<i64>,
    region: &str,
    loc: &str,
    places: Option<&[FarPlace]>,
    country: impl Fn(i64) -> Option<(i64, i64)>,
    isle: impl Fn(i64) -> Option<(i64, i64)>,
) -> Option<(i64, i64)> {
    let all = places.unwrap_or(&[]);
    if let Some(id) = id {
        if let Some(p) = places.and_then(|ps| ps.iter().find(|p| p.map_id == id)) {
            return Some((p.px, p.py));
        }
        if let Some(c) = country(id) {
            let at = places.and_then(|ps| ps.iter().find(|p| (p.px, p.py) == c)).map_or(-1, |p| p.map_id);
            if at == id {
                return Some(c);
            }
        }
        if let Some(i) = isle(id) {
            return Some(i);
        }
    }
    all.iter()
        .find(|p| {
            !in_bay(p.px as f64, p.py as f64)
                && p.name == loc
                && REGION_NAMES.get(p.region).is_some_and(|r| *r == region)
        })
        .map(|p| (p.px, p.py))
}
