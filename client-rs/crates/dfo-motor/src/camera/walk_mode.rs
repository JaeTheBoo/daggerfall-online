//! src/player/walkMode.js: walk mode, a latched sneak one button turns on and off. A Run press lets it go.

/// The action that toggles walk mode.
pub const WALK_MODE_ACTION: &str = "WalkMode";

/// The latch (module state in the JS: one player).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WalkMode {
    pub on: bool,
}

impl WalkMode {
    pub fn set(&mut self, v: bool) -> bool {
        self.on = v;
        self.on
    }

    pub fn toggle(&mut self) -> bool {
        self.on = !self.on;
        self.on
    }

    /// The keydown listener: a repeat or a key under an open window does nothing; WalkMode toggles; Run turns the
    /// latch off.
    pub fn on_key(&mut self, repeat: bool, window_up: bool, actions: &[&str]) {
        if repeat || window_up {
            return;
        }
        if actions.contains(&WALK_MODE_ACTION) {
            self.toggle();
        } else if actions.contains(&"Run") && self.on {
            self.on = false;
        }
    }
}
