//! src/systems/enemySpells.js: what a foe casts (DFU EnemyEntity.cs's spell lists and SetEnemySpells).
//!
//! Entities are JSON bags, as the JS reads plain objects. A mod's spellbook is a closure the caller passes.

use serde_json::{json, Value};

use crate::js::{js_string, truthy};

const IMP_SPELLS: &[u32] = &[0x07, 0x0a, 0x1d, 0x2c];
const GHOST_SPELLS: &[u32] = &[0x22];
const ORC_SHAMAN_SPELLS: &[u32] = &[0x06, 0x07, 0x16, 0x19, 0x1f];
const WRAITH_SPELLS: &[u32] = &[0x1c, 0x1f];
const FROST_DAEDRA_SPELLS: &[u32] = &[0x10, 0x14];
const FIRE_DAEDRA_SPELLS: &[u32] = &[0x0e, 0x19];
const DAEDROTH_SPELLS: &[u32] = &[0x16, 0x17, 0x1f];
const VAMPIRE_SPELLS: &[u32] = &[0x33];
const SEDUCER_SPELLS: &[u32] = &[0x34, 0x43];
const VAMPIRE_ANCIENT_SPELLS: &[u32] = &[0x08, 0x32];
const DAEDRA_LORD_SPELLS: &[u32] = &[0x08, 0x0a, 0x0e, 0x3c, 0x43];
const LICH_SPELLS: &[u32] = &[0x08, 0x0a, 0x0e, 0x22, 0x3c];
const ANCIENT_LICH_SPELLS: &[u32] = &[0x08, 0x0a, 0x0e, 0x1d, 0x1f, 0x22, 0x3c];

/// `MONSTER_SPELL_LISTS`: MonsterCareers id and its spell list, the thirteen casters.
pub const MONSTER_SPELL_LISTS: [(u32, &[u32]); 13] = [
    (1, IMP_SPELLS),
    (18, GHOST_SPELLS),
    (21, ORC_SHAMAN_SPELLS),
    (23, WRAITH_SPELLS),
    (25, FROST_DAEDRA_SPELLS),
    (26, FIRE_DAEDRA_SPELLS),
    (27, DAEDROTH_SPELLS),
    (28, VAMPIRE_SPELLS),
    (29, SEDUCER_SPELLS),
    (30, VAMPIRE_ANCIENT_SPELLS),
    (31, DAEDRA_LORD_SPELLS),
    (32, LICH_SPELLS),
    (33, ANCIENT_LICH_SPELLS),
];

/// `ENEMY_CLASS_SPELLS`, indexed by `min(6, level / 3)`.
pub const ENEMY_CLASS_SPELLS: [&[u32]; 7] = [
    FROST_DAEDRA_SPELLS,
    DAEDROTH_SPELLS,
    ORC_SHAMAN_SPELLS,
    VAMPIRE_ANCIENT_SPELLS,
    DAEDRA_LORD_SPELLS,
    LICH_SPELLS,
    ANCIENT_LICH_SPELLS,
];

pub const ENEMY_MAGIC_SKILL: f64 = 80.0;
/// src/systems/skills.js's `MAGIC_SKILLS` in its order: Destruction .. Mysticism.
pub const MAGIC_SKILLS: [u32; 6] = [22, 23, 24, 25, 26, 27];
/// DAGGER.SND record ids (not indices), fire/cold/poison/shock/magic.
pub const SPELL_CAST_SOUND: [u32; 5] = [352, 353, 350, 351, 349];

/// A mod's spellbook: `(entity, level)` to SPELLS.STD indices, or None for DFU's own.
pub type Spellbook<'a> = &'a dyn Fn(&Value, &Value) -> Option<Vec<u32>>;

/// The list a career id names, as the JS reads `MONSTER_SPELL_LISTS[careerIndex]` (an object key).
fn monster_list(career: &Value) -> &'static [u32] {
    let key = js_string(career);
    MONSTER_SPELL_LISTS.iter().find(|(id, _)| id.to_string() == key).map_or(&[], |(_, l)| l)
}

/// `enemySpellIndices(entity, level)`: `level` None reads the entity's own.
pub fn enemy_spell_indices(entity: Option<&Value>, level: Option<&Value>, books: &[Spellbook]) -> Vec<u32> {
    let Some(entity) = entity.filter(|e| truthy(e)) else { return Vec::new() };
    // `undefined` (no field) reads NaN, `null` reads 0, as `level / 3` reads them
    let lv = crate::js::to_number(level.or_else(|| entity.get("level")));
    let level = level.unwrap_or(&entity["level"]);
    for book in books {
        if let Some(b) = book(entity, level) {
            return b;
        }
    }
    if !truthy(&entity["isClass"]) {
        return monster_list(&entity["careerIndex"]).to_vec();
    }
    if !truthy(&entity["basics"]["castsMagic"]) {
        return Vec::new();
    }
    // Math.trunc(level / 3) as an index: -0 reads row 0, NaN or a negative row reads nothing.
    let row = crate::js::jsmath::min(6.0, (lv / 3.0).trunc());
    if row >= 0.0 {
        ENEMY_CLASS_SPELLS[row as usize].to_vec()
    } else {
        Vec::new()
    }
}

/// `setEnemySpells`: magicka from the level, the six schools pinned at 80, spells resolved by index (missing
/// ones skipped, as the JS logs and moves on).
pub fn set_enemy_spells(entity: &mut Value, list: &[u32], spell_of: &dyn Fn(u32) -> Option<Value>) {
    let max = 10.0 * entity["level"].as_f64().unwrap_or(f64::NAN) + 100.0;
    let max = serde_json::Number::from_f64(max).map_or(Value::Null, Value::Number);
    let mut overrides = entity["skillOverrides"].as_object().cloned().unwrap_or_default();
    for id in MAGIC_SKILLS {
        overrides.insert(id.to_string(), json!(ENEMY_MAGIC_SKILL));
    }
    let spells: Vec<Value> = list.iter().filter_map(|&i| spell_of(i).filter(truthy)).collect();
    if let Some(o) = entity.as_object_mut() {
        o.insert("maxMagicka".into(), max.clone());
        o.insert("magicka".into(), max);
        o.insert("skillOverrides".into(), Value::Object(overrides));
        o.insert("spells".into(), Value::Array(spells));
    }
}

/// `assignEnemySpells`: no spell table, or a foe that casts nothing, leaves the entity as it was.
pub fn assign_enemy_spells(entity: &mut Value, spell_of: Option<&dyn Fn(u32) -> Option<Value>>, books: &[Spellbook]) {
    let Some(spell_of) = spell_of else { return };
    let list = enemy_spell_indices(Some(entity), None, books);
    if !list.is_empty() {
        set_enemy_spells(entity, &list, spell_of);
    }
}
