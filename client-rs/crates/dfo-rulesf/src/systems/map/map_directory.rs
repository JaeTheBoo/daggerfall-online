//! The map directory (`src/systems/map/mapDirectory.js`, DFU ContentReader's mapDict): one summary per location
//! keyed by its MAPS.BSA map pixel id, the first of two colliding ids kept, and the per-pixel lookups the travel map
//! asks. The key is MapsFile's own pixel id over the Bay's 1000 x 500 map: the directory is the Bay's data (the
//! places past the Bay are dfo-intent `worldPlaces`).

use std::collections::HashMap;

use dfo_assets::maps::{Region, MAX_MAP_PIXEL_X, MAX_MAP_PIXEL_Y};

/// One location's summary (ContentReader.MapSummary).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapSummary {
    /// `mapId & 0x000fffff`: the map pixel id.
    pub id: i32,
    pub map_id: i32,
    pub region_index: usize,
    pub map_index: usize,
    pub location_type: u32,
    pub dungeon_type: u8,
    pub discovered: bool,
}

/// `buildMapDict(maps)`: every region's map table walked in order; a colliding id is dropped, the first kept.
/// `region(i)` answers None for a region that does not read.
pub fn build_map_dict<'r>(
    region_count: usize,
    region: impl Fn(usize) -> Option<&'r Region>,
) -> HashMap<i32, MapSummary> {
    let mut dict = HashMap::new();
    for r in 0..region_count {
        let Some(reg) = region(r) else { continue };
        for location in 0..reg.location_count as usize {
            let Some(t) = reg.map_table.get(location) else { continue };
            let s = MapSummary {
                id: t.map_id & 0x000f_ffff,
                map_id: t.map_id,
                region_index: r,
                map_index: location,
                location_type: t.location_type,
                dungeon_type: t.dungeon_type,
                discovered: t.discovered,
            };
            dict.entry(s.id).or_insert(s);
        }
    }
    dict
}

/// An integer pixel on the Bay's map.
fn on_map(x: f64, y: f64) -> Option<i32> {
    let ok = x.fract() == 0.0
        && y.fract() == 0.0
        && x >= 0.0
        && y >= 0.0
        && x < f64::from(MAX_MAP_PIXEL_X)
        && y < f64::from(MAX_MAP_PIXEL_Y);
    // BAY-OWN: MapsFile's own pixel id (DFU's GetMapPixelID), the directory's key.
    ok.then(|| y as i32 * 1000 + x as i32)
}

/// `locationSummaryAt(mapDict, x, y)`.
pub fn location_summary_at(dict: &HashMap<i32, MapSummary>, x: f64, y: f64) -> Option<&MapSummary> {
    on_map(x, y).and_then(|id| dict.get(&id))
}

/// `hasLocation(mapDict, x, y)`.
pub fn has_location(dict: &HashMap<i32, MapSummary>, x: f64, y: f64) -> bool {
    location_summary_at(dict, x, y).is_some()
}
