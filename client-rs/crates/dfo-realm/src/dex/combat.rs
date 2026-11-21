//! Daggerfall Enemy Expansion's combat doors (`src/systems/enemyExpansion/dexCombat.js`): which hit arm a monster's
//! blow runs, the skeletal test, the fifty's group and language, the forced gender. The arms themselves are
//! src/systems/diseases.js's (another crate's).

use super::enums::{career_skills, ENEMY_GROUPS, SKELETAL_WARRIOR_INDEX};
use super::tables::{EnemyRead, Props};
use serde_json::Value;

/// `DEX_HIT_SPELLS`: the spells the mod's own arms (10-13) ready.
pub const DEX_HIT_SPELLS: &[(i64, i64)] = &[(10, 500), (11, 23), (12, 501), (13, 502)];

/// `CLASSIC_HIT_ARM` (src/systems/diseases.js): a classic monster's hit arm.
// shortcut: private copy of src/systems/diseases.js:CLASSIC_HIT_ARM and MONSTER_HIT_ARMS, dedupe at merge.
pub const CLASSIC_HIT_ARM: &[(i64, i64)] =
    &[(0, 1), (3, 2), (6, 3), (9, 4), (10, 5), (14, 6), (17, 7), (19, 8), (20, 3), (28, 9), (30, 9), (42, 5)];
/// `MONSTER_HIT_ARMS` (src/systems/diseases.js).
pub const MONSTER_HIT_ARMS: i64 = 9;

/// What a monster's hit does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitArm {
    /// One of DFU's nine arms (`runMonsterHitArm(arm, ...)`).
    Classic(i64),
    /// The attacker readies this spell.
    ReadySpell(i64),
    /// Nothing.
    None,
}

/// src/systems/enemyExpansion/dexCombat.js `createDexMonsterHit`'s choice: the classic arm of `mobile_type` or the row's `OnHit`, in DFU's order,
/// else the mod's own spell arms.
pub fn dex_monster_hit(mobile_type: f64, props: Option<&Props>) -> HitArm {
    let custom = props.map_or(0.0, |p| p.on_hit_effect);
    let classic = CLASSIC_HIT_ARM.iter().find(|(m, _)| *m as f64 == mobile_type).map_or(0, |(_, a)| *a);
    for arm in 1..=MONSTER_HIT_ARMS {
        if classic == arm || custom == arm as f64 {
            return HitArm::Classic(arm);
        }
    }
    DEX_HIT_SPELLS.iter().find(|(a, _)| *a as f64 == custom).map_or(HitArm::None, |(_, s)| HitArm::ReadySpell(*s))
}

/// `skeletal(target)`: the Skeletal Warrior by its id, or a row whose Affinity read `Skeletal`.
pub fn dex_skeletal(mobile_type: f64, props: Option<&Props>) -> bool {
    mobile_type == SKELETAL_WARRIOR_INDEX || props.is_some_and(|p| p.is_skeletal)
}

fn value_of(table: &[(&str, i64)], v: &Value) -> Value {
    match v {
        Value::String(s) => table.iter().find(|(n, _)| n == s).map_or(Value::Null, |(_, x)| Value::from(*x)),
        other => other.clone(),
    }
}

/// `group(careerIndex)`: the fifty's EnemyGroups value, `None` for DFU's switch.
pub fn dex_group(read: &EnemyRead, career_index: f64) -> Option<Value> {
    read.enemy(career_index).map(|e| value_of(ENEMY_GROUPS, &e.props.group))
}

/// `language(entity)`: the fifty's language skill, `None` for DFU's.
pub fn dex_language(read: &EnemyRead, mobile_type: f64) -> Option<Value> {
    read.enemy(mobile_type).map(|e| value_of(&career_skills(), &e.props.language))
}

/// `gender(mobileType)`: "male", "female", or `None`.
pub fn dex_gender(props: Option<&Props>) -> Option<&'static str> {
    match props.and_then(|p| p.forced_gender.as_str()) {
        Some("Male") => Some("male"),
        Some("Female") => Some("female"),
        _ => None,
    }
}
