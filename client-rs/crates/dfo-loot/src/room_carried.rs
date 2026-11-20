//! The lists a room's word carries (`src/systems/loot/roomCarriedList.js`): a dungeon's container and a building's
//! cupboard, whose pieces ride the room's word (where no stack passes `LOOT_STACK_MAX`). A gold drop asks here before
//! it lays coin in a list. The JS marks a list by identity; here a list is named by the caller's id for it, and a list
//! replaced by a load is a new id.

use std::collections::HashSet;

/// The marked lists.
#[derive(Clone, Debug, Default)]
pub struct RoomCarried(HashSet<u64>);

impl RoomCarried {
    /// `markRoomCarried(list)`.
    pub fn mark(&mut self, list: u64) {
        self.0.insert(list);
    }
    /// `isRoomCarried(list)`.
    pub fn is_carried(&self, list: u64) -> bool {
        self.0.contains(&list)
    }
    /// A list gone: its mark goes with it.
    pub fn forget(&mut self, list: u64) {
        self.0.remove(&list);
    }
}
