//! The fifty's Morrowind bodies (`src/systems/enemyExpansion/dexBodies.js`): each monster's creature match or its
//! declared miss, and the person law's exceptions. The doors they register on are the mobiles crate's.

/// A monster's body: Morrowind creature ids to try in order, or why it has none; `veil` a spectral's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreatureMatch {
    /// The JS record's `creature`.
    pub creature: &'static [&'static str],
    /// The JS record's `miss`.
    pub miss: Option<&'static str>,
    /// The JS record's `veil`.
    pub veil: bool,
}

const fn hit(c: &'static [&'static str]) -> CreatureMatch {
    CreatureMatch { creature: c, miss: None, veil: false }
}
const fn miss(m: &'static str) -> CreatureMatch {
    CreatureMatch { creature: &[], miss: Some(m), veil: false }
}

/// src/systems/enemyExpansion/dexBodies.js `DEX_CREATURE_MATCH`.
pub const DEX_CREATURE_MATCH: &[(i64, CreatureMatch)] = &[
    (256, hit(&["goblin_grunt"])),
    (257, miss("a flyer - no homunculus flies Morrowind")),
    (258, miss("a lizard man is a person - Morrowind's Argonian (DEX_PERSON_FOES), never a creature")),
    (259, miss("a lizard man is a person")),
    (260, miss("no bat walks Morrowind")),
    (261, miss("no medusa")),
    (262, hit(&["bm_wolf_grey"])),
    (263, hit(&["bm_wolf_snow_unique", "bm_wolf_grey"])),
    (264, miss("no hell hound")),
    (265, miss("no grotesque")),
    (266, hit(&["skeleton warrior", "skeleton"])),
    (267, miss("no dog")),
    (268, miss("no nymph")),
    (269, miss("no minotaur")),
    (270, hit(&["atronach_storm"])),
    (271, miss("no giant spider (the centurion spider is a Dwemer machine)")),
    (272, hit(&["bm_ice_troll"])),
    (273, CreatureMatch { creature: &["ancestor_ghost"], miss: None, veil: true }),
    (274, CreatureMatch { creature: &["ancestor_ghost"], miss: None, veil: true }),
    (
        275,
        miss(
            "a named spectral keeps his own sprite (MWNPC13) - the body is the stock ghost's, and he is no stock ghost",
        ),
    ),
    (276, miss("no fire daemon")),
    (277, hit(&["bonewalker"])),
    (278, hit(&["bm_frost_boar"])),
    (279, miss("Morrowind's dreugh swims, and this one walks")),
    (280, miss("no great cat")),
    (281, hit(&["mudcrab"])),
    (282, hit(&["ogrim"])),
    (283, miss("no will-o'-wisp")),
    (284, hit(&["atronach_frost"])),
    (285, hit(&["dremora"])),
    (286, hit(&["atronach_storm"])),
    (287, hit(&["bonewalker_greater", "bonewalker"])),
    (288, hit(&["scamp"])),
    (289, hit(&["centurion_sphere"])),
    (290, hit(&["centurion_steam"])),
];

const NO_RIDE: &str = "a rider - its horse is its sprite's, and no person's body rides";

/// A person foe's exception: its race, or why its sprite stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PersonFoe {
    /// The JS record's `race`.
    pub race: Option<&'static str>,
    /// The JS record's `sprite`.
    pub sprite: Option<&'static str>,
}

/// src/systems/enemyExpansion/dexBodies.js `DEX_PERSON_FOES`.
pub const DEX_PERSON_FOES: &[(i64, PersonFoe)] = &[
    (258, PersonFoe { race: Some("Argonian"), sprite: None }),
    (259, PersonFoe { race: Some("Argonian"), sprite: None }),
    (386, PersonFoe { race: None, sprite: Some(NO_RIDE) }),
    (387, PersonFoe { race: None, sprite: Some(NO_RIDE) }),
    (392, PersonFoe { race: None, sprite: Some(NO_RIDE) }),
    (397, PersonFoe { race: None, sprite: Some(NO_RIDE) }),
    (398, PersonFoe { race: None, sprite: Some(NO_RIDE) }),
];

/// A monster's creature match.
pub fn creature_match(id: f64) -> Option<&'static CreatureMatch> {
    DEX_CREATURE_MATCH.iter().find(|(k, _)| *k as f64 == id).map(|(_, m)| m)
}

/// A person foe's exception.
pub fn person_foe(id: f64) -> Option<&'static PersonFoe> {
    DEX_PERSON_FOES.iter().find(|(k, _)| *k as f64 == id).map(|(_, m)| m)
}
