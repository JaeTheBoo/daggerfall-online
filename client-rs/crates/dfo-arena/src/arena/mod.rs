//! The arena's rules as the client shows and predicts them, ported from `src/systems/arena/*.js` and the rule parts of
//! `src/scenes/arena/` and `src/ui/arena/`: the ladder, the bout law, the crowd, the bookmaker, the banners' league,
//! the replay record, the herald's and the recruiters' choices, the Arena window's pages and the HUD's model.
//!
//! The servers referee the bouts; what is ported here is what a screen shows and predicts, and the offline game's own
//! law. `CLIENT-DECIDES` marks each place the JS client decides an outcome itself (a ladder bout's verdict and purse, a
//! wager's settling, the roster's season) - kept so both clients match.
//!
//! A fighter's name is drawn by Daggerfall's name generator, which is not this module's: every call that names a
//! fighter takes a [`fighters::NameDraw`].

pub mod board;
pub mod book;
pub mod bout;
pub mod crowd;
pub mod fighters;
pub mod herald;
pub mod js;
pub mod ladder;
pub mod league;
pub mod moves;
pub mod replay;
pub mod scenes;
pub mod small;
pub mod text;

use serde::Serialize;

/// One press of a keyed choice (`src/ui/talkWindow.js` ChoiceWindow's option): its key code, its label (`None` the key
/// alone), what the host does, and a stake for the bookmaker's.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ChoiceOption {
    /// `KeyboardEvent.code`.
    pub code: String,
    /// The label.
    pub label: Option<String>,
    /// The host's act.
    pub act: &'static str,
    /// The stake, for a stake's press.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stake: Option<i64>,
}
impl ChoiceOption {
    fn new(code: &str, label: Option<String>, act: &'static str) -> Self {
        ChoiceOption { code: code.into(), label, act, stake: None }
    }
}
/// A keyed choice: the lines said before it and its presses.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Choice {
    /// The lines.
    pub lines: Vec<String>,
    /// The presses.
    pub options: Vec<ChoiceOption>,
}
