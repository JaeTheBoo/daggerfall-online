//! The road's wanderers (src/systems/roadEncounters.js): a weak one is passed by, and the rest may come in company.

use dfo_arena::arena::ladder::enemy_level;

/// A monster this many times weaker (by level) than the traveller is passed by on the road.
pub const TRIVIAL_LEVEL_RATIO: f64 = 3.0;
/// From this level a wanderer may bring company on the road.
pub const ROAD_COMPANY_LEVEL: f64 = 5.0;
/// At most this many more with it.
pub const ROAD_COMPANY_MAX: f64 = 3.0;
/// At most this many in all, with the party's own extras.
pub const ROAD_PARTY_MAX: f64 = 4.0;

// shortcut: private copy of src/characters/mobile/mobileFactions.js SOLITARY_TYPES (no crate holds the factions' table
// outside the drawing crates); move it when one does.
/// The kinds that never come in company (`SOLITARY_TYPES`, mobile ids).
pub const SOLITARY_TYPES: [f64; 21] = [
    1.0, 2.0, 10.0, 16.0, 19.0, 25.0, 26.0, 27.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0, 37.0, 38.0, 40.0,
    41.0, 42.0,
];

/// `SOLITARY_TYPES.has(t)`.
pub fn solitary(t: f64) -> bool {
    SOLITARY_TYPES.contains(&t)
}

/// `trivialOnRoad(mobileType, playerLevel)`: a monster of its own level at most a third of the traveller's.
pub fn trivial_on_road(mobile_type: f64, player_level: f64) -> bool {
    let lv = if mobile_type.fract() == 0.0 && mobile_type.is_finite() { enemy_level(mobile_type as i64) } else { None };
    match lv {
        Some(lv) if player_level.is_finite() => lv as f64 * TRIVIAL_LEVEL_RATIO <= player_level,
        _ => false,
    }
}

/// `roadCompany(mobileType, playerLevel, roll01)`: how many more of its kind come with it.
pub fn road_company(mobile_type: f64, player_level: f64, roll01: f64) -> f64 {
    if solitary(mobile_type) || !(player_level >= ROAD_COMPANY_LEVEL) {
        return 0.0;
    }
    let chance = crate::js::min(0.4, player_level / 50.0);
    if !(roll01 < chance) {
        return 0.0;
    }
    crate::js::min(ROAD_COMPANY_MAX, 1.0 + ((player_level - ROAD_COMPANY_LEVEL) / 6.0).floor())
}

/// `wandererCount(mobileType, partyExtra, company)`: one for a solitary kind, else one and its extras, at most four.
pub fn wanderer_count(mobile_type: f64, party_extra: f64, company: f64) -> f64 {
    if solitary(mobile_type) {
        return 1.0;
    }
    let extra = f64::from(crate::js::to_int32(party_extra)).max(0.0);
    let more = f64::from(crate::js::to_int32(company)).max(0.0);
    crate::js::min(ROAD_PARTY_MAX, 1.0 + extra + more)
}
