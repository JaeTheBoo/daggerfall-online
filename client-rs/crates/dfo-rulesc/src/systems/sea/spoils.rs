//! `src/systems/sea/seaSpoils.js`: a sea place's loot pile may carry an Eltheric piece. Which band a place lies in, whether
//! its pile counts as a vault or a ruin, and the chance a piece is added.
//!
//! The piece itself is rolled by the host (dfo-loot `roll_eltheric_piece`), handed in as a closure.

use crate::js::{to_number, truthy};
use dfo_arena::wild::ether::{ether_band_index, in_ether};
use serde_json::Value;

const BAND_IDS: [&str; 4] = ["shallows", "reaches", "deep", "abyss"];

/// src/systems/aetheric.js `ELTHERIC_CHANCE[source][band]`, 0 for any other.
pub fn eltheric_chance(source: &str, band: &str) -> f64 {
    match (source, band) {
        ("legend", "deep") | ("vault", "deep") => 0.25,
        ("legend", "abyss") | ("fleet", "deep") | ("fleet", "abyss") => 1.0,
        ("vault", "abyss") => 0.5,
        ("ruin", "deep") | ("storm", "abyss") => 1.0 / 20.0,
        ("ruin", "abyss") => 1.0 / 10.0,
        ("storm", "deep") => 1.0 / 40.0,
        _ => 0.0,
    }
}

/// The band of a sea place (`seaPlaceBand`): None off the sea or for no map data.
pub fn sea_place_band(loc: Option<&Value>) -> Option<&'static str> {
    let loc = loc?;
    let at = loc.get("mapTableData");
    let lon = at.and_then(|a| a.get("longitude")).and_then(Value::as_f64)?;
    let lat = at.and_then(|a| a.get("latitude")).and_then(Value::as_f64)?;
    if !truthy(loc.get("ether")) || !lon.is_finite() || !lat.is_finite() {
        return None;
    }
    let (px, py) = ((lon / 128.0).trunc(), 499.0 - (lat / 128.0).trunc());
    in_ether(px, py).then(|| BAND_IDS[ether_band_index(px)])
}

/// What a sea place's pile rolls as (`seaPileSource`): a vault in the sea's wild rings, else a ruin.
pub fn sea_pile_source(loc: Option<&Value>) -> &'static str {
    let wild = loc.is_some_and(|l| truthy(l.get("ether")) && to_number(l.get("wildRing")) > 0.0);
    if wild {
        "vault"
    } else {
        "ruin"
    }
}

/// Add a piece to a sea place's pile (`seaPileMore`): `roll(chance)` rolls it when the place's chance is above 0.
pub fn sea_pile_more<T>(items: &mut Vec<T>, loc: Option<&Value>, roll: impl FnOnce(f64) -> Option<T>) {
    let chance = sea_place_band(loc).map_or(0.0, |b| eltheric_chance(sea_pile_source(loc), b));
    if chance > 0.0 {
        items.extend(roll(chance));
    }
}
