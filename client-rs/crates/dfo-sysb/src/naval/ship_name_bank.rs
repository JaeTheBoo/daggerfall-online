//! The waters' people (src/systems/naval/shipNameBank.js): the name bank a ship's captain and hands are named from.
//! Past the Bay the area's people's bank (`nameBankOfArea`, read off the continent's picture) is handed in.

use dfo_travel::world::BAY_AREA_COUNT;

/// Daggerfall's region, the bank for none.
pub const DEFAULT_REGION: usize = 17;

/// `REGION_NAME_BANKS` (src/formats/mapsTables.js): each of the 71 regions' bank, the Bay's then the provinces'.
pub const REGION_NAME_BANKS: [i32; 71] = [
    1, 1, 0, 0, 0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 0, 1, 2, 3, 4, 5, 6, 7, 7,
];

/// The bank of the waters' people (`shipNameBank`): past the Bay the area's (`of_area`), else the region's (17's
/// for none). `area` is -1 for none.
/// `None` where the JS reads `undefined` (a region index between whole numbers).
pub fn ship_name_bank(region_index: f64, area: f64, of_area: &dyn Fn(f64) -> i32) -> Option<i32> {
    if area.is_finite() && area.fract() == 0.0 && area >= BAY_AREA_COUNT as f64 {
        return Some(of_area(area));
    }
    if !(region_index >= 0.0 && region_index < REGION_NAME_BANKS.len() as f64) {
        return Some(REGION_NAME_BANKS[DEFAULT_REGION]);
    }
    (region_index.fract() == 0.0).then(|| REGION_NAME_BANKS[region_index as usize])
}
