//! A revenant lair's door (`src/scenes/lairHost.js`, its rule part): whether a place's blocks hold a dungeon's
//! entrance, and the nearest enterable dungeon within a rumor's reach of a world pixel. The host's reading of the
//! map (the place's layout, its dungeons and regions) is the caller's.

use serde_json::{json, Value};

use super::feud::RUMOR_PX;
use super::js::{get, slice_units};

/// `LAIR_MEND_PX`: how far a lost lair is looked for again, in world pixels either way.
pub const LAIR_MEND_PX: f64 = RUMOR_PX;

/// `worldPixelOk(v)` (`src/net/wire.js`): a world pixel's coordinate, Tamriel-wide.
pub fn world_pixel_ok(v: f64) -> bool {
    v.trunc() == v && v.abs() < dfo_sea::acts::WORLD_PIXEL_BOUND as f64
}

/// `blocksPlaceEntrance(blocks, entranceOf, enhanced)`: `Some(true)` where a model of the blocks is a dungeon's
/// entrance, `None` where one could not be read and none was, else `Some(false)`. `entrance_of` answers for a
/// model's `modelIdNum`; an enhanced-only model counts only when `enhanced`.
pub fn blocks_place_entrance(
    blocks: Option<&Value>,
    entrance_of: &dyn Fn(Option<&Value>) -> Option<bool>,
    enhanced: bool,
) -> Option<bool> {
    let mut unread = false;
    for b in blocks.and_then(Value::as_array).into_iter().flatten() {
        for m in get(get(Some(b), "layout"), "models").and_then(Value::as_array).into_iter().flatten() {
            if super::js::truthy(get(Some(m), "enhancedOnly")) && !enhanced {
                continue;
            }
            match entrance_of(get(Some(m), "modelIdNum")) {
                Some(true) => return Some(true),
                None => unread = true,
                Some(false) => {}
            }
        }
    }
    if unread {
        None
    } else {
        Some(false)
    }
}

/// The door's `nearest(px, py)`: the closest enterable dungeon (Chebyshev rings out to `LAIR_MEND_PX`, the first
/// found at the least ring, scanned row by row) as a lair, else `None`. `dungeon_at` names the dungeon at a pixel,
/// `enterable` is the door's test and `region_at` its region.
pub fn nearest_lair_door(
    px: f64,
    py: f64,
    dungeon_at: &dyn Fn(f64, f64) -> Option<String>,
    enterable: &dyn Fn(f64, f64) -> bool,
    region_at: &dyn Fn(f64, f64) -> Value,
) -> Option<Value> {
    let r = LAIR_MEND_PX as i64;
    let mut best = None;
    let mut best_d = f64::INFINITY;
    for dy in -r..=r {
        for dx in -r..=r {
            let d = dx.abs().max(dy.abs()) as f64;
            let (x, y) = (px + dx as f64, py + dy as f64);
            if d == 0.0 || d >= best_d || !world_pixel_ok(x) || !world_pixel_ok(y) {
                continue;
            }
            let Some(name) = dungeon_at(x, y).filter(|n| !n.is_empty()) else { continue };
            if !enterable(x, y) {
                continue;
            }
            let name = slice_units(&name, 80);
            best = Some(
                json!({ "px": super::js::num(x), "py": super::js::num(y), "name": name, "region": region_at(x, y) }),
            );
            best_d = d;
        }
    }
    best
}
