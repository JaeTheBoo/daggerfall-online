//! The character's own storage (src/systems/ownStorage.js): a cupboard of its house, a placed chest, a ship's store,
//! a companion's pack. Coin taken out of it is moved, not gained. The JS marks the list's object; here the caller
//! names a list by a key.

use std::collections::HashSet;
use std::hash::Hash;

/// The lists a window handed out as the character's own storage.
#[derive(Clone, Debug)]
pub struct OwnStorage<K> {
    own: HashSet<K>,
}

impl<K> Default for OwnStorage<K> {
    fn default() -> Self {
        OwnStorage { own: HashSet::new() }
    }
}

impl<K: Eq + Hash> OwnStorage<K> {
    /// `ownStorageList(list)`: the list marked as the character's own storage.
    pub fn own_storage_list(&mut self, list: K) {
        self.own.insert(list);
    }
    /// `isOwnStorage(list)`.
    pub fn is_own_storage(&self, list: &K) -> bool {
        self.own.contains(list)
    }
    /// `ownStorageWindow(loot)`: a window whose loot is `storage: true` marks every list it hands out.
    pub fn own_storage_window(&mut self, storage: bool, lists: impl IntoIterator<Item = K>) {
        if storage {
            self.own.extend(lists);
        }
    }
}
