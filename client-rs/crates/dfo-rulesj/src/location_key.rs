//! A location's MapTable key off its buildings (src/world/locationKey.js): a bit per temple's divine (a templar order
//! read as its divine), per shop's kind and per guild hall's faction, as the MapTable's key names a place's services.

/// BUILDING_TYPES.Temple and BUILDING_TYPES.GuildHall (src/world/buildingNames.js).
pub const TEMPLE: i64 = 14;
pub const GUILD_HALL: i64 = 11;

/// DIVINE_KEY_BITS: a divine's faction -> its temple's bit (byte 0).
pub const DIVINE_KEY_BITS: [(i64, u32); 8] = [(26, 0), (21, 1), (29, 2), (27, 3), (35, 4), (24, 5), (33, 6), (22, 7)];
/// TEMPLE_ORDER_DIVINE: a temple order's faction -> its divine.
pub const TEMPLE_ORDER_DIVINE: [(i64, i64); 8] =
    [(92, 26), (82, 21), (98, 29), (94, 27), (36, 35), (88, 24), (106, 33), (84, 22)];
/// BUILDING_KEY_BITS: a shop's building type -> its bit.
pub const BUILDING_KEY_BITS: [(i64, u32); 12] =
    [(15, 8), (13, 9), (2, 10), (0, 11), (3, 12), (5, 13), (6, 14), (8, 15), (10, 16), (12, 22), (16, 23), (9, 24)];
/// GUILD_KEY_BITS: a guild hall's faction -> its bit: the ten knightly orders one bit, the Mages and Fighters Guilds.
pub const GUILD_KEY_BITS: [(i64, u32); 12] = [
    (368, 17),
    (408, 17),
    (409, 17),
    (410, 17),
    (411, 17),
    (413, 17),
    (414, 17),
    (415, 17),
    (416, 17),
    (417, 17),
    (40, 18),
    (41, 21),
];

fn of<T: Copy>(table: &[(i64, T)], k: i64) -> Option<T> {
    table.iter().find(|(a, _)| *a == k).map(|(_, b)| *b)
}

/// A building as the key reads it: its type and its faction (none read as -1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KeyBuilding {
    pub building_type: Option<i64>,
    pub faction_id: Option<i64>,
}

/// locationKeyOf: the key off a location's buildings.
pub fn location_key_of(buildings: &[KeyBuilding]) -> u32 {
    let mut key = 0u32;
    for b in buildings {
        let f = b.faction_id.unwrap_or(-1);
        let bit = match b.building_type {
            Some(TEMPLE) => of(&DIVINE_KEY_BITS, of(&TEMPLE_ORDER_DIVINE, f).unwrap_or(f)),
            Some(GUILD_HALL) => of(&GUILD_KEY_BITS, f),
            Some(t) => of(&BUILDING_KEY_BITS, t),
            None => None,
        };
        if let Some(bit) = bit {
            key |= 1 << bit;
        }
    }
    key
}
