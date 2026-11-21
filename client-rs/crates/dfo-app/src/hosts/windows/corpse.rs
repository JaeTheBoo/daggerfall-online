//! The corpse prefabs' hosts (src/scenes/corpsePrefabHost.js): a dead foe's body risen, vanished or burned to ash by a
//! spell, in a dungeon and in the streets. What a spell does to a body is the world's; the host keeps the body's key
//! (a dungeon's laid foe by its place and index; a street's has none) and the spell's hit sent to the foe's owner.

use serde_json::{json, Map, Value};

pub const SCREEN: &str = "corpse";

pub const UNPORTED: &[(&str, &str)] = &[
    ("corpse", "src/scenes/corpseMarker.js:createCorpsePrefabs (a body risen, vanished, burned: the world's)"),
    ("corpse", "src/net/wire.js:hitSpellFields (a spell's fields on a hit)"),
];

#[derive(Default)]
pub struct CorpsePrefabs;

impl CorpsePrefabs {
    /// A dungeon body's key: `location|index` for a foe the layout laid (`index < laid`), else None.
    pub fn dungeon_key(location: &str, index: Option<usize>, laid: usize) -> Option<String> {
        index.filter(|&i| i < laid).map(|i| format!("{location}|{i}"))
    }

    /// The spell's hit on a body's foe (`send`): no damage, a spell, cast; `spell` the spell's own fields.
    pub fn spell_hit(spell: &Map<String, Value>) -> Value {
        let mut hit = Map::new();
        hit.insert("dmg".into(), json!(0));
        hit.insert("kind".into(), json!("spell"));
        hit.extend(spell.clone());
        hit.insert("cs".into(), json!(1));
        Value::Object(hit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_laid_foe_has_a_key_and_a_spell_hit_no_damage() {
        assert_eq!(CorpsePrefabs::dungeon_key("dun:1", Some(2), 3).as_deref(), Some("dun:1|2"));
        assert_eq!(CorpsePrefabs::dungeon_key("dun:1", Some(3), 3), None);
        let mut sp = Map::new();
        sp.insert("sp".into(), json!("ash"));
        assert_eq!(CorpsePrefabs::spell_hit(&sp), json!({ "dmg": 0, "kind": "spell", "sp": "ash", "cs": 1 }));
    }
}
