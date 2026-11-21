//! src/world/placeIds.js and the ids of src/world/etherPlaces.js: whether a map id names a place the port made (past the
//! Bay or past the Veil), and an isle's place's id and location index. The isles themselves (which cell holds a port
//! or a ruin) are dfo-terrain's ether map; the templates and the cloned location are the scene's.

/// The Bay's pixel ids: getMapPixelID's ceiling (1000 x 500).
pub const BAY_PIXEL_IDS: u32 = 1000 * 500;
/// The isles' places' lane in an id's high 12 bits, and the first low number an isle's place takes.
pub const ETHER_PLACE_SALT: u32 = 0xe7;
pub const ETHER_PLACE_BASE: u32 = 500000;
/// The region the Eltheric Ocean answers for.
pub const ETHER_REGION: u32 = 19;
/// The isles' cells across (src/world/ethericSea.js CELLS_W).
pub const ETHER_CELLS_W: u32 = 806;

/// Is a map id a place the port made: its low 20 bits past the Bay's pixel ids? `id` is read `>>> 0`.
pub fn is_made_place_id(id: f64) -> bool {
    (crate::js::to_u32(id) & 0xfffff) >= BAY_PIXEL_IDS
}

/// An isle's place's map id from its cell.
pub fn ether_place_id(cx: u32, cy: u32) -> u32 {
    (ETHER_PLACE_SALT << 20) | (ETHER_PLACE_BASE.wrapping_add(cy.wrapping_mul(ETHER_CELLS_W)).wrapping_add(cx))
}

/// An isle's place's location index: its own negative, never a spawn's -1.
pub fn ether_location_index(cx: u32, cy: u32) -> i64 {
    -(1000 + i64::from(cy) * i64::from(ETHER_CELLS_W) + i64::from(cx))
}

/// Is a map id an isle's place's?
pub fn is_ether_place_id(id: f64) -> bool {
    let v = crate::js::to_u32(id);
    (v >> 20) & 0xfff == ETHER_PLACE_SALT && (v & 0xfffff) >= ETHER_PLACE_BASE
}

/// The cell `(cx, cy)` an isle's place's id names; `None` for any other id. Whether that cell's isle stands a
/// place is the ether map's (etherPlacePixelOfId).
pub fn ether_place_cell_of_id(id: f64) -> Option<(u32, u32)> {
    if !is_ether_place_id(id) {
        return None;
    }
    let n = (crate::js::to_u32(id) & 0xfffff) - ETHER_PLACE_BASE;
    Some((n % ETHER_CELLS_W, n / ETHER_CELLS_W))
}
