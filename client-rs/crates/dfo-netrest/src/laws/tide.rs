//! `src/net/tideLaw.js`: the Tides, a pure roll of the seat week and a salt that every client, the service and the relay
//! make alike, and what each Tide does.
//!
//! Full paths of the JS this module ports: `src/net/tideLaw.js`.

use dfo_events::gate::law::gate_hash;

use super::util::{is_free_land, is_march, kingdom_name, kingdom_of};
use crate::js::is_safe_integer;

/// `src/net/tideLaw.js` TIDE_SALT.
pub const TIDE_SALT: f64 = 0x71de as f64;
/// `src/net/tideLaw.js` TIDES: id, name, weight out of 100, in the roll's order.
pub const TIDES: [(&str, &str, u32); 10] = [
    ("calm", "Calm", 40),
    ("harvest", "Harvest", 10),
    ("blight", "Blight", 5),
    ("plague", "Plague", 5),
    ("orcs", "Orc Raids", 10),
    ("daedra", "Daedric Incursion", 10),
    ("wedding", "Royal Wedding", 5),
    ("bandits", "Bandit Summer", 5),
    ("storms", "Storm Season", 5),
    ("revolt", "Tax Revolt", 5),
];
/// `src/net/tideLaw.js` TIDE_LANDS: the lands a Tide rolls for, in the roll's order.
pub const TIDE_LANDS: [&str; 5] = ["daggerfall", "wayrest", "sentinel", "marches", "free"];

/// `src/net/tideLaw.js` `tideLandName(land)`: "the Kingdom of Wayrest", "the Marches", "the Free Lands", or None.
pub fn tide_land_name(land: Option<&str>) -> Option<String> {
    let land = land?;
    if let Some(n) = kingdom_name(land) {
        return Some(format!("the Kingdom of {n}"));
    }
    match land {
        "marches" => Some("the Marches".into()),
        "free" => Some("the Free Lands".into()),
        _ => None,
    }
}

/// `src/net/tideLaw.js` `tideLandOf(region)`: the land a region's Tide is, or None (always Calm).
pub fn tide_land_of(region: f64) -> Option<&'static str> {
    match kingdom_of(region) {
        Some(k) if TIDE_LANDS.contains(&k) => Some(k),
        _ if is_march(region) => Some("marches"),
        _ if is_free_land(region) => Some("free"),
        _ => None,
    }
}

/// `src/net/tideLaw.js` `tideOf(week, land)`: the Tide of a land in a seat week; Calm for no land.
pub fn tide_of(week: f64, land: Option<&str>) -> &'static str {
    let Some(i) = land.and_then(|l| TIDE_LANDS.iter().position(|t| *t == l)) else { return "calm" };
    if !is_safe_integer(week) {
        return "calm";
    }
    let mut r = gate_hash(&[TIDE_SALT, week, i as f64]) % 100;
    for (id, _, w) in TIDES {
        if r < w {
            return id;
        }
        r -= w;
    }
    "calm"
}

/// `src/net/tideLaw.js` `tideAt(week, region, counted)`: the Tide at a region while a Season is counted, else Calm.
pub fn tide_at(week: f64, region: f64, counted: bool) -> &'static str {
    if counted {
        tide_of(week, tide_land_of(region))
    } else {
        "calm"
    }
}

/// `src/net/tideLaw.js` `tideName(id)`: a Tide's name, or None.
pub fn tide_name(id: &str) -> Option<&'static str> {
    TIDES.iter().find(|t| t.0 == id).map(|t| t.1)
}

/// `src/net/tideLaw.js` TIDE_EFFECTS' numbers the yields and the couriers read.
pub const HARVEST_YIELD: f64 = 1.25;
/// `src/net/tideLaw.js` TIDE_EFFECTS.blightYield.
pub const BLIGHT_YIELD: f64 = 0.75;
/// `src/net/tideLaw.js` TIDE_EFFECTS.stormsFish.
pub const STORMS_FISH: f64 = 1.5;
/// `src/net/tideLaw.js` TIDE_EFFECTS.banditsCourier.
pub const BANDITS_COURIER: f64 = 2.0;

/// `src/net/tideLaw.js` TIDE_WORDS: what a Tide does, in the Seat tab's words.
pub fn tide_words(id: &str) -> Option<&'static str> {
    Some(match id {
        "calm" => "Nothing stirs.",
        "harvest" => "Gathering yields a quarter more.",
        "blight" => "Herbs and wood yield a quarter less.",
        "plague" => "The Watch counts half, and Festivals cost double.",
        "orcs" => "Each World of Daggerfall camp cleared gives your guild 50 influence at its seat in the region (up to 5 camps a day, 250 influence a week).",
        "daedra" => "Gate kills give double influence and double silver.",
        "wedding" => "Festivals cost half, and every held seat gains 3 Standing.",
        "bandits" => "Couriers into the land take twice as long.",
        "storms" => "Fishing yields half again, and the sea is slow.",
        "revolt" => "A Tithe above 5% costs 3 Standing more.",
        _ => return None,
    })
}

/// `src/net/tideLaw.js` `tideLine(region, now, next)`: the Seat tab's Tide line, or None. `now` must be a Tide's id (the JS
/// throws on any other); an unknown `next` reads "null" as the JS writes it.
pub fn tide_line(region: f64, now: Option<&str>, next: Option<&str>) -> Option<String> {
    let land = tide_land_name(tide_land_of(region))?;
    let now = now.filter(|n| !n.is_empty())?;
    let words = tide_words(now)?;
    let mut cs = words.chars();
    let first: String = cs.next().map(|c| c.to_lowercase().collect()).unwrap_or_default();
    let next = next
        .filter(|n| !n.is_empty())
        .map(|n| format!(" Next week: {}.", tide_name(n).unwrap_or("null")))
        .unwrap_or_default();
    Some(format!("The Tide in {land} this week: {} - {first}{}{next}", tide_name(now).unwrap_or("null"), cs.as_str()))
}

/// `src/net/tideLaw.js` HARVEST_KINDS: the land's gathering a Harvest raises.
pub const HARVEST_KINDS: [&str; 5] = ["herb", "food", "tree", "vein", "boulder"];

/// `src/net/tideLaw.js` `tideYield(tide, kind)`: a Tide on a gathering's yield.
pub fn tide_yield(tide: &str, kind: &str) -> f64 {
    match tide {
        "harvest" if HARVEST_KINDS.contains(&kind) => HARVEST_YIELD,
        "blight" if kind == "herb" || kind == "tree" => BLIGHT_YIELD,
        "storms" if kind == "haul" => STORMS_FISH,
        _ => 1.0,
    }
}

/// `src/net/tideLaw.js` `tideCourier(tide)`: the factor on a courier's seconds into a land.
pub fn tide_courier(tide: &str) -> f64 {
    if tide == "bandits" {
        BANDITS_COURIER
    } else {
        1.0
    }
}
