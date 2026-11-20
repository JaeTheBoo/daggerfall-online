//! The dungeons the game server builds with no MAPS.BSA row (`src/net/madeDungeonIds.js`): spawns on the Bay and past
//! it, lairs, capitals' castles, the undercroft, the Ocean Holes' abysses. TAMRIEL-WIDE: the lanes past the Bay key a
//! pixel by its world key (the low 19 bits under the 0x80000 flag), never by the Bay's ids.

use crate::js::is_safe_integer;

/// `SPAWN_BAY_LANE`.
pub const SPAWN_BAY_LANE: f64 = 1.0;
// BAY-OWN: a Bay spawn keeps getMapPixelID's `y * 1000 + x` in its low 20 bits, the Bay's own ids.
const BAY_PIXEL_IDS: f64 = 500_000.0;
const LANE: f64 = 1_048_576.0;
const WORLD_FLAG: f64 = 524_288.0;
/// `SPAWN_WORLD_STEPS`.
pub const SPAWN_WORLD_STEPS: [f64; 2] = [896.0, 1408.0];
/// `LAIR_STEP`.
pub const LAIR_STEP: f64 = 832.0;
// shortcut: private copy of src/world/capitalLane.js:CAPITAL_LANE, dedupe at merge.
const CAPITAL_LANE: f64 = 833.0;
const CAPITAL_FLAG: f64 = 524_288.0;
/// `CASTLE_CAPITALS`.
pub const CASTLE_CAPITALS: f64 = 7.0;
/// `UNDERCROFT_ID`.
pub const UNDERCROFT_ID: f64 = 211_207.0;
/// `ABYSS_BAY_LANE`.
pub const ABYSS_BAY_LANE: f64 = 1536.0;
/// `ABYSS_WORLD_STEPS`.
pub const ABYSS_WORLD_STEPS: [f64; 2] = [1536.0, 2048.0];

fn in_range(id: f64) -> bool {
    is_safe_integer(id) && id > 0.0 && id <= 4_294_967_295.0
}

/// `isSpawnBayId(id)`.
pub fn is_spawn_bay_id(id: f64) -> bool {
    in_range(id) && (id / LANE).floor() == SPAWN_BAY_LANE && id % LANE < BAY_PIXEL_IDS
}

/// `spawnBayPixel(id)`: the Bay pixel `[px, py]` a spawn's id names.
pub fn spawn_bay_pixel(id: f64) -> Option<[f64; 2]> {
    if !is_spawn_bay_id(id) {
        return None;
    }
    let low = id % LANE;
    // BAY-OWN: the Bay's own `y * 1000 + x`.
    Some([low % 1000.0, (low / 1000.0).floor()])
}

/// `isSpawnWorldId(id)`.
pub fn is_spawn_world_id(id: f64) -> bool {
    if !in_range(id) || id % LANE < WORLD_FLAG {
        return false;
    }
    let step = (id / LANE).floor();
    (SPAWN_WORLD_STEPS[0]..SPAWN_WORLD_STEPS[1]).contains(&step)
}

/// `lairCellOfId(id)`: the lair cell whose map id `id` is.
pub fn lair_cell_of_id(id: f64) -> Option<f64> {
    if !in_range(id) || (id / LANE).floor() != LAIR_STEP {
        return None;
    }
    let low = id % LANE;
    (low >= WORLD_FLAG).then_some(low - WORLD_FLAG)
}

/// `capitalOfCastleId(id)`: the capital ordinal whose castle map id `id` is.
pub fn capital_of_castle_id(id: f64) -> Option<f64> {
    if !in_range(id) || (id / LANE).floor() != CAPITAL_LANE {
        return None;
    }
    let k = id % LANE - CAPITAL_FLAG;
    (0.0..CASTLE_CAPITALS).contains(&k).then_some(k)
}

/// `isAbyssId(id)`: an Ocean Hole's abyss, in the Bay or past it.
pub fn is_abyss_id(id: f64) -> bool {
    if !in_range(id) {
        return false;
    }
    let step = (id / LANE).floor();
    let low = id % LANE;
    (step == ABYSS_BAY_LANE && low < BAY_PIXEL_IDS)
        || (low >= WORLD_FLAG && (ABYSS_WORLD_STEPS[0]..ABYSS_WORLD_STEPS[1]).contains(&step))
}

/// `madeDungeonId(id)`: the game server builds this dungeon though MAPS.BSA has no row for it.
pub fn made_dungeon_id(id: f64) -> bool {
    is_spawn_bay_id(id)
        || is_spawn_world_id(id)
        || lair_cell_of_id(id).is_some()
        || capital_of_castle_id(id).is_some()
        || id == UNDERCROFT_ID
        || is_abyss_id(id)
}

/// `madeDungeonWhole(id)`: a castle and the undercroft never shrink.
pub fn made_dungeon_whole(id: f64) -> bool {
    capital_of_castle_id(id).is_some() || id == UNDERCROFT_ID
}

/// `madeDungeonBorrowed(id)`: an abyss borrows a MAPS.BSA dungeon's size.
pub fn made_dungeon_borrowed(id: f64) -> bool {
    is_abyss_id(id)
}
