//! The home's switches a page reads to know what the character's home rolls instead of the page:
//! src/systems/sheetServed.js (the sheet music a kill drops) and src/systems/soulHome.js (a trapped soul, a
//! conjured piece). The page keeps one of each; the host sets them as a session through a home starts and ends.

use serde_json::Value;

/// `src/systems/sheetServed.js`: whether the character's home rolls the sheet music a kill drops.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SheetsServed {
    served: bool,
}

impl SheetsServed {
    /// `setSheetsServed(on)`: `on` is whether the JS value is `true` itself (a truthy value is not enough).
    pub fn set(&mut self, on: bool) {
        self.served = on;
    }
    /// `sheetsServed()`.
    pub fn get(&self) -> bool {
        self.served
    }
}

/// `SOUL_TRAP_TEXT` (src/systems/mysticism.js): the HUD's words for a soul trap's outcome, by key.
pub const SOUL_TRAP_TEXT: [(&str, &str); 5] = [
    ("trapActive", "Trap active."),
    ("trapHumanoid", "Trap will not work on humanoids."),
    ("trapSuccess", "Trapped soul."),
    ("trapFail", "Trap failed."),
    ("trapNoneEmpty", "You have no empty soul traps!"),
];

/// `src/systems/soulHome.js`: whether the character's home fills the gems and lays what the game server rolled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoulHome {
    held: bool,
}

impl SoulHome {
    /// `setSoulHome(on)`: on while a session through a home that holds the rules plays.
    pub fn set(&mut self, on: bool) {
        self.held = on;
    }
    /// `homeLaysServed()`.
    pub fn home_lays_served(&self) -> bool {
        self.held
    }
    /// `soulLeftToHome(served)`: the page leaves the soul of a foe the game server holds to the home.
    pub fn soul_left_to_home(&self, served: bool) -> bool {
        self.held && served
    }
}

/// `soulTold(f)`: the HUD line for the home's word `f` on a soul (`{ w: 'soul', a: <SOUL_TRAP_TEXT key> }`), or
/// None when `f` is no such word. The host shows the line.
pub fn soul_told(f: &Value) -> Option<&'static str> {
    if f.get("w").and_then(Value::as_str) != Some("soul") {
        return None;
    }
    let a = f.get("a")?.as_str()?;
    SOUL_TRAP_TEXT.iter().find(|(k, _)| *k == a).map(|(_, t)| *t)
}
