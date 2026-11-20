//! A place's service used where the game server keeps the vitals (`src/net/gsPlaceUses.js` isPlaceCode). The codes
//! (`GS_VIT_PLACES`) are dfo-wire `gs::other`. `setPlaceUseListener` and `placeUsed` are the page's listener.

use dfo_wire::gs::other::GS_VIT_PLACES;

/// `isPlaceCode(code)`: one of the place codes (heal, drink, recharge).
pub fn is_place_code(code: f64) -> bool {
    GS_VIT_PLACES.contains(&code)
}
