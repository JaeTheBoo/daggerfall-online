//! Port of src/ui/pendingOffer.js: the pending quest offer (Daggerfall Unity's `lastPendingOfferSender`). A GivePc
//! action whose offer became eligible is latched; the next press that asks hands it over at once, unless its quest
//! has ended or no longer holds it. The quest machine and its actions are the host's (`S`).

/// The GivePc action as the latch reads it.
pub trait OfferSender {
    /// The action itself is complete.
    fn is_complete(&self) -> bool;
    /// Its quest is complete, tombstoned or shelved.
    fn quest_ended(&self) -> bool;
    /// Its quest's tasks hold it still (true where its quest keeps no tasks).
    fn held(&self) -> bool;
    /// `offerImmediatelyNow()`.
    fn offer_now(&mut self);
}

/// The latch.
pub struct PendingOffer<S> {
    sender: Option<S>,
}

impl<S> Default for PendingOffer<S> {
    fn default() -> Self {
        PendingOffer { sender: None }
    }
}

impl<S: OfferSender> PendingOffer<S> {
    /// `noteOfferPending(sender)`: the whole handler - latch the sender.
    pub fn note(&mut self, sender: Option<S>) {
        self.sender = sender;
    }

    /// `giveOffer()`: true when a pending offer was handed over (the press that asked is spent).
    pub fn give(&mut self) -> bool {
        if self.sender.as_ref().is_some_and(|s| s.is_complete() || s.quest_ended() || !s.held()) {
            self.sender = None;
        }
        match self.sender.take() {
            Some(mut s) => {
                s.offer_now();
                true
            }
            None => false,
        }
    }

    pub fn sender(&self) -> Option<&S> {
        self.sender.as_ref()
    }

    pub fn clear(&mut self) {
        self.sender = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    struct S(bool, Rc<Cell<u32>>);
    impl OfferSender for S {
        fn is_complete(&self) -> bool {
            self.0
        }
        fn quest_ended(&self) -> bool {
            false
        }
        fn held(&self) -> bool {
            true
        }
        fn offer_now(&mut self) {
            self.1.set(self.1.get() + 1);
        }
    }

    #[test]
    fn a_latched_offer_is_handed_once() {
        let n = Rc::new(Cell::new(0));
        let mut p = PendingOffer::default();
        assert!(!p.give());
        p.note(Some(S(false, n.clone())));
        assert!(p.give());
        assert!(!p.give());
        p.note(Some(S(true, n.clone())));
        assert!(!p.give());
        assert_eq!(n.get(), 1);
    }
}
