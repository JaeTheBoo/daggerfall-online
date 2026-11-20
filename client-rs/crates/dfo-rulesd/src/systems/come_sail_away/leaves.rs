//! `src/systems/comeSailAway/comeSailAwayHulls.js` VARIANT_NAMES and `src/systems/comeSailAway/peaceWay.js` peaceWayOf: what dfo-sea's boat leaves out.

use dfo_sea::boat::PEACE_WAY;

/// `VARIANT_NAMES`: a hull's variants' numerals.
pub const VARIANT_NAMES: [&str; 10] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];

/// `peaceWayOf({ enemies, boarding, aiming })`: her way out of a fight (PEACE_WAY), else 1.
pub fn peace_way_of(enemies: bool, boarding: bool, aiming: bool) -> f64 {
    if enemies || boarding || aiming {
        1.0
    } else {
        PEACE_WAY
    }
}
