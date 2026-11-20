//! `systems/standingPieces.js`: every piece standing in the world that a pack watch must not count as gone. Each
//! source lists its hand; the pieces are every hand's objects, a throwing hand (here: one that answers None) skipped.

use serde_json::Value;

/// The listed hands, by the id `list` returns.
#[derive(Default)]
pub struct StandingPieces {
    hands: Vec<(u64, Box<dyn Fn() -> Option<Vec<Value>>>)>,
    next: u64,
}

impl StandingPieces {
    /// Lists a hand (`standingListed`).
    pub fn list(&mut self, hand: Box<dyn Fn() -> Option<Vec<Value>>>) -> u64 {
        self.next += 1;
        self.hands.push((self.next, hand));
        self.next
    }

    /// Unlists a hand (`standingUnlisted`).
    pub fn unlist(&mut self, id: u64) {
        self.hands.retain(|h| h.0 != id);
    }

    /// Every hand's pieces that are objects, in listing order (`standingPieces`).
    pub fn pieces(&self) -> Vec<Value> {
        self.hands
            .iter()
            .filter_map(|h| (h.1)())
            .flatten()
            .filter(|v| v.is_object() || v.is_array())
            .collect()
    }
}
