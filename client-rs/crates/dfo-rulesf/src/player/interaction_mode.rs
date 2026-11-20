//! The activation mode (`src/player/interactionMode.js`, DFU PlayerActivate's modes): steal, grab, info and dialogue,
//! the line said when it changes, the gamepad's next mode, and the asks the HUD counts.

/// `MODES`, in the order the next mode walks.
pub const MODES: [&str; 4] = ["steal", "grab", "info", "dialogue"];

/// `MODE_ACTIONS`: the key actions and the mode each picks.
pub const MODE_ACTIONS: [(&str, &str); 4] =
    [("StealMode", "steal"), ("GrabMode", "grab"), ("InfoMode", "info"), ("TalkMode", "dialogue")];

/// `interactionModeText(mode)`: "Interaction is now in <mode> mode." (English).
pub fn interaction_mode_text(mode: &str) -> String {
    "Interaction is now in %s mode.".replace("%s", mode)
}

/// `nextInteractionMode(mode)`: the next mode, an unknown one walking to the first.
pub fn next_interaction_mode(mode: &str) -> &'static str {
    let i = MODES.iter().position(|m| *m == mode).map_or(0, |i| i + 1);
    MODES[i % MODES.len()]
}

/// The page's mode and its asks (the module's state).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InteractionMode {
    mode: &'static str,
    asks: [u32; 4],
}

impl Default for InteractionMode {
    /// Grab (PlayerActivate.cs:70).
    fn default() -> Self {
        Self { mode: "grab", asks: [0; 4] }
    }
}

impl InteractionMode {
    /// `getInteractionMode()`.
    pub fn get(&self) -> &'static str {
        self.mode
    }
    /// `setInteractionMode(m)`: false for an unknown mode.
    pub fn set(&mut self, m: &str) -> bool {
        match MODES.iter().find(|x| **x == m) {
            Some(x) => {
                self.mode = x;
                true
            }
            None => false,
        }
    }
    /// `askInteractionMode(m)`: counts an ask; false for an unknown mode.
    pub fn ask(&mut self, m: &str) -> bool {
        match MODES.iter().position(|x| *x == m) {
            Some(i) => {
                self.asks[i] += 1;
                true
            }
            None => false,
        }
    }
    /// `interactionModeAsks(m)`.
    pub fn asks(&self, m: &str) -> u32 {
        MODES.iter().position(|x| *x == m).map_or(0, |i| self.asks[i])
    }
}
