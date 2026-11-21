//! The tutorial dungeon on the classic start's cell (src/systems/startDungeon.js): which location a death rises in.
//! The cell is the configured `Startup.StartCellX/Y` (109/158 shipped); the Hold is known by its map id.

use serde_json::Value;

/// Privateer's Hold's map id (src/world/dungeon/dungeonTextures.js).
pub const PRIVATEERS_HOLD_MAP_ID: u32 = 187_853_213;
/// The shipped start cell (src/systems/settings/settingsDefaults.js Startup.StartCellX/Y).
pub const DEFAULT_START_CELL: (i64, i64) = (109, 158);
/// HOLD-ONCE's word at a way back into the Hold, refused online.
pub const HOLD_ONCE_TEXT: &str = "You cannot go back into Privateer's Hold.";

/// MapsFile.longitudeLatitudeToMapPixel: `{ x: trunc(lon / 128), y: 499 - trunc(lat / 128) }`. The world map's
/// own longitude and latitude, so a pixel past the Bay answers as it does in the JS.
pub fn longitude_latitude_to_map_pixel(longitude: f64, latitude: f64) -> (f64, f64) {
    ((longitude / 128.0).trunc(), 499.0 - (latitude / 128.0).trunc())
}

/// The map pixel a location's map table stands on, or None (`pixelOf`).
pub fn pixel_of(loc: &Value) -> Option<(f64, f64)> {
    let mt = loc.get("mapTableData")?;
    let lon = mt.get("longitude")?.as_f64()?;
    let lat = mt.get("latitude")?.as_f64()?;
    Some(longitude_latitude_to_map_pixel(lon, lat))
}

/// `isStartCell(px)` against the configured start cell `start`.
pub fn is_start_cell(px: Option<(f64, f64)>, start: (i64, i64)) -> bool {
    px.is_some_and(|(x, y)| x == start.0 as f64 && y == start.1 as f64)
}

/// `isStartDungeon(loc)`: the location stands on the configured start cell.
pub fn is_start_dungeon(loc: &Value, start: (i64, i64)) -> bool {
    is_start_cell(pixel_of(loc), start)
}

/// `isPrivateersHold(loc)`: by its map id (`(mapId ?? 0) >>> 0`).
pub fn is_privateers_hold(loc: &Value) -> bool {
    let id = loc.pointer("/mapTableData/mapId").filter(|v| !v.is_null());
    let n = id.map_or(0.0, |v| crate::js::to_number(Some(v)));
    crate::js::to_uint32(n) == PRIVATEERS_HOLD_MAP_ID
}

/// `risesInStartDungeon(loc, online)`: online the Hold by its map id, offline the configured start cell.
pub fn rises_in_start_dungeon(loc: &Value, online: bool, start: (i64, i64)) -> bool {
    if online {
        is_privateers_hold(loc)
    } else {
        is_start_dungeon(loc, start)
    }
}
