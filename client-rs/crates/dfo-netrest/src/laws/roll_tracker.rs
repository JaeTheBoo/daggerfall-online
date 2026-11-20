//! `src/net/npcRollTracker.js`: when the realm's Roll of guild standing stops for this page, and what the player is told. The
//! tracker itself folds the Roll through `src/net/npcChapterLaw.js` (another port's) and is not ported here.

/// `src/net/npcRollTracker.js` ROLL_STOPS: the refusals that end the tracker for this page.
pub const ROLL_STOPS: [&str; 10] = [
    "chapters-closed",
    "lease",
    "no-realm-character",
    "no-data",
    "dead",
    "auth",
    "no-session",
    "body",
    "roll-seed",
    "roll-claim",
];
/// `src/net/npcRollTracker.js` ROLL_STOPPED_TEXT.
pub const ROLL_STOPPED_TEXT: &str = "The realm is not hearing your guild standing in this session. What you earn now is kept in your save, and the realm takes it the next time you play this character online.";

/// What the player is told when the Roll stops.
#[derive(Clone, Debug, PartialEq)]
pub enum RollStopWords {
    /// Nothing.
    Silent,
    /// The account service's refusal's own words (`accountRefusalText(error)`).
    Refusal(String),
    /// ROLL_STOPPED_TEXT.
    Stopped,
}

/// `src/net/npcRollTracker.js` `rollStopText(error)`.
pub fn roll_stop_text(error: &str) -> RollStopWords {
    match error {
        "chapters-closed" | "lease" | "dead" => RollStopWords::Silent,
        "roll-seed" | "roll-claim" => RollStopWords::Refusal(error.into()),
        _ => RollStopWords::Stopped,
    }
}

/// `src/net/npcRollTracker.js` `rollVampireOf(entity)`: whether the active book is the vampire's (`racialOverride` given as
/// whether it ended and its racial).
pub fn roll_vampire_of(ended: bool, racial: Option<&str>) -> bool {
    !ended && racial == Some("vampirism")
}
