//! The foe kinds the revenant rules name (`src/characters/mobile/mobileTypes.js` MOBILE_TYPES), their factions
//! (`src/characters/mobile/mobileFactions.js` factionOf), DFU's class test (`src/characters/enemy/enemyBasics.js` isClassEnemyId) and each kind's shown name and
//! portrait textures (`src/characters/enemy/enemyBasics.js` ENEMY_BASICS, enemyDisplayName).

use super::data::{ENEMIES, FACTIONS};

pub const RAT: i64 = 0;
pub const IMP: i64 = 1;
pub const SPRIGGAN: i64 = 2;
pub const GIANT_BAT: i64 = 3;
pub const GRIZZLY_BEAR: i64 = 4;
pub const SABERTOOTH_TIGER: i64 = 5;
pub const SPIDER: i64 = 6;
pub const ORC: i64 = 7;
pub const CENTAUR: i64 = 8;
pub const WEREWOLF: i64 = 9;
pub const NYMPH: i64 = 10;
pub const SLAUGHTERFISH: i64 = 11;
pub const ORC_SERGEANT: i64 = 12;
pub const HARPY: i64 = 13;
pub const WEREBOAR: i64 = 14;
pub const SKELETAL_WARRIOR: i64 = 15;
pub const GIANT: i64 = 16;
pub const ZOMBIE: i64 = 17;
pub const GHOST: i64 = 18;
pub const MUMMY: i64 = 19;
pub const GIANT_SCORPION: i64 = 20;
pub const ORC_SHAMAN: i64 = 21;
pub const GARGOYLE: i64 = 22;
pub const WRAITH: i64 = 23;
pub const ORC_WARLORD: i64 = 24;
pub const FROST_DAEDRA: i64 = 25;
pub const FIRE_DAEDRA: i64 = 26;
pub const DAEDROTH: i64 = 27;
pub const VAMPIRE: i64 = 28;
pub const DAEDRA_SEDUCER: i64 = 29;
pub const VAMPIRE_ANCIENT: i64 = 30;
pub const DAEDRA_LORD: i64 = 31;
pub const LICH: i64 = 32;
pub const ANCIENT_LICH: i64 = 33;
pub const DRAGONLING: i64 = 34;
pub const FIRE_ATRONACH: i64 = 35;
pub const IRON_ATRONACH: i64 = 36;
pub const FLESH_ATRONACH: i64 = 37;
pub const ICE_ATRONACH: i64 = 38;
pub const DRAGONLING_ALTERNATE: i64 = 40;
pub const DREUGH: i64 = 41;
pub const LAMIA: i64 = 42;
pub const MAGE: i64 = 128;
pub const SPELLSWORD: i64 = 129;
pub const BATTLEMAGE: i64 = 130;
pub const SORCERER: i64 = 131;
pub const HEALER: i64 = 132;
pub const NIGHTBLADE: i64 = 133;
pub const BARD: i64 = 134;
pub const BURGLAR: i64 = 135;
pub const ROGUE: i64 = 136;
pub const ACROBAT: i64 = 137;
pub const THIEF: i64 = 138;
pub const ASSASSIN: i64 = 139;
pub const MONK: i64 = 140;
pub const ARCHER: i64 = 141;
pub const RANGER: i64 = 142;
pub const BARBARIAN: i64 = 143;
pub const WARRIOR: i64 = 144;
pub const KNIGHT: i64 = 145;
/// `KNIGHT_CITY_WATCH`: the city watch, never a revenant.
pub const KNIGHT_CITY_WATCH: i64 = 146;
/// `MOBILE_TYPES.None`.
pub const NONE: i64 = 65535;

/// `isClassEnemyId(id)`: `(id & 128) !== 0`, on the id's ToInt32.
pub fn is_class_enemy_id(id: i64) -> bool {
    (id as i32) & 128 != 0
}

/// `factionOf(id)`: the faction key, or `None` for a solitary or unclassified kind.
pub fn faction_of(id: i64) -> Option<&'static str> {
    FACTIONS.iter().find(|(k, _)| *k == id).map(|(_, f)| *f)
}

fn basics(id: i64) -> Option<&'static super::data::Enemy> {
    ENEMIES.iter().find(|e| e.0 == id)
}

/// `enemyDisplayName(id)`: the kind's name, `None` for an unknown kind.
pub fn enemy_display_name(id: i64) -> Option<&'static str> {
    basics(id).and_then(|e| e.1)
}

/// A kind's textures: (male, female, has an idle record), where ENEMY_BASICS holds it.
pub fn enemy_textures(id: i64) -> Option<(Option<i64>, Option<i64>, bool)> {
    basics(id).map(|e| (e.2, e.3, e.4))
}
