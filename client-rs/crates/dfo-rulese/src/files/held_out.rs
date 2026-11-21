//! The goods a window holds out of the pack (`src/systems/item/heldOut.js`): a trade counter stages the player's own
//! pieces off the pack, and a save made while they stand there must still write them. A window registers a reader
//! while it stands; the save's composer adds what they hold to the pack it writes, at the pack's end, each once.
//!
//! The JS compares pieces and characters by identity. Here `E` and `T` are the caller's handles, and their equality
//! must be that identity (an id or an index, never a piece's fields: two equal arrows are two pieces).

/// A window's reader: the goods it holds now, or None when it has none to say (the JS's throw or non-list). The JS
/// keeps only the entries that are records (`it && typeof it === 'object'`); a reader answers only pieces.
pub type Reader<T> = Box<dyn Fn() -> Option<Vec<T>>>;

/// `src/systems/item/heldOut.js`'s registry of standing windows, in the order they stood.
pub struct HeldOut<E, T> {
    next: u64,
    held: Vec<(u64, E, Reader<T>)>,
}

impl<E, T> Default for HeldOut<E, T> {
    fn default() -> Self {
        Self { next: 0, held: Vec::new() }
    }
}

impl<E: PartialEq, T: PartialEq + Clone> HeldOut<E, T> {
    /// `holdOut(entity, items)`: a window holding `entity`'s goods. Answers the token its teardown releases.
    pub fn hold_out(&mut self, entity: E, items: Reader<T>) -> u64 {
        self.next += 1;
        self.held.push((self.next, entity, items));
        self.next
    }

    /// The release `holdOut` answers: lets go once, and again is nothing.
    pub fn release(&mut self, token: u64) {
        self.held.retain(|(t, _, _)| *t != token);
    }

    /// `heldOutOf(entity)`: the goods every standing window holds out of `entity`'s pack, each once, none the pack
    /// holds itself.
    pub fn held_out_of(&self, entity: &E, pack: &[T]) -> Vec<T> {
        let mut out: Vec<T> = Vec::new();
        for (_, e, read) in &self.held {
            if e != entity {
                continue;
            }
            for it in read().unwrap_or_default() {
                if !pack.contains(&it) && !out.contains(&it) {
                    out.push(it);
                }
            }
        }
        out
    }
}
