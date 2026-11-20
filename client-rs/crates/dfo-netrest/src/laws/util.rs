//! What several of the laws read: the crowns' regions (`kingdomLaw.js`, which this crate cannot reach in dfo-seats),
//! and JS's `Number.isSafeInteger` on a value that may not be a number.

use serde_json::Value;

use crate::js::is_safe_integer;

/// `kingdomLaw.js` KINGDOMS: each crown's id, name, seat (a province's capital, else its name) and regions.
pub const KINGDOMS: &[(&str, &str, Option<&str>, &[i32])] = &[
    ("daggerfall", "Daggerfall", None, &[17, 59, 58, 60, 18, 42, 41, 32]),
    ("wayrest", "Wayrest", None, &[23, 33, 34, 35, 36, 37, 5, 38, 39, 40, 57]),
    (
        "sentinel",
        "Sentinel",
        None,
        &[20, 0, 1, 11, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 61],
    ),
    ("skyrim", "Skyrim", Some("Solitude"), &[64]),
    ("morrowind", "Morrowind", Some("Mournhold"), &[65]),
    ("summerset", "Summerset", Some("Alinor"), &[66]),
    ("valenwood", "Valenwood", Some("Falinesti"), &[67]),
    ("elsweyr", "Elsweyr", Some("Torval"), &[68]),
    ("blackmarsh", "Black Marsh", Some("Helstrom"), &[69]),
    ("cyrodiil", "Cyrodiil", Some("Imperial City"), &[70]),
];

/// `kingdomLaw.js` MARCH_REGIONS: Betony, Anticlere, Lainlyn.
pub const MARCH_REGIONS: [f64; 3] = [19.0, 21.0, 22.0];
/// `kingdomLaw.js` FREE_LAND_REGIONS: Balfiera, Orsinium, the Wrothgarian Mountains.
pub const FREE_LAND_REGIONS: [f64; 3] = [9.0, 26.0, 16.0];

/// `kingdomLaw.js` `kingdomOf(region)`: the crown a region is under, or None.
pub fn kingdom_of(region: f64) -> Option<&'static str> {
    KINGDOMS.iter().find(|k| k.3.iter().any(|r| f64::from(*r) == region)).map(|k| k.0)
}

/// `kingdomLaw.js` KINGDOMS[id].name.
pub fn kingdom_name(id: &str) -> Option<&'static str> {
    KINGDOMS.iter().find(|k| k.0 == id).map(|k| k.1)
}

/// `kingdomLaw.js` `isMarch(region)`.
pub fn is_march(region: f64) -> bool {
    MARCH_REGIONS.contains(&region)
}

/// `kingdomLaw.js` `isFreeLand(region)`.
pub fn is_free_land(region: f64) -> bool {
    FREE_LAND_REGIONS.contains(&region)
}

/// `Number.isSafeInteger(v)` on any value: false for anything but a number.
pub fn safe_int(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| is_safe_integer(*x))
}

/// A JS string value, or None.
pub fn str_of(v: &Value) -> Option<&str> {
    v.as_str()
}

/// `String.prototype.length`: UTF-16 code units.
pub fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}
