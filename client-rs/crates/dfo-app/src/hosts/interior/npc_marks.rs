//! The marks over the heads of the people who do something, stood in the client (src/scenes/npcMarksHost.js
//! createNpcMarks; its law dfo-hosts `npc_marks`): each frame the people offered are placed, nearest first, while the
//! player's setting has them on (npcMarksOn: `npcMarks` not false).
//!
//! Only bodies the Morrowind lane stands are marked (a classic sprite's picture is its own mark), and the client
//! stands no such lane yet, so no person is offered and nothing is drawn.
// shortcut: [`NpcMarks::people`] stays empty until a Morrowind people lane stands in dfo-app; fill it from the lane
// (markKindOf over each holder's route and quest) and draw `marks` with a mark pass then.

use dfo_hosts::npc_marks::{place_marks, MarkCandidate, NpcMark};

use crate::hosts::exterior::HostFrame;

/// The people offered this frame and the marks placed.
#[derive(Debug, Default)]
pub struct NpcMarks {
    pub people: Vec<MarkCandidate>,
    pub marks: Vec<NpcMark>,
}

/// npcMarksOn: the player's `npcMarks` setting, on unless set false.
pub fn marks_on(store: &crate::store::Store) -> bool {
    !store.get("pref:npcMarks", "true").eq_ignore_ascii_case("false")
}

impl NpcMarks {
    pub fn step(&mut self, f: &HostFrame) {
        self.marks = match marks_on(f.store) {
            // shortcut: the bob runs still under neither reduced-motion reader; read the setting once the client has one.
            true => place_marks(&self.people, f.eye, f.wall_ms / 1000.0, false),
            false => Vec::new(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_hosts::npc_marks::MarkKind;

    #[test]
    fn an_offered_person_is_marked_until_the_setting_is_off() {
        let view = dfo_intent::WorldView::default();
        let mut store = crate::store::Store::default();
        let mut m = NpcMarks::default();
        m.people.push(MarkCandidate { id: "a".into(), kind: MarkKind::Merchant, feet: [0.0, 0.0, 5.0], height: 1.8 });
        let f = crate::hosts::interior::tests::frame(&view, &store, [0.0, 1.7, 0.0]);
        m.step(&f);
        assert_eq!(m.marks.len(), 1);
        store.set("pref:npcMarks", "false".into());
        let f = crate::hosts::interior::tests::frame(&view, &store, [0.0, 1.7, 0.0]);
        m.step(&f);
        assert!(m.marks.is_empty());
    }
}
