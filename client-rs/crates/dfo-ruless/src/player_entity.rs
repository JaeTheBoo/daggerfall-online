//! The one player before and after creation: src/characters/playerEntity.js `playerEntity` (the pre-chargen
//! literal) and `surfacePlayer` (the probe handle).
//!
//! The JS keeps one module-level entity that chargen mutates in place, so a host can read it before any character
//! exists. The port holds it in a [`PlayerSlot`]: the entity is always there for the creation code to write, and
//! [`PlayerSlot::player`] answers None until `chargenDone` is set, so no reader takes the stand-in values for a
//! character.
//!
//! The rest of the file (the damage door `hurtPlayer`, the death presenter and listeners, the staff switches) is
//! PORTED ELSEWHERE or the host's: see the crate README.

use serde_json::{json, Value};

/// src/systems/skills.js `SKILL_COUNT`.
pub const SKILL_COUNT: usize = dfo_rulesd::systems::chargen_apply::SKILL_COUNT;
/// src/systems/skills.js `SKILLS_RECENTLY_RAISED_WORDS`.
pub const SKILLS_RECENTLY_RAISED_WORDS: usize = dfo_rulesd::systems::chargen_apply::SKILLS_RECENTLY_RAISED_WORDS;
/// src/formats/factionFile.js `SOCIAL_GROUP_COUNT`.
pub const SOCIAL_GROUP_COUNT: usize = dfo_rulesd::systems::chargen_apply::SOCIAL_GROUP_COUNT;

/// `playerEntity` as the module builds it: the pre-chargen stand-in (Breton, male, face 0, flat skills 30, 50 HP),
/// with the three counters DFU's PlayerEntity is constructed with. Keys in the literal's order.
pub fn pre_chargen_player() -> Value {
    json!({
        "isPlayer": true,
        "race": "Breton",
        "raceId": 1,
        "faceIndex": 0,
        "gender": "male",
        "level": 1,
        "reflexes": 2,
        "maxHealth": 50,
        "health": 50,
        "armor": 0,
        "armorValues": [100, 100, 100, 100, 100, 100, 100],
        "skills": 30,
        "stats": { "strength": 50, "agility": 50, "luck": 50 },
        "fatigue": 3200,
        "items": [],
        "skillUses": vec![0; SKILL_COUNT],
        "skillsRecentlyRaised": vec![0; SKILLS_RECENTLY_RAISED_WORDS],
        "reactionMods": vec![0; SOCIAL_GROUP_COUNT],
    })
}

/// The shared player entity. Creation writes [`PlayerSlot::entity_mut`]; everything else reads [`PlayerSlot::player`].
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerSlot {
    entity: Value,
}

impl Default for PlayerSlot {
    fn default() -> Self {
        Self { entity: pre_chargen_player() }
    }
}

impl PlayerSlot {
    /// The entity whatever its state: the stand-in before creation, the character after.
    pub fn entity(&self) -> &Value {
        &self.entity
    }

    /// The entity for creation and a save's restore to write in place, as the JS mutates its singleton.
    pub fn entity_mut(&mut self) -> &mut Value {
        &mut self.entity
    }

    /// `playerEntity.chargenDone`, read as the JS hosts read it (a truthy field).
    pub fn chargen_done(&self) -> bool {
        dfo_items::js::truthy(self.entity.get("chargenDone"))
    }

    /// The character, or None until creation (or a load) has finished it.
    pub fn player(&self) -> Option<&Value> {
        self.chargen_done().then_some(&self.entity)
    }

    /// The character to change, or None until creation has finished it.
    pub fn player_mut(&mut self) -> Option<&mut Value> {
        if self.chargen_done() {
            Some(&mut self.entity)
        } else {
            None
        }
    }
}

/// What `surfacePlayer` does to the page's `window.__playerEntity` handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    /// No window (a worker or a headless run): nothing.
    Nothing,
    /// A `?shot` page (the probes'): the live entity is published.
    Publish,
    /// Any other page that carries the handle: it is taken away.
    Withdraw,
}

/// `surfacePlayer()`: the probe handle is published on a `?shot` page alone, and withdrawn from any other page that
/// still has it. `has_window` is a page at all, `shot` the address's `shot` flag, `has_handle` the handle present.
pub fn surface_player(has_window: bool, shot: bool, has_handle: bool) -> Surface {
    if !has_window {
        Surface::Nothing
    } else if shot {
        Surface::Publish
    } else if has_handle {
        Surface::Withdraw
    } else {
        Surface::Nothing
    }
}
