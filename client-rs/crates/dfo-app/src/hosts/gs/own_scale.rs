//! An own foe's blow scale (`entity.damageScale`, read by formulas.js foeDamageScaled), stood as the page stands its
//! foe: the super dungeon's (sdDungeon.js, set), the progression's (enemyEntity.js applyProgressionScaling, its
//! `damageMult`), a champion's (champions.js applyChampion) and an elite's (eliteFoes.js promoteEliteFoe), in that
//! order, each on the scale before it.
// shortcut: no room spawn stands own foes in the client yet (OwnFoes::stand's caller is the hosts3 gaps6 spawn hook);
// it calls OwnFoes::dress with the spawn's marks when it lands.
#![allow(dead_code)]

use serde_json::{json, Value};

/// What the spawn stood on the foe.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Marks {
    /// It stands in a super dungeon.
    pub super_dungeon: bool,
    /// The place's and the player's growth (applyProgressionScaling's `scaling`), None for none.
    pub scaling: Option<Value>,
    /// Its champion trait index, None for none.
    pub champion: Option<f64>,
    /// It is an elite, and in an elite dungeon.
    pub elite: bool,
    pub elite_dungeon: bool,
}

/// The foe's entity after its marks: `damageScale` and the rest the marks write.
pub fn dress(mut entity: Value, m: &Marks) -> Value {
    if !entity.is_object() {
        entity = json!({});
    }
    if m.super_dungeon {
        entity["damageScale"] = json!(dfo_worldrules::sd::dungeon::SUPER_DAMAGE_SCALE);
    }
    if let Some(s) = &m.scaling {
        dfo_rulesf::characters::enemy::enemy_entity::apply_progression_scaling(&mut entity, s);
    }
    if let Some(t) = m.champion {
        dfo_sysa::champions::apply_champion(&mut entity, t, true);
    }
    if m.elite {
        use dfo_events::elite::foes as ef;
        let dm = if m.super_dungeon {
            ef::ELITE_FOE_SUPER_DUNGEON_DAMAGE_MULT
        } else if m.elite_dungeon {
            ef::ELITE_FOE_ELITE_DUNGEON_DAMAGE_MULT
        } else {
            ef::ELITE_FOE_DAMAGE_MULT
        };
        entity["damageScale"] = json!(scale_of(&entity) * dm);
    }
    entity
}

/// `damageScale` where a positive number, else 1.
pub fn scale_of(entity: &Value) -> f64 {
    entity.get("damageScale").and_then(Value::as_f64).filter(|s| s.is_finite() && *s > 0.0).unwrap_or(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_marks_multiply_in_order() {
        assert_eq!(scale_of(&dress(json!({}), &Marks::default())), 1.0);
        let elite = Marks { elite: true, ..Marks::default() };
        assert_eq!(scale_of(&dress(json!({}), &elite)), 3.0);
        let sd = Marks { super_dungeon: true, elite: true, ..Marks::default() };
        assert_eq!(scale_of(&dress(json!({}), &sd)), 2.5 * 4.5);
        let grown = Marks { scaling: Some(json!({ "damageMult": 2.0, "healthMult": 1.0, "skillGain": 0 })), ..elite };
        assert_eq!(scale_of(&dress(json!({ "maxHealth": 10 }), &grown)), 6.0);
    }
}
