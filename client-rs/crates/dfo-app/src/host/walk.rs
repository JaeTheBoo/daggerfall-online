//! Walk mode (`src/player/walkMode.js`): one binding turns DFU's slow walk on and off, and a Run press turns it off.
//! The motor's sneak bit is the server's to read (the game server replays the motor), so a change goes out as a
//! request, `Intent::Ui` screen `walkMode`, verb `on` or `off`.

use dfo_intent::{Intent, UiAsk};

/// `WALK_MODE_ACTION`: the binding's action name.
pub const WALK_MODE_ACTION: &str = "WalkMode";

/// The flag (`_on`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct WalkMode {
    pub on: bool,
}

impl WalkMode {
    /// One key press's actions (`bindWalkMode`'s keydown: no repeat, no window up). Answers the request a change
    /// makes, None when nothing changed.
    pub fn press(&mut self, actions: &[&str]) -> Option<Intent> {
        let was = self.on;
        if actions.contains(&WALK_MODE_ACTION) {
            self.on = !self.on;
        } else if actions.contains(&"Run") && self.on {
            self.on = false;
        }
        (self.on != was).then(|| {
            Intent::Ui(UiAsk {
                screen: "walkMode".into(),
                verb: if self.on { "on" } else { "off" }.into(),
                args: Vec::new(),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_and_run_turns_it_off() {
        let mut w = WalkMode::default();
        assert!(w.press(&["Run"]).is_none(), "run with walk off changes nothing");
        let on = w.press(&[WALK_MODE_ACTION]).unwrap();
        assert!(matches!(on, Intent::Ui(ref a) if a.verb == "on"));
        assert!(w.on);
        assert!(matches!(w.press(&["Run"]), Some(Intent::Ui(ref a)) if a.verb == "off"));
        w.press(&[WALK_MODE_ACTION]);
        assert!(matches!(w.press(&[WALK_MODE_ACTION]), Some(Intent::Ui(ref a)) if a.verb == "off"));
    }
}
