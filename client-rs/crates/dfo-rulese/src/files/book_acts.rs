//! The spellbook's acts as the page asks them (`src/systems/spell/bookActs.js`): which acts cost gold, the words for
//! a change the book holds, and the count of an online character's book acts that wait. While one waits (or, online,
//! any act does, a late one too) the book holds every delete, swap and sort, since the realm's yes writes its whole
//! book back. Asking the act and the checkpoint a paid act's yes asks for are the host's.

/// `PAID`: the acts that cost gold, whose yes asks for a checkpoint at once.
pub const PAID: [&str; 2] = ["spellBuy", "spellMake"];

/// Whether book act `k` costs gold.
pub fn paid(k: &str) -> bool {
    PAID.contains(&k)
}

/// `bookWaitText()`: the words for a change the book holds while an act waits.
pub fn book_wait_text() -> &'static str {
    "Your last dealing with the realm is still being settled. Try again in a moment."
}

/// The page's count of each character's book acts not yet answered (`waiting`), keyed by the caller's character id.
#[derive(Debug, Default)]
pub struct BookWaits<E> {
    waiting: Vec<(E, u32)>,
}

impl<E: PartialEq + Clone> BookWaits<E> {
    /// A book act asked for `entity`: counted only while it plays online. Answers whether it was counted (the host
    /// settles it when the act answers, a refusal or a throw too).
    pub fn asked(&mut self, entity: &E, online: bool) -> bool {
        if !online {
            return false;
        }
        match self.waiting.iter_mut().find(|(e, _)| e == entity) {
            Some((_, n)) => *n += 1,
            None => self.waiting.push((entity.clone(), 1)),
        }
        true
    }

    /// A counted act answered.
    pub fn settled(&mut self, entity: &E) {
        if let Some(i) = self.waiting.iter().position(|(e, _)| e == entity) {
            if self.waiting[i].1 > 1 {
                self.waiting[i].1 -= 1;
            } else {
                self.waiting.remove(i);
            }
        }
    }

    /// `bookActWaits(entity)`: a book act of `entity`'s waits, or online any act does (`act_waiting`, src/systems/realmActs.js
    /// actWaiting). None is no character.
    pub fn waits(&self, entity: Option<&E>, online: bool, act_waiting: bool) -> bool {
        entity.is_some_and(|e| self.waiting.iter().any(|(w, n)| w == e && *n > 0) || (online && act_waiting))
    }
}
