//! The way back for a save set aside (`src/ui/enhanced/strandedNotice.js`): a save tile's notice that this device kept
//! progress the realm never took - one sentence and one button, which asks first.
//!
//! The tile it stands in is the menu group's save tile: the host hands the notice's box (`at`). The question is the
//! door's own dialog; `ask` gives its title, body and yes.

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Face, Sheet, View};

use super::paint::ink;

pub const STRANDED_NOTE: &str = "This device has progress for this character that never reached the realm.";
pub const STRANDED_RECOVER: &str = "Recover it";

/// The question's title.
pub fn ask_title(name: &str) -> String {
    format!("Recover {name}\u{2019}s unsaved progress?")
}

/// The question's body: what is copied, what it becomes, and what does not change.
pub fn ask_body(name: &str) -> String {
    format!(
        "This device kept progress for {name} that never reached the realm. It will be copied as a new offline \
         character. Your online character does not change, and nothing you play on the copy comes back online."
    )
}

/// The question the button asks: its title, its body and its yes.
pub fn ask(name: &str) -> (String, String, &'static str) {
    (ask_title(name), ask_body(name), STRANDED_RECOVER)
}

#[derive(Debug, Clone, PartialEq)]
pub struct StrandedData {
    pub name: String,
    /// A copy under way: the button waits.
    pub busy: bool,
    /// The notice's box in the save tile.
    pub at: Rect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrandedRequest {
    /// The button: the app asks `ask(name)` and copies on its yes.
    Recover,
}

pub fn sheet(v: &View, d: &StrandedData) -> Sheet<StrandedRequest> {
    let mut s = Sheet::new();
    let bw = v.measure.width(Face::Body, STRANDED_RECOVER) + 28.0;
    let (button, text) = d.at.cut_right(bw);
    s.para(v, text.inset(4.0), STRANDED_NOTE, Face::Small, ink(v, "#d8cfae"));
    let b = Rect::new(button.x, button.y + (button.h - 32.0).max(0.0) / 2.0, button.w, 32.0f64.min(button.h));
    s.button(v, b, STRANDED_RECOVER, Role::Button, Look::disabled(d.busy), StrandedRequest::Recover);
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::paint::testing::view;
    use crate::skin::Skin;

    #[test]
    fn the_button_asks_and_waits_while_busy() {
        let v = view(960.0, 600.0, Skin::EnhancedPlus);
        let mut d = StrandedData { name: "Aldric".into(), busy: false, at: Rect::new(100.0, 100.0, 600.0, 48.0) };
        let s = sheet(&v, &d);
        assert_eq!(s.hits().len(), 1);
        assert_eq!(s.hits()[0].1, StrandedRequest::Recover);
        d.busy = true;
        assert!(sheet(&v, &d).hits().is_empty());
        assert_eq!(ask("Aldric").0, "Recover Aldric\u{2019}s unsaved progress?");
    }
}
