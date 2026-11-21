//! The small game tables the town's modules read, ported as constants (`conformance/society_town.fixture.mjs` checks
//! each against the JS): the building types (src/world/buildingNames.js), the class and creature numbers
//! (src/characters/mobile/mobileTypes.js), the navgrid's cell (src/world/city/cityNavigation.js), the guilds' factions
//! (src/systems/guild/guilds.js, src/systems/guild/guildVariants.js), the name banks (src/characters/nameHelper.js), the theatres (src/world/worldWide/worldGrid.js, src/formats/mapsTables.js) and the
//! holidays (src/systems/holidayTables.js).

/// `BUILDING_TYPES`, the ones the town reads.
pub mod building {
    pub const ALCHEMIST: f64 = 0.0;
    pub const HOUSE_FOR_SALE: f64 = 1.0;
    pub const ARMORER: f64 = 2.0;
    pub const BANK: f64 = 3.0;
    pub const BOOKSELLER: f64 = 5.0;
    pub const CLOTHING_STORE: f64 = 6.0;
    pub const FURNITURE_STORE: f64 = 7.0;
    pub const GEM_STORE: f64 = 8.0;
    pub const GENERAL_STORE: f64 = 9.0;
    pub const LIBRARY: f64 = 10.0;
    pub const GUILD_HALL: f64 = 11.0;
    pub const PAWN_SHOP: f64 = 12.0;
    pub const WEAPON_SMITH: f64 = 13.0;
    pub const TEMPLE: f64 = 14.0;
    pub const TAVERN: f64 = 15.0;
    pub const PALACE: f64 = 16.0;
    pub const HOUSE1: f64 = 17.0;
    pub const HOUSE6: f64 = 22.0;
    pub const SHIP: f64 = 24.0;
}

/// `MOBILE_TYPES`: the eighteen classes (128-145).
pub mod mobile {
    pub const MAGE: i32 = 128;
    pub const SPELLSWORD: i32 = 129;
    pub const BATTLEMAGE: i32 = 130;
    pub const SORCERER: i32 = 131;
    pub const HEALER: i32 = 132;
    pub const NIGHTBLADE: i32 = 133;
    pub const BARD: i32 = 134;
    pub const BURGLAR: i32 = 135;
    pub const ROGUE: i32 = 136;
    pub const ACROBAT: i32 = 137;
    pub const THIEF: i32 = 138;
    pub const ASSASSIN: i32 = 139;
    pub const MONK: i32 = 140;
    pub const ARCHER: i32 = 141;
    pub const RANGER: i32 = 142;
    pub const BARBARIAN: i32 = 143;
    pub const WARRIOR: i32 = 144;
    pub const KNIGHT: i32 = 145;
}

/// The navgrid's cell (m), and half of it.
pub const NAV_CELL: f64 = 1.6;
pub const HALF_CELL: f64 = 0.8;

/// `GUILDS.MagesGuild.factionId`, `GUILDS.FightersGuild.factionId`.
pub const MAGES_GUILD: f64 = 40.0;
pub const FIGHTERS_GUILD: f64 = 41.0;
/// `ORDERS`: the ten knightly orders' factions, in the JS's key order.
pub const ORDERS: [(&str, f64); 10] = [
    ("Horn", 411.0),
    ("Dragon", 368.0),
    ("Flame", 410.0),
    ("Hawk", 417.0),
    ("Owl", 413.0),
    ("Rose", 409.0),
    ("Wheel", 415.0),
    ("Candle", 408.0),
    ("Raven", 414.0),
    ("Scarab", 416.0),
];

/// `ORDER_FACTIONS.has(f)`.
pub fn is_order_faction(f: f64) -> bool {
    ORDERS.iter().any(|(_, o)| *o == f)
}

/// `BANK_TYPES.Imperial`.
pub const BANK_IMPERIAL: i32 = 7;
/// `GENDERS`.
pub const MALE: i32 = 0;
pub const FEMALE: i32 = 1;

/// `getNameBank(race)`: a race's bank (an Argonian the Imperial bank; anything else unknown the Breton).
pub fn name_bank_of_race(race: &str) -> i32 {
    match race {
        "Breton" => 0,
        "Redguard" => 1,
        "Nord" => 2,
        "DarkElf" => 3,
        "HighElf" => 4,
        "WoodElf" => 5,
        "Khajiit" => 6,
        "Argonian" => BANK_IMPERIAL,
        _ => 0,
    }
}

/// `THEATRE_KEYS`: the Bay's theatre, then the provinces past it.
pub const THEATRE_KEYS: [&str; 10] = [
    "IliacBay",
    "HighRock",
    "Hammerfell",
    "Skyrim",
    "Morrowind",
    "Sumurset",
    "Valenwood",
    "Elsweyr",
    "BlackMarsh",
    "Imperial",
];
/// The Bay's regions, and the provinces' after them (src/formats/mapsTables.js BAY_REGION_COUNT, PROVINCE_REGION_NAMES).
pub const BAY_REGION_COUNT: f64 = 62.0;
pub const PROVINCE_REGIONS: f64 = 9.0;

/// `theatreOfRegion(r)`: 0 the Bay's, 1.. a province's, -1 none.
pub fn theatre_of_region(r: f64) -> f64 {
    if r.fract() != 0.0 || !r.is_finite() || r < 0.0 {
        -1.0
    } else if r < BAY_REGION_COUNT {
        0.0
    } else if r < BAY_REGION_COUNT + PROVINCE_REGIONS {
        r - BAY_REGION_COUNT + 1.0
    } else {
        -1.0
    }
}

/// `HOLIDAY_DAYS_OF_YEAR`.
pub const HOLIDAY_DAYS_OF_YEAR: [f64; 53] = [
    1.0, 2.0, 12.0, 15.0, 16.0, 18.0, 32.0, 35.0, 38.0, 46.0, 57.0, 58.0, 67.0, 69.0, 85.0, 86.0, 91.0, 103.0, 110.0,
    118.0, 127.0, 129.0, 140.0, 150.0, 151.0, 166.0, 173.0, 174.0, 190.0, 192.0, 200.0, 209.0, 212.0, 221.0, 224.0,
    231.0, 237.0, 243.0, 246.0, 252.0, 259.0, 275.0, 283.0, 293.0, 300.0, 303.0, 308.0, 318.0, 320.0, 345.0, 348.0,
    354.0, 355.0,
];
/// `REGION_CELEBRATING_HOLIDAY`: each holiday's region plus one (0xff: every region).
pub const REGION_CELEBRATING_HOLIDAY: [f64; 53] = [
    255.0, 25.0, 1.0, 255.0, 29.0, 5.0, 25.0, 6.0, 60.0, 255.0, 41.0, 26.0, 255.0, 2.0, 25.0, 1.0, 14.0, 18.0, 20.0,
    255.0, 255.0, 28.0, 33.0, 31.0, 44.0, 255.0, 18.0, 35.0, 255.0, 56.0, 255.0, 1.0, 48.0, 41.0, 11.0, 22.0, 255.0,
    255.0, 17.0, 23.0, 20.0, 1.0, 255.0, 19.0, 255.0, 51.0, 60.0, 46.0, 255.0, 255.0, 1.0, 45.0, 24.0,
];

/// A holiday's row: its id (1..53) and the region keeping it (plus one; 0xff every region).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Holiday {
    pub id: f64,
    pub region: f64,
}

/// `holidayOn(dayOfYear)`: the holiday on a day of the year, or none. The first row of a day wins, as the JS map's
/// last write does not: no two rows share a day.
pub fn holiday_on(day_of_year: f64) -> Option<Holiday> {
    HOLIDAY_DAYS_OF_YEAR
        .iter()
        .position(|&d| d == day_of_year)
        .map(|i| Holiday { id: i as f64 + 1.0, region: REGION_CELEBRATING_HOLIDAY[i] })
}

/// `holidayKeptIn(row, regionIndex)`.
pub fn holiday_kept_in(row: &Holiday, region_index: f64) -> bool {
    row.region == 255.0 || row.region == region_index + 1.0
}

/// `dayOfYearFromMinutes(gameMinutes)`: 1..360 (a JS `%`, so a negative minute answers a day below one).
pub fn day_of_year_from_minutes(minutes: f64) -> f64 {
    ((minutes % (360.0 * 1440.0)) / 1440.0).floor() + 1.0
}
