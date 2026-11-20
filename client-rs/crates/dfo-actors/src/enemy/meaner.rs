//! The two Meaner Monsters edits of the enemy table: src/characters/meanerMonsters.js (the mod as itself,
//! `MEANER_MONSTERS_EDIT`, its rows folded) and src/combat/pcaaoMeanerMonsters.js (the combat overhaul's own,
//! `MEANER_MONSTERS`). A foe is minted from the base row with the edit's fields over it.
//!
//! The tables are written out from the JS; tests/meaner.rs holds every field to it. The sounds and the corpse the
//! row format allows are never set by either table, so they are not carried.

/// The fields one edit writes over a base row (`None`: left as the row has it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Edit {
    pub level: Option<i32>,
    pub min_health: Option<i32>,
    pub max_health: Option<i32>,
    pub armor_value: Option<i32>,
    pub min_damage: Option<i32>,
    pub max_damage: Option<i32>,
    pub min_damage_2: Option<i32>,
    pub max_damage_2: Option<i32>,
    pub min_damage_3: Option<i32>,
    pub max_damage_3: Option<i32>,
}

const NO_EDIT: Edit = Edit {
    level: None,
    min_health: None,
    max_health: None,
    armor_value: None,
    min_damage: None,
    max_damage: None,
    min_damage_2: None,
    max_damage_2: None,
    min_damage_3: None,
    max_damage_3: None,
};

/// The base row's stat fields an edit can change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatRow {
    pub level: i32,
    pub min_health: i32,
    pub max_health: i32,
    pub armor_value: i32,
    pub min_damage: i32,
    pub max_damage: i32,
    pub min_damage_2: i32,
    pub max_damage_2: i32,
    pub min_damage_3: i32,
    pub max_damage_3: i32,
}

impl Edit {
    /// `{ ...baseRow, ...edit }`.
    pub fn over(&self, base: StatRow) -> StatRow {
        StatRow {
            level: self.level.unwrap_or(base.level),
            min_health: self.min_health.unwrap_or(base.min_health),
            max_health: self.max_health.unwrap_or(base.max_health),
            armor_value: self.armor_value.unwrap_or(base.armor_value),
            min_damage: self.min_damage.unwrap_or(base.min_damage),
            max_damage: self.max_damage.unwrap_or(base.max_damage),
            min_damage_2: self.min_damage_2.unwrap_or(base.min_damage_2),
            max_damage_2: self.max_damage_2.unwrap_or(base.max_damage_2),
            min_damage_3: self.min_damage_3.unwrap_or(base.min_damage_3),
            max_damage_3: self.max_damage_3.unwrap_or(base.max_damage_3),
        }
    }
}

fn find(table: &[(i64, Edit)], mobile_type: i64) -> Option<&Edit> {
    table.iter().find(|(id, _)| *id == mobile_type).map(|(_, e)| e)
}

/// `applyMeanerMonsters(mobileType, baseRow, on)`: the mod's own edit (`on`: it is enabled and not beside DEX).
pub fn apply_meaner_monsters(mobile_type: i64, base: StatRow, on: bool) -> StatRow {
    match find(MEANER_MONSTERS_EDIT, mobile_type) {
        Some(e) if on => e.over(base),
        _ => base,
    }
}

/// `meanerMonstersRow(mobileType, baseRow, on)`: the combat overhaul's edit (`on`: `meanerMonstersOn()`).
pub fn meaner_monsters_row(mobile_type: i64, base: StatRow, on: bool) -> StatRow {
    match find(PCAAO_MEANER_MONSTERS, mobile_type) {
        Some(e) if on => e.over(base),
        _ => base,
    }
}

/// `meanerMonstersOn(read, other)`: the overhaul enabled and Meaner Monsters on as itself (`meaner_alone` is
/// `dex/switches.rs meaner_monsters_alone` of its own switch).
pub fn meaner_monsters_on(pcaao_enabled: bool, meaner_alone: bool) -> bool {
    pcaao_enabled && meaner_alone
}

/// The edit `applyMeanerMonsters` writes for a kind, if any.
pub fn meaner_monsters_edit(mobile_type: i64) -> Option<&'static Edit> {
    find(MEANER_MONSTERS_EDIT, mobile_type)
}

/// The edit `meanerMonstersRow` writes for a kind, if any.
pub fn pcaao_meaner_monsters_edit(mobile_type: i64) -> Option<&'static Edit> {
    find(PCAAO_MEANER_MONSTERS, mobile_type)
}

pub const MEANER_MONSTERS_EDIT: &[(i64, Edit)] = &[
    (
        0,
        Edit {
            level: Some(1),
            min_health: Some(15),
            max_health: Some(25),
            armor_value: Some(8),
            min_damage: Some(1),
            max_damage: Some(4),
            ..NO_EDIT
        },
    ),
    (
        3,
        Edit {
            level: Some(2),
            min_health: Some(5),
            max_health: Some(15),
            armor_value: Some(4),
            min_damage: Some(1),
            max_damage: Some(4),
            ..NO_EDIT
        },
    ),
    (
        4,
        Edit {
            min_health: Some(50),
            max_health: Some(100),
            armor_value: Some(7),
            min_damage: Some(1),
            max_damage: Some(2),
            min_damage_2: Some(8),
            max_damage_2: Some(12),
            min_damage_3: Some(10),
            max_damage_3: Some(20),
            ..NO_EDIT
        },
    ),
    (
        5,
        Edit {
            min_health: Some(40),
            max_health: Some(80),
            armor_value: Some(2),
            min_damage: Some(8),
            max_damage: Some(15),
            min_damage_2: Some(8),
            max_damage_2: Some(20),
            min_damage_3: Some(10),
            max_damage_3: Some(25),
            ..NO_EDIT
        },
    ),
    (
        6,
        Edit {
            level: Some(2),
            min_health: Some(20),
            max_health: Some(50),
            armor_value: Some(6),
            min_damage: Some(4),
            max_damage: Some(10),
            ..NO_EDIT
        },
    ),
    (
        7,
        Edit {
            level: Some(6),
            min_health: Some(30),
            max_health: Some(60),
            armor_value: Some(5),
            min_damage: Some(8),
            max_damage: Some(15),
            ..NO_EDIT
        },
    ),
    (
        9,
        Edit {
            level: Some(8),
            min_health: Some(25),
            max_health: Some(50),
            armor_value: Some(1),
            min_damage: Some(8),
            max_damage: Some(10),
            min_damage_2: Some(8),
            max_damage_2: Some(10),
            min_damage_3: Some(15),
            max_damage_3: Some(30),
            ..NO_EDIT
        },
    ),
    (
        12,
        Edit {
            level: Some(9),
            min_health: Some(40),
            max_health: Some(100),
            armor_value: Some(2),
            min_damage: Some(10),
            max_damage: Some(30),
            ..NO_EDIT
        },
    ),
    (
        14,
        Edit {
            level: Some(8),
            min_health: Some(80),
            max_health: Some(120),
            armor_value: Some(7),
            min_damage: Some(5),
            max_damage: Some(8),
            min_damage_2: Some(5),
            max_damage_2: Some(8),
            min_damage_3: Some(10),
            max_damage_3: Some(25),
            ..NO_EDIT
        },
    ),
    (
        16,
        Edit {
            level: Some(10),
            min_health: Some(150),
            max_health: Some(200),
            armor_value: Some(5),
            min_damage: Some(10),
            max_damage: Some(30),
            ..NO_EDIT
        },
    ),
    (
        17,
        Edit {
            level: Some(5),
            min_health: Some(60),
            max_health: Some(100),
            armor_value: Some(7),
            min_damage: Some(1),
            max_damage: Some(5),
            ..NO_EDIT
        },
    ),
    (
        19,
        Edit {
            level: Some(15),
            min_health: Some(120),
            max_health: Some(190),
            armor_value: Some(-2),
            min_damage: Some(5),
            max_damage: Some(15),
            ..NO_EDIT
        },
    ),
    (
        20,
        Edit {
            level: Some(4),
            min_health: Some(15),
            max_health: Some(70),
            armor_value: Some(2),
            min_damage: Some(10),
            max_damage: Some(15),
            ..NO_EDIT
        },
    ),
    (
        21,
        Edit {
            level: Some(15),
            min_health: Some(50),
            max_health: Some(110),
            armor_value: Some(6),
            min_damage: Some(8),
            max_damage: Some(30),
            ..NO_EDIT
        },
    ),
    (
        24,
        Edit {
            level: Some(19),
            min_health: Some(80),
            max_health: Some(150),
            armor_value: Some(-5),
            min_damage: Some(15),
            max_damage: Some(50),
            ..NO_EDIT
        },
    ),
    (
        30,
        Edit {
            level: Some(20),
            min_health: Some(80),
            max_health: Some(200),
            armor_value: Some(-5),
            min_damage: Some(25),
            max_damage: Some(60),
            ..NO_EDIT
        },
    ),
    (
        31,
        Edit {
            level: Some(21),
            min_health: Some(100),
            max_health: Some(240),
            armor_value: Some(-10),
            min_damage: Some(40),
            max_damage: Some(100),
            ..NO_EDIT
        },
    ),
    (
        32,
        Edit {
            level: Some(20),
            min_health: Some(60),
            max_health: Some(200),
            armor_value: Some(-8),
            min_damage: Some(80),
            max_damage: Some(110),
            ..NO_EDIT
        },
    ),
    (
        33,
        Edit {
            level: Some(21),
            min_health: Some(80),
            max_health: Some(210),
            armor_value: Some(-12),
            min_damage: Some(100),
            max_damage: Some(130),
            ..NO_EDIT
        },
    ),
    (
        35,
        Edit {
            level: Some(21),
            min_health: Some(25),
            max_health: Some(130),
            armor_value: Some(6),
            min_damage: Some(5),
            max_damage: Some(15),
            ..NO_EDIT
        },
    ),
    (
        40,
        Edit {
            level: Some(21),
            min_health: Some(140),
            max_health: Some(250),
            armor_value: Some(-12),
            min_damage: Some(50),
            max_damage: Some(150),
            ..NO_EDIT
        },
    ),
];

pub const PCAAO_MEANER_MONSTERS: &[(i64, Edit)] = &[
    (
        0,
        Edit {
            level: Some(1),
            min_health: Some(15),
            max_health: Some(35),
            armor_value: Some(6),
            min_damage: Some(1),
            max_damage: Some(3),
            ..NO_EDIT
        },
    ),
    (
        1,
        Edit {
            level: Some(2),
            min_health: Some(10),
            max_health: Some(20),
            armor_value: Some(3),
            min_damage: Some(2),
            max_damage: Some(13),
            ..NO_EDIT
        },
    ),
    (
        2,
        Edit {
            level: Some(3),
            min_health: Some(25),
            max_health: Some(40),
            armor_value: Some(-2),
            min_damage: Some(2),
            max_damage: Some(8),
            min_damage_2: Some(2),
            max_damage_2: Some(6),
            min_damage_3: Some(3),
            max_damage_3: Some(7),
            ..NO_EDIT
        },
    ),
    (
        3,
        Edit {
            level: Some(2),
            min_health: Some(5),
            max_health: Some(13),
            armor_value: Some(2),
            min_damage: Some(1),
            max_damage: Some(4),
            ..NO_EDIT
        },
    ),
    (
        4,
        Edit {
            level: Some(4),
            min_health: Some(55),
            max_health: Some(110),
            armor_value: Some(8),
            min_damage: Some(4),
            max_damage: Some(8),
            min_damage_2: Some(6),
            max_damage_2: Some(8),
            min_damage_3: Some(6),
            max_damage_3: Some(10),
            ..NO_EDIT
        },
    ),
    (
        5,
        Edit {
            level: Some(4),
            min_health: Some(35),
            max_health: Some(60),
            armor_value: Some(5),
            min_damage: Some(6),
            max_damage: Some(12),
            min_damage_2: Some(6),
            max_damage_2: Some(10),
            min_damage_3: Some(8),
            max_damage_3: Some(14),
            ..NO_EDIT
        },
    ),
    (
        6,
        Edit {
            level: Some(2),
            min_health: Some(12),
            max_health: Some(28),
            armor_value: Some(4),
            min_damage: Some(3),
            max_damage: Some(9),
            ..NO_EDIT
        },
    ),
    (
        7,
        Edit {
            level: Some(6),
            min_health: Some(40),
            max_health: Some(70),
            armor_value: Some(8),
            min_damage: Some(6),
            max_damage: Some(13),
            ..NO_EDIT
        },
    ),
    (
        8,
        Edit {
            level: Some(5),
            min_health: Some(35),
            max_health: Some(65),
            armor_value: Some(7),
            min_damage: Some(7),
            max_damage: Some(16),
            ..NO_EDIT
        },
    ),
    (
        9,
        Edit {
            level: Some(8),
            min_health: Some(30),
            max_health: Some(55),
            armor_value: Some(3),
            min_damage: Some(4),
            max_damage: Some(8),
            min_damage_2: Some(6),
            max_damage_2: Some(8),
            min_damage_3: Some(6),
            max_damage_3: Some(10),
            ..NO_EDIT
        },
    ),
    (
        10,
        Edit {
            level: Some(6),
            min_health: Some(25),
            max_health: Some(45),
            armor_value: Some(0),
            min_damage: Some(2),
            max_damage: Some(8),
            ..NO_EDIT
        },
    ),
    (
        11,
        Edit {
            level: Some(7),
            min_health: Some(25),
            max_health: Some(50),
            armor_value: Some(4),
            min_damage: Some(4),
            max_damage: Some(12),
            ..NO_EDIT
        },
    ),
    (
        12,
        Edit {
            level: Some(9),
            min_health: Some(50),
            max_health: Some(85),
            armor_value: Some(6),
            min_damage: Some(8),
            max_damage: Some(18),
            ..NO_EDIT
        },
    ),
    (
        13,
        Edit {
            level: Some(8),
            min_health: Some(25),
            max_health: Some(60),
            armor_value: Some(4),
            min_damage: Some(7),
            max_damage: Some(13),
            ..NO_EDIT
        },
    ),
    (
        14,
        Edit {
            level: Some(8),
            min_health: Some(65),
            max_health: Some(95),
            armor_value: Some(5),
            min_damage: Some(6),
            max_damage: Some(10),
            min_damage_2: Some(6),
            max_damage_2: Some(12),
            min_damage_3: Some(8),
            max_damage_3: Some(16),
            ..NO_EDIT
        },
    ),
    (
        15,
        Edit {
            level: Some(9),
            min_health: Some(30),
            max_health: Some(55),
            armor_value: Some(4),
            min_damage: Some(7),
            max_damage: Some(15),
            ..NO_EDIT
        },
    ),
    (
        16,
        Edit {
            level: Some(10),
            min_health: Some(70),
            max_health: Some(110),
            armor_value: Some(10),
            min_damage: Some(8),
            max_damage: Some(18),
            ..NO_EDIT
        },
    ),
    (
        17,
        Edit {
            level: Some(5),
            min_health: Some(65),
            max_health: Some(125),
            armor_value: Some(9),
            min_damage: Some(4),
            max_damage: Some(8),
            ..NO_EDIT
        },
    ),
    (
        18,
        Edit {
            level: Some(11),
            min_health: Some(20),
            max_health: Some(40),
            armor_value: Some(1),
            min_damage: Some(7),
            max_damage: Some(14),
            ..NO_EDIT
        },
    ),
    (
        19,
        Edit {
            level: Some(15),
            min_health: Some(75),
            max_health: Some(110),
            armor_value: Some(3),
            min_damage: Some(6),
            max_damage: Some(14),
            ..NO_EDIT
        },
    ),
    (
        20,
        Edit {
            level: Some(4),
            min_health: Some(22),
            max_health: Some(40),
            armor_value: Some(5),
            min_damage: Some(7),
            max_damage: Some(16),
            ..NO_EDIT
        },
    ),
    (
        21,
        Edit {
            level: Some(15),
            min_health: Some(45),
            max_health: Some(70),
            armor_value: Some(4),
            min_damage: Some(7),
            max_damage: Some(15),
            ..NO_EDIT
        },
    ),
    (
        22,
        Edit {
            level: Some(14),
            min_health: Some(50),
            max_health: Some(100),
            armor_value: Some(2),
            min_damage: Some(16),
            max_damage: Some(32),
            ..NO_EDIT
        },
    ),
    (
        23,
        Edit {
            level: Some(15),
            min_health: Some(30),
            max_health: Some(50),
            armor_value: Some(0),
            min_damage: Some(16),
            max_damage: Some(32),
            ..NO_EDIT
        },
    ),
    (
        24,
        Edit {
            level: Some(19),
            min_health: Some(80),
            max_health: Some(125),
            armor_value: Some(2),
            min_damage: Some(20),
            max_damage: Some(36),
            ..NO_EDIT
        },
    ),
    (
        25,
        Edit {
            level: Some(17),
            min_health: Some(90),
            max_health: Some(160),
            armor_value: Some(-6),
            min_damage: Some(25),
            max_damage: Some(40),
            ..NO_EDIT
        },
    ),
    (
        26,
        Edit {
            level: Some(17),
            min_health: Some(60),
            max_health: Some(100),
            armor_value: Some(-3),
            min_damage: Some(35),
            max_damage: Some(55),
            ..NO_EDIT
        },
    ),
    (
        27,
        Edit {
            level: Some(18),
            min_health: Some(70),
            max_health: Some(120),
            armor_value: Some(-1),
            min_damage: Some(20),
            max_damage: Some(32),
            ..NO_EDIT
        },
    ),
    (
        28,
        Edit {
            level: Some(17),
            min_health: Some(70),
            max_health: Some(105),
            armor_value: Some(-3),
            min_damage: Some(15),
            max_damage: Some(32),
            ..NO_EDIT
        },
    ),
    (
        29,
        Edit {
            level: Some(19),
            min_health: Some(70),
            max_health: Some(95),
            armor_value: Some(-8),
            min_damage: Some(30),
            max_damage: Some(60),
            ..NO_EDIT
        },
    ),
    (
        30,
        Edit {
            level: Some(20),
            min_health: Some(85),
            max_health: Some(140),
            armor_value: Some(-7),
            min_damage: Some(18),
            max_damage: Some(35),
            ..NO_EDIT
        },
    ),
    (
        31,
        Edit {
            level: Some(21),
            min_health: Some(170),
            max_health: Some(285),
            armor_value: Some(-9),
            min_damage: Some(26),
            max_damage: Some(42),
            ..NO_EDIT
        },
    ),
    (
        32,
        Edit {
            level: Some(20),
            min_health: Some(85),
            max_health: Some(135),
            armor_value: Some(-2),
            min_damage: Some(25),
            max_damage: Some(45),
            ..NO_EDIT
        },
    ),
    (
        33,
        Edit {
            level: Some(21),
            min_health: Some(115),
            max_health: Some(195),
            armor_value: Some(-4),
            min_damage: Some(35),
            max_damage: Some(55),
            ..NO_EDIT
        },
    ),
    (
        34,
        Edit {
            level: Some(16),
            min_health: Some(35),
            max_health: Some(60),
            armor_value: Some(0),
            min_damage: Some(12),
            max_damage: Some(24),
            ..NO_EDIT
        },
    ),
    (
        35,
        Edit {
            level: Some(16),
            min_health: Some(40),
            max_health: Some(60),
            armor_value: Some(3),
            min_damage: Some(9),
            max_damage: Some(17),
            ..NO_EDIT
        },
    ),
    (
        36,
        Edit {
            level: Some(21),
            min_health: Some(95),
            max_health: Some(155),
            armor_value: Some(4),
            min_damage: Some(13),
            max_damage: Some(24),
            ..NO_EDIT
        },
    ),
    (
        37,
        Edit {
            level: Some(16),
            min_health: Some(120),
            max_health: Some(245),
            armor_value: Some(9),
            min_damage: Some(3),
            max_damage: Some(8),
            ..NO_EDIT
        },
    ),
    (
        38,
        Edit {
            level: Some(16),
            min_health: Some(70),
            max_health: Some(110),
            armor_value: Some(5),
            min_damage: Some(5),
            max_damage: Some(13),
            ..NO_EDIT
        },
    ),
    (
        40,
        Edit {
            level: Some(21),
            min_health: Some(125),
            max_health: Some(230),
            armor_value: Some(-2),
            min_damage: Some(35),
            max_damage: Some(95),
            ..NO_EDIT
        },
    ),
    (
        41,
        Edit {
            level: Some(16),
            min_health: Some(45),
            max_health: Some(90),
            armor_value: Some(4),
            min_damage: Some(6),
            max_damage: Some(16),
            ..NO_EDIT
        },
    ),
    (
        42,
        Edit {
            level: Some(16),
            min_health: Some(35),
            max_health: Some(65),
            armor_value: Some(2),
            min_damage: Some(5),
            max_damage: Some(13),
            ..NO_EDIT
        },
    ),
];
