//! The species a fishing haul names (`// src/world/haulSpecies.js`): Deep Waters' draw for the pixel's water from the
//! haul's own key, so every answer to one haul names the same fish. `pickSpecies` itself is dfo-worldrules' fish.rs.
//!
//! CLIENT-DECIDES: src/world/haulSpecies.js:24 `speciesOfHaul`: the page names the species it shows; the judge
//! mints the trophy by the same law (game-server/src/madeMints.js), so the server already owns the item.

use dfo_worldrules::fish::{catalog, pick_species, Species};

/// A seeded draw from a key (`keyRng`): mulberry32 over the key's FNV-1a, over its UTF-16 code units.
pub fn key_rng(key: &str) -> impl FnMut() -> f64 {
    let mut h: u32 = 2_166_136_261;
    for c in key.encode_utf16() {
        h ^= u32::from(c);
        h = h.wrapping_mul(16_777_619);
    }
    let mut a = h;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// The species a haul names (`speciesOfHaul`): the climate's draw half-way down the water column. `climate` is
/// already `Number(climate) || 0` (NaN reads as 0).
pub fn species_of_haul(key: &str, climate: f64) -> Option<&'static Species> {
    let all: Vec<&'static Species> = catalog().iter().collect();
    let climate = if climate.is_nan() { 0.0 } else { climate };
    let mut roll = key_rng(key);
    pick_species(&all, climate, 0.5, &mut roll)
}
