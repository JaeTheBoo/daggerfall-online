//! interactionMode.js: PlayerActivate's interaction mode, global to the player, and how often each was asked for.
//! The mode-change HUD line is text and stays with the client's localisation.

/// PlayerActivateModes, in NextInteractionMode's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Steal,
    Grab,
    Info,
    Dialogue,
}

/// MODES.
pub const MODES: [Mode; 4] = [Mode::Steal, Mode::Grab, Mode::Info, Mode::Dialogue];

impl Mode {
    fn index(self) -> usize {
        self as usize
    }

    /// The mode's identifier in the JS.
    pub fn name(self) -> &'static str {
        match self {
            Mode::Steal => "steal",
            Mode::Grab => "grab",
            Mode::Info => "info",
            Mode::Dialogue => "dialogue",
        }
    }

    /// A mode by its identifier.
    pub fn from_name(s: &str) -> Option<Mode> {
        MODES.into_iter().find(|m| m.name() == s)
    }
}

/// MODE_ACTIONS: the input action that asks for each mode.
pub fn mode_for_action(action: &str) -> Option<Mode> {
    match action {
        "StealMode" => Some(Mode::Steal),
        "GrabMode" => Some(Mode::Grab),
        "InfoMode" => Some(Mode::Info),
        "TalkMode" => Some(Mode::Dialogue),
        _ => None,
    }
}

/// NextInteractionMode: Steal, Grab, Info, Talk, and round.
pub fn next_mode(mode: Mode) -> Mode {
    MODES[(mode.index() + 1) % MODES.len()]
}

/// The player's mode and the count of asks for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InteractionMode {
    pub mode: Mode,
    pub asks: [u32; 4],
}

impl Default for InteractionMode {
    /// PlayerActivate's default, Grab.
    fn default() -> Self {
        InteractionMode {
            mode: Mode::Grab,
            asks: [0; 4],
        }
    }
}

impl InteractionMode {
    pub fn set(&mut self, m: Mode) {
        self.mode = m;
    }

    /// A press asking for `m`, whether or not the mode changes.
    pub fn ask(&mut self, m: Mode) {
        self.asks[m.index()] = self.asks[m.index()].wrapping_add(1);
    }

    pub fn asks(&self, m: Mode) -> u32 {
        self.asks[m.index()]
    }
}
