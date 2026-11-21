//! The crowns, the Marches and the Free Lands (`src/net/kingdomLaw.js`), and the heraldry colours' hexes the map's
//! marks read (`src/net/heraldryLaw.js` HERALDRY_COLOURS). Regions are REGION_NAMES' indices, past the Bay too (62..70).

/// One crown: its id, its name, its seat's name where it differs from the name (a province's capital), its regions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kingdom {
    pub id: &'static str,
    pub name: &'static str,
    pub seat: Option<&'static str>,
    pub regions: &'static [i64],
}

/// `KINGDOMS`, in the JS's key order.
pub const KINGDOMS: [Kingdom; 10] = [
    Kingdom { id: "daggerfall", name: "Daggerfall", seat: None, regions: &[17, 59, 58, 60, 18, 42, 41, 32] },
    Kingdom { id: "wayrest", name: "Wayrest", seat: None, regions: &[23, 33, 34, 35, 36, 37, 5, 38, 39, 40, 57] },
    Kingdom {
        id: "sentinel",
        name: "Sentinel",
        seat: None,
        regions: &[20, 0, 1, 11, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 61],
    },
    Kingdom { id: "skyrim", name: "Skyrim", seat: Some("Solitude"), regions: &[64] },
    Kingdom { id: "morrowind", name: "Morrowind", seat: Some("Mournhold"), regions: &[65] },
    Kingdom { id: "summerset", name: "Summerset", seat: Some("Alinor"), regions: &[66] },
    Kingdom { id: "valenwood", name: "Valenwood", seat: Some("Falinesti"), regions: &[67] },
    Kingdom { id: "elsweyr", name: "Elsweyr", seat: Some("Torval"), regions: &[68] },
    Kingdom { id: "blackmarsh", name: "Black Marsh", seat: Some("Helstrom"), regions: &[69] },
    Kingdom { id: "cyrodiil", name: "Cyrodiil", seat: Some("Imperial City"), regions: &[70] },
];

/// A crown by its id.
pub fn kingdom(id: &str) -> Option<&'static Kingdom> {
    KINGDOMS.iter().find(|k| k.id == id)
}
/// `kingdomName`: a crown's name.
pub fn kingdom_name(id: &str) -> Option<&'static str> {
    kingdom(id).map(|k| k.name)
}
/// `kingdomSeatName`: a crown seat's own name - a province's capital, else the kingdom's name.
pub fn kingdom_seat_name(id: &str) -> Option<&'static str> {
    kingdom(id).map(|k| k.seat.unwrap_or(k.name))
}
/// `MARCHES`: each March's region and the two crowns that claim it.
pub const MARCHES: [(i64, [&str; 2]); 3] =
    [(19, ["daggerfall", "sentinel"]), (21, ["daggerfall", "wayrest"]), (22, ["wayrest", "sentinel"])];
/// `FREE_LAND_REGIONS`: Balfiera, Orsinium, the Wrothgarian Mountains.
pub const FREE_LAND_REGIONS: [i64; 3] = [9, 26, 16];

/// `kingdomOf`: the crown a region is under, or None (a March, a Free Land, a region no crown holds).
pub fn kingdom_of(region: i64) -> Option<&'static str> {
    KINGDOMS.iter().find(|k| k.regions.contains(&region)).map(|k| k.id)
}
/// `MARCHES[region]`: the two crowns claiming a March.
pub fn march_of(region: i64) -> Option<[&'static str; 2]> {
    MARCHES.iter().find(|(r, _)| *r == region).map(|(_, k)| *k)
}
/// `isMarch`.
pub fn is_march(region: i64) -> bool {
    march_of(region).is_some()
}
/// `isFreeLand`.
pub fn is_free_land(region: i64) -> bool {
    FREE_LAND_REGIONS.contains(&region)
}

/// `HERALDRY_COLOURS`' keys and hexes, in order.
pub const HERALDRY_HEX: [(&str, &str); 16] = [
    ("azure", "#3b6fd8"),
    ("crimson", "#b3262e"),
    ("gold", "#d4a017"),
    ("argent", "#e6e6e6"),
    ("sable", "#1d1d1d"),
    ("vert", "#2f8f4e"),
    ("purpure", "#7a3fa0"),
    ("tenne", "#c46a1b"),
    ("sanguine", "#7d1f1f"),
    ("celeste", "#7fb3e6"),
    ("murrey", "#8c2f5a"),
    ("ochre", "#b88a2e"),
    ("teal", "#1f7f7f"),
    ("rose", "#d98aa0"),
    ("ash", "#8a8a8a"),
    ("umber", "#5a3e22"),
];
/// `heraldryHex`: a colour key's hex, or None.
pub fn heraldry_hex(key: &str) -> Option<&'static str> {
    HERALDRY_HEX.iter().find(|(k, _)| *k == key).map(|(_, h)| *h)
}
