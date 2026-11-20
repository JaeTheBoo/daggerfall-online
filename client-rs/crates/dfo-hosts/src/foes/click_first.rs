//! The order of the windows a click on a quest's person opens (src/scenes/quest/questClickFirst.js): the quest's words and its
//! reward first, then the person's own door (the talk, a guild's or a shop's popup). Whether the click marked a person
//! of a live quest, and what the quest says, is the quest machine's (dfo-quest); this only holds the door.

/// The held door. `D` is whatever opens the person's window (the host's request).
#[derive(Debug, Default)]
pub struct ClickFirst<D> {
    waiting: Option<D>,
}

impl<D> ClickFirst<D> {
    pub fn new() -> Self {
        Self { waiting: None }
    }

    /// A click heard by a quest: the machine has ticked; `before` and `after` are the building slot's top window
    /// around that tick. When the tick raised a window, the door waits and this answers None; otherwise the door is
    /// handed back to open at once.
    pub fn hold<W: PartialEq>(&mut self, heard: bool, before: Option<W>, after: Option<W>, door: D) -> Option<D> {
        if heard && after.is_some() && after != before {
            self.waiting = Some(door);
            return None;
        }
        Some(door)
    }

    /// The slot's top changed: an empty slot hands back the door that waited.
    pub fn settled(&mut self, top_empty: bool) -> Option<D> {
        if top_empty {
            self.waiting.take()
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_then_door() {
        let mut c = ClickFirst::new();
        assert_eq!(c.hold(false, None::<u8>, Some(1), "talk"), Some("talk"));
        assert_eq!(c.hold(true, Some(1u8), Some(1), "talk"), Some("talk"));
        assert_eq!(c.hold(true, None::<u8>, None, "talk"), Some("talk"));
        assert_eq!(c.hold(true, None, Some(2u8), "talk"), None);
        assert_eq!(c.settled(false), None);
        assert_eq!(c.settled(true), Some("talk"));
        assert_eq!(c.settled(true), None);
    }
}
