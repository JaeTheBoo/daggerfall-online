//! A building's name (src/world/buildingNames.js `generateBuildingName`, DFU's GenerateBuildingName): the shop and
//! tavern tables, the singletons and the `%cn`/`%ef`/`%rt` pass.

use dfo_items::dfrandom::DfRandom;

/// buildingNames.js `EMPIRE_BANK_OF`: online, every bank is the Empire's.
pub const EMPIRE_BANK_OF: &str = "the Empire";

pub const STORES_A: [&str; 19] = [
    "%ef's",
    "%cn's Best",
    "The Essential",
    "Lord %ef's",
    "The Adventurer's",
    "The Odd",
    "%ef's Finest",
    "Bargain",
    "Vintage",
    "The Emperor's",
    "%cn",
    "%ef's General",
    "The Superior",
    "%ef's Quality",
    "First Class",
    "The %rt's",
    "The Champion",
    "Doctor %ef's",
    "Lady %ef's",
];
pub const TAVERNS_A: [&str; 36] = [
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
pub const TAVERNS_B: [&str; 36] = [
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
pub const GENERAL_STORES_B: [&str; 15] = [
    "Supplies",
    "Supply Store",
    "Gear",
    "Gear Store",
    "Equipment",
    "Equipment Store",
    "Sundries",
    "Provisions",
    "Merchandise",
    "General Store",
    "Retail Store",
    "Trading Post",
    "Market",
    "Wares",
    "Warehouse",
];
pub const WEAPON_STORES_B: [&str; 10] = [
    "Weapons",
    "Weaponry",
    "Arms",
    "Armaments",
    "Arsenal",
    "Armsmaker",
    "Blades",
    "Blacksmith",
    "Metalsmith",
    "Weaponsmith",
];
pub const ARMOR_STORES_B: [&str; 12] = [
    "Armory",
    "Mail",
    "Shielding",
    "Armor",
    "Shields",
    "Aegis",
    "Metalworks",
    "Blacksmith",
    "Metalsmith",
    "Armorer",
    "Smith",
    "Smithy",
];
pub const BOOK_STORES_B: [&str; 8] =
    ["Books", "Bookstore", "Bookshop", "Book Dealer", "Book Center", "Bookseller", "Bookstall", "Incunabula"];
pub const CLOTHING_STORES_B: [&str; 11] = [
    "Clothing",
    "Clothes",
    "Garments",
    "Apparel",
    "Costumes",
    "Vestments",
    "Attire",
    "Fashion",
    "Tailoring",
    "Outfits",
    "Finery",
];
pub const ALCHEMY_STORES_B: [&str; 23] = [
    "Herbs",
    "Potherbs",
    "Spices",
    "Remedies",
    "Antidotes",
    "Physics",
    "Medicines",
    "Potions",
    "Tinctures",
    "Medicaments",
    "Elixirs",
    "Pharmacy",
    "Apothecary",
    "Unguents",
    "Medicinal Agents",
    "Herb Garden",
    "Pharmaceuticals",
    "Chemistry",
    "Chemicals",
    "Experimental Products",
    "Alchemistry",
    "Alchemical Solutions",
    "Metallurgy",
];
pub const GEM_STORES_B: [&str; 10] = [
    "Gems",
    "Gemstones",
    "Jewelry",
    "Jewels",
    "Precious Stones",
    "Bijoutry",
    "Jewelers",
    "Jewel Box",
    "Jewelry Shop",
    "Gemcutter",
];
pub const PAWN_STORES_B: [&str; 8] = [
    "Pawnshop",
    "Pawnbrokers",
    "Used Supplies",
    "Used Gear",
    "Used Equipment",
    "Used Merchandise",
    "Hockshop",
    "Antiquities",
];
pub const FURNITURE_STORES_B: [&str; 9] = [
    "Furniture",
    "Furnishings",
    "Interior Design",
    "Furniture Shop",
    "Decor",
    "Carpentry",
    "Woodworking",
    "Crafts",
    "Woodwork",
];
pub const LIBRARY_STORES_B: [&str; 8] =
    ["Library", "Bookroom", "Athenaeum", "Public Library", "Historians", "Bookroom", "Seminary", "Lyceum"];

/// buildingNames.js `RULER_TITLES` / `rulerTitle`: DFU's twelve, then the provinces' four; "Lord" for any other.
pub fn ruler_title(ruler: i64) -> &'static str {
    const T: [&str; 16] = [
        "King",
        "Queen",
        "Duke",
        "Duchess",
        "Marquis",
        "Marquise",
        "Count",
        "Countess",
        "Baron",
        "Baroness",
        "Lord",
        "Lady",
        "High King",
        "High Queen",
        "Emperor",
        "Empress",
    ];
    usize::try_from(ruler - 1).ok().and_then(|i| T.get(i)).copied().unwrap_or("Lord")
}

/// buildingNames.js `STORE_B`: a shop type's second half.
fn store_b(t: i64) -> Option<&'static [&'static str]> {
    Some(match t {
        9 => &GENERAL_STORES_B,
        13 => &WEAPON_STORES_B,
        2 => &ARMOR_STORES_B,
        5 => &BOOK_STORES_B,
        6 => &CLOTHING_STORES_B,
        0 => &ALCHEMY_STORES_B,
        8 => &GEM_STORES_B,
        12 => &PAWN_STORES_B,
        7 => &FURNITURE_STORES_B,
        10 => &LIBRARY_STORES_B,
        _ => return None,
    })
}

/// generateBuildingName's `opts`: the town shown, the region's name bank for `%ef`, the regent for `%rt`, and the
/// faction names a guild hall and a temple print.
#[derive(Default)]
pub struct NameOpts<'a> {
    pub location_name: String,
    pub name_bank: usize,
    pub regent_ruler: i64,
    pub faction_id: i64,
    pub faction_name: Option<&'a dyn Fn(i64) -> Option<String>>,
    pub temple_name: Option<&'a dyn Fn(i64) -> Option<String>>,
    /// `palaceName(locationName)`: the capital's own TEXT.RSC palace, else None.
    pub palace_name: Option<String>,
}

fn pick(rng: &mut DfRandom, list: &[&str]) -> String {
    list[rng.range(0, list.len() as i64).unwrap_or(0) as usize].to_string()
}

/// buildingNames.js `generateBuildingName(seed, type, opts)`; "" for a house.
pub fn generate_building_name(seed: i64, t: i64, o: &NameOpts) -> String {
    let mut rng = DfRandom::new(seed as u32);
    let (mut a, mut b, mut singleton);
    b = String::new();
    singleton = false;
    match t {
        1 => return "House for sale".into(),
        15 => {
            b = pick(&mut rng, &TAVERNS_B);
            a = pick(&mut rng, &TAVERNS_A);
        }
        3 => {
            b = EMPIRE_BANK_OF.into();
            a = "The Bank of".into();
        }
        11 => {
            a = o.faction_name.and_then(|f| f(o.faction_id)).unwrap_or_default();
            singleton = true;
        }
        14 => {
            a = o.temple_name.and_then(|f| f(o.faction_id)).unwrap_or_default();
            singleton = true;
        }
        16 => {
            a = o.palace_name.clone().unwrap_or_else(|| "Palace".into());
            singleton = true;
        }
        23 => {
            a = "City Wall".into();
            singleton = true;
        }
        _ => {
            let Some(list) = store_b(t) else { return String::new() };
            b = pick(&mut rng, list);
            a = pick(&mut rng, &STORES_A);
        }
    }
    a = a.replace("%cn", &o.location_name);
    if a.contains("%ef") {
        // the classic macro-expansion burn
        rng.rand();
        a = a.replace("%ef", &dfo_tail::revenant::record::first_name(&mut rng, o.name_bank, false));
    }
    if a.contains("%rt") {
        a = a.replace("%rt", ruler_title(o.regent_ruler));
    }
    if singleton {
        a
    } else {
        format!("{a} {b}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_the_js() {
        // node: generateBuildingName(seed, type, { locationName: 'Daggerfall', nameBank: 1, regentRuler: 2, ... })
        let f = |id: i64| Some(format!("F{id}"));
        let tm = |id: i64| Some(format!("T{id}"));
        let o = NameOpts {
            location_name: "Daggerfall".into(),
            name_bank: 1,
            regent_ruler: 2,
            faction_name: Some(&f),
            temple_name: Some(&tm),
            ..NameOpts::default()
        };
        let js = [
            (0, 0, "Doctor Rochem's Herbs"),
            (12345, 0, "Mhirdan's Quality Medicaments"),
            (1, 2, "Daggerfall's Best Shielding"),
            (99999, 2, "The Adventurer's Metalsmith"),
            (7, 5, "The Essential Book Center"),
            (12345, 6, "Mhirdan's Quality Fashion"),
            (99999, 7, "The Adventurer's Interior Design"),
            (7, 8, "The Essential Precious Stones"),
            (12345, 9, "Mhirdan's Quality Gear Store"),
            (1, 10, "Daggerfall's Best Seminary"),
            (7, 12, "The Essential Used Equipment"),
            (0, 13, "Doctor Rochem's Weapons"),
            (1, 14, "T0"),
            (7, 15, "The Restless Guard"),
            (99999, 15, "The Pig and Jug"),
            (0, 16, "Palace"),
            (1, 1, "House for sale"),
            (7, 11, "F0"),
            (0, 17, ""),
            (1, 23, "City Wall"),
        ];
        for (seed, t, want) in js {
            assert_eq!(generate_building_name(seed, t, &o), want, "seed {seed} type {t}");
        }
        assert_eq!(generate_building_name(4, 3, &o), "The Bank of the Empire");
        assert_eq!((ruler_title(2), ruler_title(15), ruler_title(0)), ("Queen", "Emperor", "Lord"));
    }
}
