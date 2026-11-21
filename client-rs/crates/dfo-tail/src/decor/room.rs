//! The room's keys and the decorator's words (`src/scenes/decor/decorRoom.js`, `src/scenes/decor/decorTool.js`): the parts of the
//! scene's decor that are rules, not drawing.

use crate::js::to_uint32;

/// `decorKeyOf(id)`: a placed piece's activation key.
pub fn decor_key_of(id: &str) -> String {
    format!("decor:{id}")
}
/// `decorIdOfKey(key)`: the piece's id a key names, or None.
pub fn decor_id_of_key(key: &str) -> Option<&str> {
    key.strip_prefix("decor:")
}
/// `decorListKey(mapId, buildingKey, seat)`: the three a room's list is asked with.
pub fn decor_list_key(map_id: f64, building_key: f64, seat: bool) -> String {
    format!("{}:{}:{}", to_uint32(map_id), to_uint32(building_key), u8::from(seat))
}
/// `DECOR_LIST_RETRY_MS` and its most: a room's list asked again, twice as long each time.
pub const DECOR_LIST_RETRY_MS: f64 = 2_000.0;
pub const DECOR_LIST_RETRY_MAX_MS: f64 = 30_000.0;
/// The decorator's lines.
pub const DECOR_STATION_UNKEPT: &str = "Your home cannot hold a station yet. Nothing was paid.";
pub const DECOR_STATION_GOLD_WENT: &str = "Your gold ran short while the station was being made. Nothing was paid.";
pub const DECOR_MOUNT_NO_SURFACE: &str = "Look at a wall to hang it on.";
pub const DECOR_DOOR_FINDING: &str = "Finding the doorways...";
pub const DECOR_DOOR_NONE: &str = "This house has no open doorway for a door.";
pub const DECOR_DOOR_TOO_WIDE: &str = "The free doorways here are too wide for this door to close.";
/// `decorDoorAimLine(n)`.
pub fn decor_door_aim_line(n: f64) -> String {
    format!(
        "Look at a marked doorway to hang the door ({} free). Turn to swing it the other way.",
        super::val::num_str(n)
    )
}
/// `DECOR_DEFAULT_LIGHT`: a light a piece is given.
pub const DECOR_DEFAULT_LIGHT_COLOR: [f64; 3] = [1.0, 0.85, 0.6];
pub const DECOR_DEFAULT_LIGHT_RANGE: f64 = 6.0;
pub const DECOR_DEFAULT_LIGHT_INTENSITY: f64 = 1.0;
