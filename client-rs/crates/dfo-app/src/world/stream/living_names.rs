//! The names the living world's towns past the Bay carry: a capital's own (src/world/tamrielCapitals.js CAPITALS
//! `name`) and a countryside place's (src/world/tamrielCountry.js countryName, its province's bank and its pixel's
//! seed as src/scenes/tamrielPlacesHost.js countryRollAt hands them).

use dfo_items::dfrandom::DfRandom;
use dfo_tail::revenant::data::NAME_BANKS;

/// tamrielCapitals.js CAPITALS: each capital's key, its own name and its province (THEATRE_KEYS' word), in order.
pub const CAPITAL_NAMES: [(&str, &str, &str); 7] = [
    ("imperial-city", "Imperial City", "Imperial"),
    ("solitude", "Solitude", "Skyrim"),
    ("mournhold", "Mournhold", "Morrowind"),
    ("alinor", "Alinor", "Sumurset"),
    ("falinesti", "Falinesti", "Valenwood"),
    ("torval", "Torval", "Elsweyr"),
    ("helstrom", "Helstrom", "BlackMarsh"),
];

/// A capital's name and province by its key.
pub fn capital_name(key: &str) -> Option<(&'static str, &'static str)> {
    CAPITAL_NAMES.iter().find(|c| c.0 == key).map(|c| (c.1, c.2))
}

/// tamrielCountry.js COUNTRY_SALT.
pub const COUNTRY_SALT: u32 = 0xc0c7;

/// tamrielCountry.js countryNameSeed.
pub fn country_name_seed(px: i32, py: i32) -> u32 {
    dfo_scene::dungeon::hash32(&[COUNTRY_SALT, px as u32, py as u32, 3])
}

const TEMPLE_EPITHETS: [&str; 12] = [
    "Sacred",
    "Holy",
    "Blessed",
    "Eternal",
    "Perpetual",
    "Singing",
    "Weeping",
    "Wailing",
    "Burning",
    "Gentle",
    "Silent",
    "Shining",
];
const TEMPLE_NOUNS: [&str; 12] =
    ["Oracle", "Omen", "Relic", "Idol", "Prophet", "Soul", "Star", "Rebirth", "Ascension", "Flame", "Vigil", "Tree"];
const TEMPLE_GODS: [&str; 8] = ["Akatosh", "Arkay", "Dibella", "Julianos", "Kynareth", "Mara", "Stendarr", "Zenithar"];
const TAVERN_KINDS: [&str; 5] = ["Tavern", "Inn", "Pub", "Hostel", "Lodge"];
/// src/world/buildingNames.js tavernsA and tavernsB, DFU's own English (the JS reads them withBaseText).
const TAVERNS_A: [&str; 36] = [
    "The Queen's",
    "The King's",
    "The Dirty",
    "The Black",
    "The Mole and",
    "The Green",
    "The Red",
    "The Gold",
    "The White",
    "The Silver",
    "The Crimson",
    "The Flying",
    "The Dancing",
    "The Laughing",
    "The Restless",
    "The Thirsty",
    "The Unfortunate",
    "The Lucky",
    "The Devil's",
    "The Rusty",
    "The Howling",
    "The Screaming",
    "The Bat and",
    "The Lion and",
    "The Lynx and",
    "The Dwarf and",
    "The Beaver and",
    "The Fox and",
    "The Mouse and",
    "The Pig and",
    "The Feather and",
    "The Toad and",
    "The Rat and",
    "The Savage",
    "The Knave and",
    "The Dead",
];
const TAVERNS_B: [&str; 36] = [
    "Chasm",
    "Mug",
    "Pit",
    "Cat",
    "Dog",
    "Goblin",
    "Griffin",
    "Dragon",
    "Ogre",
    "Giant",
    "Djinn",
    "Wolf",
    "Huntsman",
    "Dagger",
    "Skull",
    "Sword",
    "Guard",
    "Dungeon",
    "Helm",
    "Castle",
    "Jug",
    "Bird",
    "Gnome",
    "Hedgehog",
    "Muskrat",
    "Woodchuck",
    "Scorpion",
    "Badger",
    "Goat",
    "Porcupine",
    "Priest",
    "Fawn",
    "Stag",
    "Barbarian",
    "Rascal",
    "Fairy",
];

/// COUNTRY_NAME_FRAMES by MAPS location type.
fn frames(kind: u32) -> &'static [&'static str] {
    match kind {
        1 | 2 => &["%t"],
        3 => &["The %s Farmstead", "Old %f's Farm", "%s Orchard", "%s Grange"],
        5 => &["%e %n of %g"],
        6 => &["%v"],
        8 => &["%s Manor", "%s Hall", "%s Court"],
        9 => &["Shrine of %f", "Altar of %f", "Reliquary of %f", "%f Lodge", "%f Haven", "Shelter of %f"],
        11 => &[
            "The Old %s Place",
            "Old %f's Place",
            "Old %f's Hovel",
            "Old %f's Shack",
            "The Old %s Hovel",
            "The %s Cabin",
        ],
        _ => &[],
    }
}

fn draw<'a>(r: &mut DfRandom, list: &[&'a str]) -> &'a str {
    list[r.rand() as usize % list.len()]
}

fn set(bank: usize, i: usize) -> &'static [&'static str] {
    NAME_BANKS.get(bank).and_then(|b| b.get(i)).copied().unwrap_or(&[])
}

/// nameHelper.js surname on the game's own banks (withGameNameBanks: the Nord's suffix "sen").
fn surname(r: &mut DfRandom, bank: usize) -> String {
    match bank {
        0 | 3..=7 => draw(r, set(bank, 4)).to_owned() + draw(r, set(bank, 5)),
        2 => draw(r, set(2, 0)).to_owned() + draw(r, set(2, 1)) + "sen",
        _ => String::new(),
    }
}

/// tamrielCountry.js gender then nameHelper.js firstName.
fn first_name(r: &mut DfRandom, bank: usize) -> String {
    let female = r.rand() & 1 == 1;
    dfo_tail::revenant::record::first_name(r, bank, female)
}

/// tamrielCountry.js stem: a Nord's surname without its "sen", a bank with no surnames a first name.
fn stem(r: &mut DfRandom, bank: usize) -> String {
    let s = surname(r, bank);
    if s.is_empty() {
        return first_name(r, bank);
    }
    if bank == 2 && s.ends_with("sen") && s.len() > 3 {
        return s[..s.len() - 3].to_owned();
    }
    s
}

/// tamrielCountry.js countryName: its kind's frame round the province's stems, drawn on DFRandom off `seed`; empty for
/// a kind with no frame.
pub fn country_name(kind: u32, bank: u8, seed: u32) -> String {
    let frames = frames(kind);
    if frames.is_empty() {
        return String::new();
    }
    let mut r = DfRandom::new(seed);
    let bank = usize::from(bank);
    let frame = draw(&mut r, frames);
    let mut out = String::new();
    let mut chars = frame.chars().peekable();
    while let Some(c) = chars.next() {
        let tag = match chars.peek() {
            Some(&t) if c == '%' && "sftvecng".contains(t) => t,
            _ => {
                out.push(c);
                continue;
            }
        };
        chars.next();
        let word = match tag {
            's' | 't' => stem(&mut r, bank),
            'f' => first_name(&mut r, bank),
            'v' => {
                let a = draw(&mut r, &TAVERNS_A);
                let b = draw(&mut r, &TAVERNS_B);
                format!("{a} {b} {}", draw(&mut r, &TAVERN_KINDS))
            }
            'e' => draw(&mut r, &TEMPLE_EPITHETS).to_owned(),
            'n' => draw(&mut r, &TEMPLE_NOUNS).to_owned(),
            _ => draw(&mut r, &TEMPLE_GODS).to_owned(),
        };
        out += &word;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_country_place_is_named_by_its_frame() {
        assert_eq!(country_name(4, 2, 7), "", "a labyrinth has no frame");
        let farm = country_name(3, 2, country_name_seed(1600, -300));
        assert!(!farm.is_empty() && !farm.contains('%'), "{farm}");
        assert_eq!(farm, country_name(3, 2, country_name_seed(1600, -300)), "the same seed, the same name");
        let inn = country_name(6, 7, 99);
        assert!(TAVERN_KINDS.iter().any(|k| inn.ends_with(k)), "{inn}");
        assert_eq!(capital_name("solitude"), Some(("Solitude", "Skyrim")));
    }

    /// The JS's own answers (tamrielCountry.js countryName over countryNameSeed), pinned.
    #[test]
    fn country_names_match_the_js() {
        let cases: [(u32, u8, i32, i32, u32, &str); 7] = [
            (3, 2, 1600, -300, 1088459085, "Old Ingmar's Farm"),
            (6, 7, 1, 2, 2129561033, "The Dwarf and Dagger Tavern"),
            (5, 0, -40, 900, 2304272725, "Blessed Relic of Julianos"),
            (11, 1, 2000, 100, 4012234276, "Old Korim's Shack"),
            (9, 6, 5, 5, 2718848561, "Shelter of Natabe"),
            (1, 2, 7, 8, 2867301862, "Fenrarik"),
            (8, 3, 300, -200, 268992223, "Moabain Court"),
        ];
        for (kind, bank, x, y, seed, name) in cases {
            assert_eq!(country_name_seed(x, y), seed);
            assert_eq!(country_name(kind, bank, seed), name);
        }
    }
}
