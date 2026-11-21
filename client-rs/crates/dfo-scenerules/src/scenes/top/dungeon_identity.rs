//! A dungeon as the professions name it (`src/scenes/dungeonIdentity.js`): its key, and the ground its abyss's pit stands on.
//! A Bay id keeps DFU's 20-bit mask; a place the port made is keyed by its whole id, so two abysses past the Bay
//! never share one vein's witnesses.

use dfo_travel::world::{world_pixel_of_key, WORLD_PIXEL_KEYS};
use serde_json::{json, Value};

use crate::js::{is_safe_integer, to_int32, to_uint32};

/// worldLanes.js `SPAWN_WORLD_LANE`: a spawned dungeon past the Bay.
pub const SPAWN_WORLD_LANE: u32 = 0x380;
/// worldLanes.js `ABYSS_WORLD_LANE`: an Ocean Hole's abyss past the Bay.
pub const ABYSS_WORLD_LANE: u32 = 0x600;
/// worldLanes.js `WORLD_LANE_RUN`: how many 12-bit lanes a world lane runs.
pub const WORLD_LANE_RUN: u32 = (WORLD_PIXEL_KEYS / 0x80000) as u32;
const LANE_FLAG: u32 = 0x80000;
const LANE_LOW: u32 = 0x7ffff;
/// src/world/placeIds.js `BAY_PIXEL_IDS`: the Bay's 1000 x 500 pixel ids. BAY-OWN: only the Bay's ids sit under it.
const BAY_PIXEL_IDS: i32 = 500_000;

/// worldLanes.js `worldLaneOf`: the lane a map id is in, or None for any other id.
pub fn world_lane_of(id: f64) -> Option<u32> {
    if !is_safe_integer(id) || id < 0.0 || id > f64::from(u32::MAX) {
        return None;
    }
    let v = id as u32;
    if v & LANE_FLAG == 0 {
        return None;
    }
    let step = (v >> 20) & 0xfff;
    [SPAWN_WORLD_LANE, ABYSS_WORLD_LANE].into_iter().find(|&lane| step >= lane && step < lane + WORLD_LANE_RUN)
}

/// worldLanes.js `worldLanePixel`: the world pixel a lane's id names, or None.
pub fn world_lane_pixel(id: f64) -> Option<[i64; 2]> {
    let lane = world_lane_of(id)?;
    let v = id as u32;
    let key = i64::from(((v >> 20) & 0xfff) - lane) * 0x80000 + i64::from(v & LANE_LOW);
    let (x, y) = world_pixel_of_key(key);
    Some([x, y])
}

/// `dungeonIdOf` (src/systems/discovery.js `discoveryKeyOf`): a Bay id's low 20 bits, any other id whole.
pub fn dungeon_id_of(map_id: f64) -> f64 {
    let low = to_int32(map_id) & 0xfffff;
    if low < BAY_PIXEL_IDS {
        f64::from(low)
    } else {
        f64::from(to_uint32(map_id))
    }
}

/// A pixel's ground as the gathering reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub climate: f64,
    pub region: f64,
}

/// `dungeonIdentity(loc, groundAt)`: `{ id, climate, region }`. An abyss past the Bay names its pit's ground; every
/// other dungeon its location's climate and region (null where none). `None` where `loc` has no map id (the JS throws).
pub fn dungeon_identity(loc: &Value, ground_at: &mut dyn FnMut(i64, i64) -> Option<Ground>) -> Option<Value> {
    let map_id = crate::js::to_number(loc.get("mapTableData")?.get("mapId"));
    let pit = (world_lane_of(map_id) == Some(ABYSS_WORLD_LANE)).then(|| world_lane_pixel(map_id)).flatten();
    let g = pit.and_then(|p| ground_at(p[0], p[1]));
    let or_null = |v: Option<&Value>| v.filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null);
    Some(match g {
        Some(g) => json!({ "id": crate::js::number(dungeon_id_of(map_id)), "climate": g.climate, "region": g.region }),
        None => json!({
            "id": crate::js::number(dungeon_id_of(map_id)),
            "climate": or_null(loc.get("climate").and_then(|c| c.get("worldClimate"))),
            "region": or_null(loc.get("regionIndex")),
        }),
    })
}
