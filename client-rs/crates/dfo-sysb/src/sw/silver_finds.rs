//! A loot find's silver (src/systems/silverFinds.js): a body, a treasure pile or a searched thing, opened online,
//! is rolled once a session for a find; the account service's own dice say what a find strikes.
//!
//! CLIENT-DECIDES: the device rolls the find's chance (src/systems/silverFinds.js:68); the service bounds it by its day.

use std::collections::{HashSet, VecDeque};

/// The containers a session remembers rolling, at most (`SILVER_FINDS_KEPT`).
pub const SILVER_FINDS_KEPT: usize = 4096;

/// `findChanceOf(kind)` (src/net/marksLaw.js MARKS_FAUCETS.find.chance): 0 for no such kind.
pub fn find_chance_of(kind: &str) -> f64 {
    match kind {
        "corpse" => 0.05,
        "pile" => 0.12,
        "search" => 0.15,
        _ => 0.0,
    }
}

/// A container as the roll remembers it: its host's own object (named by the host's id), or its stable key.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Container {
    /// A container object (a body's entity, a pile's list); `no_find` for one that holds no find.
    Object {
        /// The host's id for the object.
        id: u64,
        /// `container.noFind === true`.
        no_find: bool,
    },
    /// A stable key (`''` is none).
    Key(String),
}

/// The session's silver finder: whether a finder stands (online, signed in), and the containers rolled.
#[derive(Clone, Debug, Default)]
pub struct SilverFinds {
    finder: bool,
    objects: HashSet<u64>,
    keys: HashSet<String>,
    order: VecDeque<String>,
}

impl SilverFinds {
    /// `setSilverFinder(fn)`: a finder stands, or none.
    pub fn set_finder(&mut self, on: bool) {
        self.finder = on;
    }
    /// `silverFinderSet()`.
    pub fn finder_set(&self) -> bool {
        self.finder
    }
    /// `silverFindAt(kind, container, roll)`: rolled once a container a session, only while a finder stands.
    /// True when it found; the host's finder then asks the service.
    pub fn find_at(&mut self, kind: &str, container: &Container, roll: &mut dyn FnMut() -> f64) -> bool {
        if !self.finder || find_chance_of(kind) == 0.0 {
            return false;
        }
        match container {
            Container::Key(k) if k.is_empty() => return false,
            Container::Object { no_find: true, .. } => return false,
            Container::Key(k) => {
                if self.keys.contains(k) {
                    return false;
                }
                self.keys.insert(k.clone());
                self.order.push_back(k.clone());
                if self.keys.len() > SILVER_FINDS_KEPT {
                    if let Some(old) = self.order.pop_front() {
                        self.keys.remove(&old);
                    }
                }
            }
            Container::Object { id, .. } => {
                if !self.objects.insert(*id) {
                    return false;
                }
            }
        }
        roll() < find_chance_of(kind)
    }
}
