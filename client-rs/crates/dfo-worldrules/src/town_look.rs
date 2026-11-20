//! src/world/urban/townLook.js: a town past the Bay wears its province's building set (a climate base), or its zone's where
//! the zone's own country is another's stone. Only the location's `climateType` moves; its ground stays its zone's.
//!
//! `townClimateAt` reads the land under a pixel (the province and the zone, world/tamriel); here the caller hands both
//! in to [`town_climate_at`].

use serde_json::Value;

/// The climate bases (ClimateSwaps.ApplyClimate's): Desert 0, Mountain 100, Temperate 300, Swamp 400.
pub mod base {
    pub const DESERT: f64 = 0.0;
    pub const MOUNTAIN: f64 = 100.0;
    pub const TEMPERATE: f64 = 300.0;
    pub const SWAMP: f64 = 400.0;
}

/// A province's towns' building set past the Bay: (province, base, why).
pub const TOWN_LOOK: [(&str, f64, &str); 9] = [
    ("Skyrim", base::MOUNTAIN, "the Nord's stone and timber - ashlar and rubble walls, framing over stone"),
    ("HighRock", base::TEMPERATE, "the Breton's half-timbering over plaster and brick"),
    ("Hammerfell", base::DESERT, "the Redguard's sandstone and adobe"),
    ("Sumurset", base::DESERT, "the Altmer's pale stone and stucco under arched windows"),
    ("Valenwood", base::SWAMP, "the Bosmer's timber under the forest's vines"),
    ("Elsweyr", base::DESERT, "the Khajiit's sandstone and adobe"),
    ("BlackMarsh", base::SWAMP, "the Argonian's timber over the marsh's stone, overgrown"),
    ("Morrowind", base::DESERT, "the Velothi's stucco and sandstone"),
    ("Imperial", base::TEMPERATE, "the Empire's half-timbering, brick and cut stone"),
];

/// The zones (src/world/tamriel/tamrielBiomes.js keys) whose own country is another set's than their province's.
pub const TOWN_LOOK_ZONES: [(&str, f64, &str); 6] = [
    ("highRockWrothgar", base::MOUNTAIN, "Wrothgar's mountain stone"),
    ("morrowindAshlands", base::MOUNTAIN, "the ash country's dark rubble - the Redoran's"),
    ("morrowindRedMountain", base::MOUNTAIN, "the ash country's dark rubble"),
    ("morrowindVelothi", base::MOUNTAIN, "the Velothi Mountains' stone"),
    ("cyrodiilJerall", base::MOUNTAIN, "the Jerall's Nord stone - Bruma's"),
    ("cyrodiilBlackwood", base::SWAMP, "Blackwood's marsh timber"),
];

/// A town's building set by its province and its zone: the zone's own where it has one, else the province's, else none
/// (a province the table does not name).
pub fn town_look_base(province: Option<&str>, zone: Option<&str>) -> Option<f64> {
    let find = |t: &[(&str, f64, &str)], k: &str| t.iter().find(|e| e.0 == k).map(|e| e.1);
    zone.filter(|z| !z.is_empty())
        .and_then(|z| find(&TOWN_LOOK_ZONES, z))
        .or_else(|| find(&TOWN_LOOK, province.unwrap_or("")))
}

/// A location's climate settings with its buildings' set made `base` (only `climateType` moves, the old one kept as
/// `zoneClimateType`); the same settings where it already wears it, or where no base or no settings are given.
pub fn with_town_look(settings: &Value, base: Option<f64>) -> Value {
    let Some(base) = base else { return settings.clone() };
    let Value::Object(map) = settings else { return settings.clone() };
    let was = map.get("climateType");
    if was.and_then(Value::as_f64) == Some(base) {
        return settings.clone();
    }
    let mut out = map.clone();
    let was = was.cloned();
    out.insert("climateType".into(), Value::from(base));
    match was {
        Some(w) => out.insert("zoneClimateType".into(), w),
        // JS writes `undefined`, which JSON leaves out.
        None => out.remove("zoneClimateType"),
    };
    Value::Object(out)
}

/// The climate a town past the Bay stands in: its pixel's settings with its buildings' set its province's (or its
/// zone's). `province` and `zone` are the land's answers under the pixel.
pub fn town_climate_at(settings: &Value, province: Option<&str>, zone: Option<&str>) -> Value {
    with_town_look(settings, town_look_base(province, zone))
}
