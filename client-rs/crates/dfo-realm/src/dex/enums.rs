//! The game's enums the Enemy Expansion tables read, as the JS holds them. Each is a private copy of a table another
//! module owns; `tests/dex.rs` holds every copy to the JS's.
// shortcut: private copy of src/characters/mobile/mobileTypes.js:MOBILE_TYPES, src/characters/enemy/enemyTargets.js:MOBILE_TEAMS,
// src/characters/enemy/enemyBasics.js:MOBILE_BEHAVIOUR, src/combat/formulas.js:ENEMY_GROUPS/GROUP_BITS, src/systems/spellcast.js:EFFECT_FLAGS,
// src/systems/skills.js:SKILLS, src/characters/weapons.js:WEAPON_MATERIALS, src/formats/mapsFile.js:DUNGEON_TYPES, src/systems/encounters.js:CLIMATE_TABLE, dedupe at merge.

/// `MOBILE_TYPES` (src/characters/mobile/mobileTypes.js), in its key order.
pub const MOBILE_TYPES: &[(&str, i64)] = &[
    ("Rat", 0),
    ("Imp", 1),
    ("Spriggan", 2),
    ("GiantBat", 3),
    ("GrizzlyBear", 4),
    ("SabertoothTiger", 5),
    ("Spider", 6),
    ("Orc", 7),
    ("Centaur", 8),
    ("Werewolf", 9),
    ("Nymph", 10),
    ("Slaughterfish", 11),
    ("OrcSergeant", 12),
    ("Harpy", 13),
    ("Wereboar", 14),
    ("SkeletalWarrior", 15),
    ("Giant", 16),
    ("Zombie", 17),
    ("Ghost", 18),
    ("Mummy", 19),
    ("GiantScorpion", 20),
    ("OrcShaman", 21),
    ("Gargoyle", 22),
    ("Wraith", 23),
    ("OrcWarlord", 24),
    ("FrostDaedra", 25),
    ("FireDaedra", 26),
    ("Daedroth", 27),
    ("Vampire", 28),
    ("DaedraSeducer", 29),
    ("VampireAncient", 30),
    ("DaedraLord", 31),
    ("Lich", 32),
    ("AncientLich", 33),
    ("Dragonling", 34),
    ("FireAtronach", 35),
    ("IronAtronach", 36),
    ("FleshAtronach", 37),
    ("IceAtronach", 38),
    ("Horse_Invalid", 39),
    ("Dragonling_Alternate", 40),
    ("Dreugh", 41),
    ("Lamia", 42),
    ("Mage", 128),
    ("Spellsword", 129),
    ("Battlemage", 130),
    ("Sorcerer", 131),
    ("Healer", 132),
    ("Nightblade", 133),
    ("Bard", 134),
    ("Burglar", 135),
    ("Rogue", 136),
    ("Acrobat", 137),
    ("Thief", 138),
    ("Assassin", 139),
    ("Monk", 140),
    ("Archer", 141),
    ("Ranger", 142),
    ("Barbarian", 143),
    ("Warrior", 144),
    ("Knight", 145),
    ("Knight_CityWatch", 146),
    ("None", 65535),
];

/// A mobile type's id by its name.
pub fn mobile_type(name: &str) -> i64 {
    MOBILE_TYPES.iter().find(|(n, _)| *n == name).map_or(-1, |(_, v)| *v)
}

/// A mobile type's name by its id (the first key, as `Object.keys(...).find`).
pub fn mobile_type_name(id: f64) -> Option<&'static str> {
    MOBILE_TYPES.iter().find(|(_, v)| *v as f64 == id).map(|(n, _)| *n)
}

/// `isClassicEnemyId` (src/characters/enemy/enemyBasics.js): 0-42 or 128-146.
pub fn is_classic_enemy_id(id: f64) -> bool {
    crate::js::is_integer(id) && ((0.0..=42.0).contains(&id) || (128.0..=146.0).contains(&id))
}

/// `MOBILE_TEAMS` (src/characters/enemy/enemyTargets.js), by value.
pub const MOBILE_TEAMS: &[&str] = &[
    "PlayerEnemy",
    "PlayerAlly",
    "Vermin",
    "Spriggans",
    "Bears",
    "Tigers",
    "Spiders",
    "Orcs",
    "Centaurs",
    "Werecreatures",
    "Nymphs",
    "Aquatic",
    "Harpies",
    "Undead",
    "Giants",
    "Scorpions",
    "Magic",
    "Daedra",
    "Dragonlings",
    "KnightsAndMages",
    "Criminals",
    "CityWatch",
];

/// `MOBILE_BEHAVIOUR` (src/characters/enemy/enemyBasics.js).
pub const MOBILE_BEHAVIOUR: &[(&str, i64)] =
    &[("General", 0), ("Flying", 1), ("Aquatic", 2), ("Spectral", 3), ("Guard", 4)];

/// `MOBILE_AFFINITY` (src/systems/enemyExpansion/dexTables.js), by value.
pub const MOBILE_AFFINITY: &[&str] =
    &["None", "Daylight", "Darkness", "Undead", "Animal", "Daedra", "Golem", "Water", "Human"];

/// `ENEMY_GROUPS` (src/combat/formulas.js).
pub const ENEMY_GROUPS: &[(&str, i64)] = &[("None", -1), ("Undead", 0), ("Daedra", 1), ("Humanoid", 2), ("Animals", 3)];

/// `GROUP_BITS` (src/combat/formulas.js): each group's [bonus, phobia] bits.
pub const GROUP_BITS: [[i32; 2]; 4] = [[1, 16], [2, 32], [4, 64], [8, 128]];

/// `SKELETAL_WARRIOR_INDEX` (src/combat/formulas.js).
pub const SKELETAL_WARRIOR_INDEX: f64 = 15.0;

/// `EFFECT_FLAGS` (src/systems/spellcast.js).
pub const EFFECT_FLAGS: &[(&str, i32)] =
    &[("Paralysis", 1), ("Magic", 2), ("Poison", 4), ("Fire", 8), ("Frost", 16), ("Shock", 32), ("Disease", 64)];

/// `SKILLS` (src/systems/skills.js).
pub const SKILLS: &[(&str, i64)] = &[
    ("Medical", 0),
    ("Etiquette", 1),
    ("Streetwise", 2),
    ("Jumping", 3),
    ("Orcish", 4),
    ("Harpy", 5),
    ("Giantish", 6),
    ("Dragonish", 7),
    ("Nymph", 8),
    ("Daedric", 9),
    ("Spriggan", 10),
    ("Centaurian", 11),
    ("Impish", 12),
    ("Lockpicking", 13),
    ("Mercantile", 14),
    ("Pickpocket", 15),
    ("Stealth", 16),
    ("Swimming", 17),
    ("Climbing", 18),
    ("Backstabbing", 19),
    ("Dodging", 20),
    ("Running", 21),
    ("Destruction", 22),
    ("Restoration", 23),
    ("Illusion", 24),
    ("Alteration", 25),
    ("Thaumaturgy", 26),
    ("Mysticism", 27),
    ("ShortBlade", 28),
    ("LongBlade", 29),
    ("HandToHand", 30),
    ("Axe", 31),
    ("BluntWeapon", 32),
    ("Archery", 33),
    ("CriticalStrike", 34),
];

/// A skill's number by its name (`SKILLS[name]`).
pub fn skill(name: &str) -> i64 {
    SKILLS.iter().find(|(n, _)| *n == name).map_or(-1, |(_, v)| *v)
}

/// `CAREER_SKILLS` (src/systems/enemyExpansion/dexTables.js): SKILLS with the enum's None (-1) and Count (35).
pub fn career_skills() -> Vec<(&'static str, i64)> {
    let mut v = vec![("None", -1)];
    v.extend_from_slice(SKILLS);
    v.push(("Count", 35));
    v
}

/// `WEAPON_MATERIALS` (src/characters/weapons.js).
pub const WEAPON_MATERIALS: &[(&str, i64)] = &[
    ("None", -1),
    ("Iron", 0),
    ("Steel", 1),
    ("Silver", 2),
    ("Elven", 3),
    ("Dwarven", 4),
    ("Mithril", 5),
    ("Adamantium", 6),
    ("Ebony", 7),
    ("Orcish", 8),
    ("Daedric", 9),
];

/// `DUNGEON_TYPES` (src/formats/mapsFile.js), by value 0..18 (NoDungeon, 255, aside).
pub const DUNGEON_TYPES: &[&str] = &[
    "Crypt",
    "OrcStronghold",
    "HumanStronghold",
    "Prison",
    "DesecratedTemple",
    "Mine",
    "NaturalCave",
    "Coven",
    "VampireHaunt",
    "Laboratory",
    "HarpyNest",
    "RuinedCastle",
    "SpiderNest",
    "GiantStronghold",
    "DragonsDen",
    "BarbarianStronghold",
    "VolcanicCaves",
    "ScorpionNest",
    "Cemetery",
];

/// `CLIMATE_TABLE` (src/systems/encounters.js): a climate's [city night, day, night] encounter table indices.
pub const CLIMATE_TABLE: &[(i64, [i64; 3])] = &[
    (224, [20, 21, 22]),
    (225, [20, 21, 22]),
    (226, [23, 24, 25]),
    (227, [26, 27, 28]),
    (229, [29, 30, 31]),
    (228, [32, 33, 34]),
    (230, [32, 33, 34]),
    (231, [32, 33, 34]),
    (232, [35, 36, 37]),
];

/// A climate's band, as `CLIMATE_TABLE.get(climateIndex)`.
pub fn climate_band(climate: f64) -> Option<[i64; 3]> {
    CLIMATE_TABLE.iter().find(|(c, _)| *c as f64 == climate).map(|(_, b)| *b)
}
