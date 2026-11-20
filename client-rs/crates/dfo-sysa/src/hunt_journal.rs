//! A revenant's hunt in the quest log, and its one press there (`src/systems/huntJournal.js`): the revenant store
//! registers its door once, and the journal faces ask this leaf to give a hunt up.

/// The quest-log id prefix a hunt wears.
pub const HUNT_QUEST_PREFIX: &str = "hunt:";

/// `isHuntQuestId(id)`.
pub fn is_hunt_quest_id(id: Option<&str>) -> bool {
    id.is_some_and(|s| s.starts_with(HUNT_QUEST_PREFIX))
}

/// The revenant store's door: `abandon(revenant id)` answers whether it forgot the lair; `Err` is a throw.
pub type HuntDoor = Box<dyn FnMut(&str) -> Result<bool, ()>>;

/// The module's state: the door, or none.
#[derive(Default)]
pub struct HuntJournal {
    door: Option<HuntDoor>,
}

impl HuntJournal {
    /// `setHuntJournal(j)`: the store's word (None clears).
    pub fn set(&mut self, door: Option<HuntDoor>) {
        self.door = door;
    }

    /// `abandonHuntQuest(id)`: the hunt given up from the journal. A throw is no.
    pub fn abandon(&mut self, id: Option<&str>) -> bool {
        let Some(id) = id.filter(|s| is_hunt_quest_id(Some(s))) else { return false };
        match self.door.as_mut() {
            Some(d) => d(&id[HUNT_QUEST_PREFIX.len()..]).unwrap_or(false),
            None => false,
        }
    }
}
