//! Who put down a piece this player just took from a shared container (src/systems/pileFrom.js). The JS keys a
//! piece by its object; here the caller names it by a key of its own (its uid, its slot).

use std::collections::HashMap;
use std::hash::Hash;

/// The most stacks kept.
pub const STACKS_KEPT: usize = 32;

/// The givers of the pieces handed over, and the newest stacks with theirs.
#[derive(Clone, Debug)]
pub struct PileBook<K> {
    givers: HashMap<K, String>,
    stacks: Vec<(K, String)>,
}

impl<K> Default for PileBook<K> {
    fn default() -> Self {
        PileBook { givers: HashMap::new(), stacks: Vec::new() }
    }
}

impl<K: Eq + Hash + Clone> PileBook<K> {
    /// `pileFrom(item, from)`: `item`, about to go into the pack, was put down by `from` (an empty name tells nothing).
    pub fn pile_from(&mut self, item: K, from: &str) {
        if from.is_empty() {
            return;
        }
        self.givers.insert(item.clone(), from.to_string());
        self.stacks.push((item, from.to_string()));
        if self.stacks.len() > STACKS_KEPT {
            self.stacks.remove(0);
        }
    }
    /// `pileFromOf(item)`: who put it down, or None.
    pub fn pile_from_of(&self, item: &K) -> Option<&str> {
        self.givers.get(item).map(String::as_str)
    }
    /// `pileStacks()`: the stacks handed over, newest last, each with its giver.
    pub fn pile_stacks(&self) -> &[(K, String)] {
        &self.stacks
    }
}
