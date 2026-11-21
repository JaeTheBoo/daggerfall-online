//! src/world/witchesDecor.js, its rules: which kit a town dresses in for the Witches' Festival (by its climate and its
//! region's people), the side of a house's door its step piece takes (a Hearth Offering stands on the other), and the
//! Wyrd Sister's flat. Placing the pieces (`witchesDressing`, `doorFront`, `offeringSpot`, `dryGround`,
//! `colliderBlocked`) asks the pixel's collider, its door frames and its ground tiles: the drawing host's.

use crate::js::hash32;

/// The Wyrd Sister's flat: FLATS.CFG's mysterious woman.
pub const WYRD_SISTER_FLAT: (u32, u32) = (179, 2);

/// The world's climates the kits read (maps.getClimateIndex).
const DESERT: f64 = 224.0;
const DESERT2: f64 = 225.0;
const MOUNTAIN: f64 = 226.0;
const RAINFOREST: f64 = 227.0;
const SWAMP: f64 = 228.0;
const SUBTROPICAL: f64 = 229.0;
const MOUNTAIN_WOODS: f64 = 230.0;
const HAUNTED_WOODLANDS: f64 = 232.0;

/// The regions whose people are Redguards (src/formats/mapsTables.js REGION_RACES 1; dfo-assets maps.rs holds the whole table).
const REDGUARD_REGIONS: [u32; 28] =
    [0, 1, 7, 8, 10, 11, 14, 20, 22, 25, 28, 29, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 61, 63];

/// A town's kit: 'haunted', 'highland', 'fen', 'redguard' or 'breton'. `None` climate or region reads as none.
pub fn witch_culture(climate_index: Option<f64>, region: Option<f64>) -> &'static str {
    let c = climate_index.unwrap_or(f64::NAN);
    if c == HAUNTED_WOODLANDS {
        return "haunted";
    }
    if c == MOUNTAIN || c == MOUNTAIN_WOODS {
        return "highland";
    }
    if c == SWAMP {
        return "fen";
    }
    let r = region.unwrap_or(-1.0);
    let redguard = r >= 0.0 && r == r.trunc() && REDGUARD_REGIONS.contains(&(r as u32));
    if redguard || c == DESERT || c == DESERT2 {
        return "redguard";
    }
    if c == RAINFOREST || c == SUBTROPICAL {
        return "fen";
    }
    "breton"
}

/// The side of its door (1 or -1) a house's step piece stands, by its town's map id and its key.
pub fn witch_step_side(map_id: f64, key: f64) -> i32 {
    if f64::from(hash32(&[map_id, key, 3.0])) / 4294967296.0 < 0.5 {
        -1
    } else {
        1
    }
}
