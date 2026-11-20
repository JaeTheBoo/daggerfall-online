//! The Bay's places as the world registry's rows (`// src/world/worldWide/bayPlaces.js`): MAPS.BSA's base rows, each
//! at its own longitude and latitude's pixel, its region its area, its port Travel Options' own word.

use serde::Serialize;

/// The registry's name for the Bay's own places.
pub const BAY_SOURCE: &str = "bay";

/// A MAPS.BSA location as the rows read it (MapsFile.getLocation's fields).
#[derive(Clone, Debug, PartialEq)]
pub struct BayLoc {
    pub map_id: f64,
    pub longitude: f64,
    pub latitude: f64,
    pub location_type: f64,
    /// None where the map table has no dungeon type.
    pub dungeon_type: Option<f64>,
    pub name: String,
    pub region_index: f64,
    /// The exterior's block grid, None where there is no exterior data.
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub has_dungeon: bool,
}

/// A registry row (worldPlaces.js PlaceRow), the fields the Bay's rows and the rows past it set.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaceRow {
    pub map_id: u32,
    pub name: String,
    pub px: f64,
    pub py: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<f64>,
    #[serde(rename = "type")]
    pub kind: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<f64>,
    pub w: f64,
    pub h: f64,
    pub port: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dungeon_type: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_dungeon: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<f64>,
}

/// MapsFile.LongitudeLatitudeToMapPixel (`longitudeLatitudeToMapPixel`): `x` longitude / 128, `y` 499 less
/// latitude / 128, each truncated.
pub fn longitude_latitude_to_map_pixel(longitude: f64, latitude: f64) -> (f64, f64) {
    ((longitude / 128.0).trunc(), 499.0 - (latitude / 128.0).trunc())
}

/// The Bay's rows (`bayPlaceRows`). `has_port` is Travel Options' list.
pub fn bay_place_rows(locs: &[BayLoc], has_port: impl Fn(f64) -> bool) -> Vec<PlaceRow> {
    locs.iter()
        .map(|loc| {
            let (px, py) = longitude_latitude_to_map_pixel(loc.longitude, loc.latitude);
            PlaceRow {
                map_id: dfo_js::to_uint32(loc.map_id),
                name: loc.name.clone(),
                px,
                py,
                area: None,
                kind: loc.location_type,
                region: Some(loc.region_index),
                w: dfo_motor::jsmath::max(1.0, loc.width.unwrap_or(1.0)),
                h: dfo_motor::jsmath::max(1.0, loc.height.unwrap_or(1.0)),
                port: has_port(loc.map_id),
                dungeon_type: Some(loc.dungeon_type.unwrap_or(0.0)),
                has_dungeon: Some(loc.has_dungeon),
                location: None,
            }
        })
        .collect()
}
