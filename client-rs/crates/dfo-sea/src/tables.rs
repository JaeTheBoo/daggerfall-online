//! The rows the sea's wires name things by. Each is the JS table's order; `tests/wire.rs` holds them to the JS.

/// `src/systems/naval/navalShips.js` SHIP_CLASSES: each class's id and its hull (a row of [`HULL_NAMES`]).
pub const SHIP_CLASSES: [(&str, usize); 17] = [
    ("pirateSloop", 1),
    ("pirateBrig", 2),
    ("pirateGalley", 3),
    ("pirateFlagship", 4),
    ("merchantCoaster", 1),
    ("merchantGalleon", 2),
    ("merchantCarrack", 4),
    ("navyCutter", 2),
    ("navyGalley", 3),
    ("legendWake", 2),
    ("legendQueen", 4),
    ("legendHunger", 3),
    ("legendLantern", 2),
    ("legendRegent", 4),
    ("legendStarless", 4),
    ("fishingSkiff", 0),
    ("fishingSmack", 1),
];
/// `src/systems/naval/navalShips.js` CROWNS, by name.
pub const CROWNS: [&str; 3] = ["Daggerfall", "Wayrest", "Sentinel"];
/// `src/systems/naval/navalPlunder.js` LOT_KEYS.
pub const LOT_KEYS: [&str; 8] = ["S", "E", "Q", "N", "P", "J", "T", "F"];
/// `src/systems/naval/navalPlunder.js` SALVAGE_LOT: the wreckage's lot.
pub const SALVAGE_LOT: &str = "salvage";
/// `src/systems/naval/navalLaw.js` NOTORIETY.max.
pub const NOTORIETY_MAX: f64 = 100.0;
/// `src/systems/naval/navalDirector.js` DENSITY_KEYS: the Ships at sea settings.
pub const DENSITY_KEYS: [&str; 4] = ["off", "few", "some", "many"];
/// `src/formats/mapsTables.js` BAY_REGION_COUNT and CYRODIIL_REGION: the Bay's regions, then the provinces' to 70.
pub const BAY_REGION_COUNT: f64 = 62.0;
pub const CYRODIIL_REGION: f64 = 70.0;
/// `src/world/worldWide/worldGrid.js` BAY_AREA_COUNT and AREA_COUNT.
pub const BAY_AREA_COUNT: f64 = 62.0;
pub const AREA_COUNT: f64 = 467918.0;
/// `src/systems/comeSailAway/comeSailAwayBoat.js` HULL_NAMES and HULL_VARIANT_COUNTS.
pub const HULL_NAMES: [&str; 5] = ["Rowboat", "Large Boat", "Small Ship", "Large Galley", "Carrack"];
pub const HULL_VARIANT_COUNTS: [u32; 5] = [0, 7, 0, 0, 0];
/// `src/systems/naval/navalAI.js` TEMPERS, in their object's order.
pub const TEMPERS: [&str; 4] = ["peaceful", "dutiful", "bold", "wary"];
/// `src/systems/naval/shotKinds.js` SHOT_ORDER (SHOT_CODES is each one's row).
pub const SHOT_ORDER: [&str; 4] = ["round", "grape", "chain", "heated"];
/// `src/net/wire.js` POSE_BOUND, POSE_Y_BOUND and POSE_ABOARD_SLOTS.
pub const POSE_BOUND: f64 = 268435456.0;
pub const POSE_Y_BOUND: f64 = 100000.0;
pub const POSE_ABOARD_SLOTS: usize = 8;

/// A class's row by its id.
pub fn class_row(id: &str) -> Option<usize> {
    SHIP_CLASSES.iter().position(|c| c.0 == id)
}

/// A string's row in a table.
pub fn row_of(table: &[&str], s: &str) -> Option<usize> {
    table.iter().position(|t| *t == s)
}

/// A wire place in the pose's bounds (`inBounds` in src/systems/naval/navalWire.js and src/systems/comeSailAway/comeSailAwayWire.js).
pub fn in_bounds(p: &[f64; 3]) -> bool {
    p[0].abs() <= POSE_BOUND && p[2].abs() <= POSE_BOUND && p[1].abs() <= POSE_Y_BOUND
}
