//! `src/systems/naval/etherShips.js`: the Eltheric Ocean's own ships. Their names and flags, the corsairs' and traders'
//! weights by band, and the six legends: where each haunts, when it sails again, and the rumours of it.
//!
//! Left out: `legendClass` (src/systems/naval/navalShips.js `classById`, the host's). A ship's captain comes from src/systems/naval/navalShips.js
//! `shipNames`, which draws from the name banks; the host hands it in.

use crate::js::{jsmath, round};
use dfo_arena::wild::halls::mulberry32;

/// The merchants' flag.
pub const ISLES_FLAG: &str = "the Isles";

const PIRATE_FIRSTS: [&str; 16] = [
    "Gloam", "Void", "Starving", "Pale", "Ashen", "Hollow", "Black", "Sable", "Crooked", "Mourning", "Weeping",
    "Amber", "Drowned", "Grim", "Red", "Last",
];
const PIRATE_LASTS: [&str; 16] = [
    "Reaver", "Cutter", "Tide", "Lantern", "Gull", "Wind", "Fang", "Blade", "Aurora", "Wraith", "Psalm", "Comet",
    "Star", "Tern", "Mercy", "Shard",
];
const MERCHANT_FIRSTS: [&str; 16] = [
    "Amber",
    "Starglass",
    "Patient",
    "Silver",
    "Quiet",
    "Dawn",
    "Voidsilk",
    "Faithful",
    "Morning",
    "Gentle",
    "Far",
    "Willow",
    "Golden",
    "Lucky",
    "Bright",
    "Steady",
];
const MERCHANT_LASTS: [&str; 16] = [
    "Wind", "Maiden", "Tide", "Wanderer", "Swan", "Fortune", "Trader", "Rose", "Shoal", "Glass", "Aether", "Harbour",
    "Lantern", "Heron", "Promise", "Gull",
];

/// The salt on a ship's name draw.
pub const ETHER_NAME_SALT: u32 = 948798;

/// The `i`th of the two-word names (`ETHER_PIRATE_NAMES` / `ETHER_MERCHANT_NAMES`), 256 each.
pub fn ether_name(merchant: bool, i: usize) -> Option<String> {
    let (a, b) = if merchant { (&MERCHANT_FIRSTS, &MERCHANT_LASTS) } else { (&PIRATE_FIRSTS, &PIRATE_LASTS) };
    Some(format!("{} {}", a.get(i / 16)?, b.get(i % 16)?))
}

/// A ship's name and captain (`etherShipNames`): a legend's own, else a two-word name drawn off the seed. `captain`
/// is src/systems/naval/navalShips.js `shipNames(cls, seed, { regionIndex: 17 }).captain`.
pub fn ether_ship_names(class_id: Option<&str>, faction: Option<&str>, seed: f64, captain: &str) -> (String, String) {
    if let Some(l) = legend_of_class(class_id) {
        return (l.name.to_string(), l.captain.to_string());
    }
    let merchant = faction == Some("merchant");
    let mut r = mulberry32(crate::js::to_uint32(seed) ^ ETHER_NAME_SALT);
    let i = (jsmath::floor(r() * 256.0) as usize) % 256;
    (ether_name(merchant, i).unwrap_or_default(), captain.to_string())
}

/// A ship's flag (`etherFlagOf`): the Isles' for a trader, none for a corsair.
pub fn ether_flag_of(faction: Option<&str>) -> Option<&'static str> {
    (faction == Some("merchant")).then_some(ISLES_FLAG)
}

pub const ETHER_FACTION_PIRATE: f64 = 30.0;
pub const ETHER_FACTION_MERCHANT: f64 = 45.0;
pub const ETHER_PORT_MERCHANT: f64 = 30.0;
pub const ETHER_PORT_PIRATE_K: f64 = 0.5;

/// The corsairs' and traders' weights (`etherFactionWeights`): the band's `pirate` scales the corsairs (None: 1), and
/// near a port the traders gain and the corsairs halve. Returns (pirate, merchant).
pub fn ether_faction_weights(band_pirate: Option<f64>, near_port: bool) -> (f64, f64) {
    let mut p = ETHER_FACTION_PIRATE * band_pirate.unwrap_or(1.0);
    let mut m = ETHER_FACTION_MERCHANT;
    if near_port {
        m += ETHER_PORT_MERCHANT;
        p *= ETHER_PORT_PIRATE_K;
    }
    (p, m)
}

/// A legend of the sea.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Legend {
    pub id: &'static str,
    pub name: &'static str,
    pub captain: &'static str,
    pub class_id: &'static str,
    pub band: &'static str,
    pub trait_: &'static str,
    pub purse: f64,
    pub lore: &'static str,
}

/// The six legends (`LEGENDS`).
pub const LEGENDS: [Legend; 6] = [
    Legend {
        id: "wake",
        name: "Sorrow's Wake",
        captain: "Ysolde the Unmourned",
        class_id: "legendWake",
        band: "reaches",
        trait_: "swift",
        purse: 2500.0,
        lore: "The fastest hull afloat. It runs down whatever it hunts and runs from nothing.",
    },
    Legend {
        id: "queen",
        name: "The Drowned Queen",
        captain: "Maraveth, Thrice Drowned",
        class_id: "legendQueen",
        band: "reaches",
        trait_: "mends",
        purse: 3000.0,
        lore: "Sunk and raised by the aether three times. Its timbers repair themselves between broadsides.",
    },
    Legend {
        id: "hunger",
        name: "Ninefold Hunger",
        captain: "Ghorvak Ninefold",
        class_id: "legendHunger",
        band: "deep",
        trait_: "boarders",
        purse: 5000.0,
        lore: "A galley packed rail to rail with hands who board, and board again.",
    },
    Legend {
        id: "lantern",
        name: "The Lantern-Eater",
        captain: "the Hooded Pilot",
        class_id: "legendLantern",
        band: "deep",
        trait_: "night",
        purse: 5500.0,
        lore: "It sails only at night, shows no light, and hunts ships that do.",
    },
    Legend {
        id: "regent",
        name: "The Pale Regent",
        captain: "Lord Aumbrel the Pale",
        class_id: "legendRegent",
        band: "abyss",
        trait_: "gunnery",
        purse: 9000.0,
        lore: "Its gunners have not missed in a hundred years.",
    },
    Legend {
        id: "starless",
        name: "The Starless",
        captain: "no one living",
        class_id: "legendStarless",
        band: "abyss",
        trait_: "veiled",
        purse: 12000.0,
        lore: "Black sails under a black sky. Even a spyglass can't find it until it is right on top of you.",
    },
];

pub const LEGEND_MEND_PER_S: f64 = 4e-3;
pub const LEGEND_MEND_QUIET_S: f64 = 8.0;
pub const LEGEND_RELOAD_K: f64 = 0.7;
pub const LEGEND_VEIL_K: f64 = 0.35;
pub const LEGEND_RISE_DAYS: f64 = 30.0;
pub const LEGEND_CHANCE: f64 = 0.3;
pub const LEGEND_SALT: i32 = 7790;
pub const HAUNT_PX: f64 = 36.0;
pub const ABYSS_HAUNT_LEAGUES: f64 = 120.0;

/// A band's haunt spread (`HAUNT_SPREAD`), the Reaches' for any other.
pub fn haunt_spread(band: &str) -> f64 {
    match band {
        "deep" => 160.0,
        "abyss" => 320.0,
        _ => 60.0,
    }
}

// src/world/ethericSea.js's pieces the haunts read.
pub(crate) const BANDS: [(&str, f64); 4] = [("shallows", 0.0), ("reaches", 12.0), ("deep", 45.0), ("abyss", 140.0)];
pub(crate) const LEAGUE_PX: f64 = 4828.0 / 819.2;
pub(crate) const VEIL_X: f64 = 8128.0 - 16.0;
/// Veilhaven's py: its cell's row (floor(499.2 / 2) = 249) and its place in the cell (5), from the box's top.
pub(crate) const VEILHAVEN_PY: f64 = -7680.0 + 249.0 * 10.0 + 5.0;
const COMPASS: [&str; 16] = [
    "north",
    "north-north-east",
    "north-east",
    "east-north-east",
    "east",
    "east-south-east",
    "south-east",
    "south-south-east",
    "south",
    "south-south-west",
    "south-west",
    "west-south-west",
    "west",
    "west-north-west",
    "north-west",
    "north-north-west",
];

fn in_ether(x: f64, y: f64) -> bool {
    x >= 64.0 && x < 8128.0 && y >= -7680.0 && y < -2688.0
}

/// src/world/ethericSea.js `etherHash`.
pub(crate) fn ether_hash(ns: &[i32]) -> u32 {
    let mut h = 0x811c9dc5u32 ^ 0xe7e4;
    for &n in ns {
        h ^= n as u32;
        h = h.wrapping_mul(0x01000193);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b3c6d);
        h ^= h >> 12;
    }
    h
}

/// src/world/ethericSea.js `compassPoint`: the point a map offset lies toward (map y runs south); None for no offset.
pub fn compass_point(dx: f64, dy: f64) -> Option<&'static str> {
    if (dx == 0.0 || dx.is_nan()) && (dy == 0.0 || dy.is_nan()) {
        return None;
    }
    let a = (jsmath::atan2(dx, -dy) * 180.0 / std::f64::consts::PI + 360.0) % 360.0;
    let i = round(a / 22.5) % 16.0;
    // a NaN offset reads POINTS[NaN]: undefined, where `NaN as usize` would be north
    if !i.is_finite() {
        return None;
    }
    COMPASS.get(i as usize).copied()
}

/// A legend by id (`legendById`).
pub fn legend_by_id(id: &str) -> Option<&'static Legend> {
    LEGENDS.iter().find(|l| l.id == id)
}

/// A legend by its ship class (`legendOfClass`).
pub fn legend_of_class(class_id: Option<&str>) -> Option<&'static Legend> {
    let c = class_id?;
    LEGENDS.iter().find(|l| l.class_id == c)
}

/// Where a legend haunts (`hauntOf`): a fixed point inside its band, west of the Veil, about Veilhaven's row.
pub fn haunt_of(legend: &Legend) -> (f64, f64) {
    let i = BANDS.iter().position(|b| b.0 == legend.band);
    let band = BANDS[i.unwrap_or(0)];
    let next = match i {
        Some(i) => BANDS.get(i + 1),
        None => BANDS.first(),
    };
    let from = band.1 + HAUNT_PX / LEAGUE_PX;
    let to = next.map_or(band.1 + ABYSS_HAUNT_LEAGUES, |n| n.1) - HAUNT_PX / LEAGUE_PX;
    let idx = LEGENDS.iter().position(|l| l == legend).map_or(-1, |i| i as i32);
    let mut r = mulberry32(ether_hash(&[LEGEND_SALT, idx, 3]));
    let leagues = from + (jsmath::max(from, to) - from) * r();
    let spread = haunt_spread(legend.band);
    (round(VEIL_X - leagues * LEAGUE_PX), round(VEILHAVEN_PY + (r() * 2.0 - 1.0) * spread))
}

/// Whether a legend sails again (`legendSails`): never sunk, or sunk `LEGEND_RISE_DAYS` ago.
pub fn legend_sails(ended_day: Option<f64>, day: f64) -> bool {
    match ended_day.filter(|d| d.is_finite()) {
        None => true,
        Some(e) => f64::from(crate::js::to_int32(day)) - f64::from(crate::js::to_int32(e)) >= LEGEND_RISE_DAYS,
    }
}

/// The legend haunting a pixel (`legendAt`): the nearest within `HAUNT_PX` (chessboard), None outside the sea.
pub fn legend_at(px: f64, py: f64) -> Option<&'static Legend> {
    if !in_ether(px, py) {
        return None;
    }
    let mut best = None;
    let mut bd = f64::INFINITY;
    for l in &LEGENDS {
        let h = haunt_of(l);
        let d = jsmath::max((h.0 - px).abs(), (h.1 - py).abs());
        if d <= HAUNT_PX && d < bd {
            bd = d;
            best = Some(l);
        }
    }
    best
}

/// Whether a legend is out (`legendAbroad`): the night hunter only by night.
pub fn legend_abroad(legend: Option<&Legend>, night: bool) -> bool {
    legend.map(|l| l.trait_) != Some("night") || night
}

/// What a harbour says of a legend (`rumourOf`) from a pixel.
pub fn rumour_of(legend: &Legend, from: (f64, f64), ended_day: Option<f64>, day: f64) -> String {
    if !legend_sails(ended_day, day) {
        let e = ended_day.map_or(0, crate::js::to_int32);
        let ago = jsmath::max(0.0, f64::from(crate::js::to_int32(day)) - f64::from(e));
        let when = if ago == 0.0 {
            "today".to_string()
        } else if ago == 1.0 {
            "yesterday".to_string()
        } else {
            format!("{} days ago", crate::js::number_to_string(ago))
        };
        return format!("{} went down {when}; they say the aether will raise it again.", legend.name);
    }
    let h = haunt_of(legend);
    let (dx, dy) = (h.0 - from.0, h.1 - from.1);
    let far = jsmath::hypot2(dx, dy) / LEAGUE_PX;
    let night = if legend.trait_ == "night" { " By night." } else { "" };
    if far < 0.5 {
        return format!("{} has been seen hereabouts.{night}", legend.name);
    }
    let leagues = jsmath::max(1.0, round(far));
    format!(
        "{} has been seen some {} {} {} of here.{night}",
        legend.name,
        crate::js::number_to_string(leagues),
        if leagues == 1.0 { "league" } else { "leagues" },
        compass_point(dx, dy).unwrap_or(if (dx == 0.0 || dx.is_nan()) && (dy == 0.0 || dy.is_nan()) {
            "null"
        } else {
            "undefined"
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nan_offset_has_no_point() {
        assert_eq!(compass_point(f64::NAN, 1.0), None);
        assert_eq!(compass_point(0.0, -1.0), Some("north"));
    }
}
