//! A province's people (`// src/world/tamrielPeople.js`): the name bank its townsfolk, strangers and quest people are
//! named from, by the province's race through GetNameBank's law (characters/nameHelper.js: an Argonian takes the
//! Imperial bank); the Imperial Province, which no race claims, takes the Imperial bank.

/// The name banks (nameHelper.js BANK_TYPES).
pub const BANK_BRETON: u8 = 0;
pub const BANK_REDGUARD: u8 = 1;
pub const BANK_NORD: u8 = 2;
pub const BANK_DARK_ELF: u8 = 3;
pub const BANK_HIGH_ELF: u8 = 4;
pub const BANK_WOOD_ELF: u8 = 5;
pub const BANK_KHAJIIT: u8 = 6;
pub const BANK_IMPERIAL: u8 = 7;

/// The provinces' keys and races (tamrielGeography.js PROVINCES); None: no race claims it.
pub const PROVINCE_RACES: [(&str, Option<&str>); 9] = [
    ("HighRock", Some("Breton")),
    ("Hammerfell", Some("Redguard")),
    ("Skyrim", Some("Nord")),
    ("Morrowind", Some("DarkElf")),
    ("Imperial", None),
    ("BlackMarsh", Some("Argonian")),
    ("Elsweyr", Some("Khajiit")),
    ("Valenwood", Some("WoodElf")),
    ("Sumurset", Some("HighElf")),
];

/// GetNameBank over a race key (`getNameBank`): an Argonian the Imperial bank, an unknown race the Breton.
pub fn name_bank_of_race(race: &str) -> u8 {
    match race {
        "Redguard" => BANK_REDGUARD,
        "Nord" => BANK_NORD,
        "DarkElf" => BANK_DARK_ELF,
        "HighElf" => BANK_HIGH_ELF,
        "WoodElf" => BANK_WOOD_ELF,
        "Khajiit" => BANK_KHAJIIT,
        "Argonian" => BANK_IMPERIAL,
        _ => BANK_BRETON,
    }
}

/// A province's name bank by its key (`provinceNameBank`), or None for no province.
pub fn province_name_bank(key: &str) -> Option<u8> {
    let (_, race) = PROVINCE_RACES.iter().find(|p| p.0 == key)?;
    Some(race.map_or(BANK_IMPERIAL, name_bank_of_race))
}
