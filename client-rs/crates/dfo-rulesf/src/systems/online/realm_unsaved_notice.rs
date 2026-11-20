//! The realm-unsaved notice's words (`src/systems/online/realmUnsavedNotice.js` realmUnsavedText, realmNotSavedText,
//! realmSavedAgainText). When the notice speaks is dfo-realm `online::checkpoint` (UnsavedNotice, `Said`); this is
//! what it says, in English.

use dfo_realm::online::checkpoint::Said;

/// `{minutes, plural, one {# minute} other {# minutes}}`; the message formatter prints `#` with no grouping.
fn minutes(n: i64) -> String {
    format!("{n} {}", if n == 1 { "minute" } else { "minutes" })
}

/// `realmUnsavedText(minutes)`: the puts fail; this device keeps the save.
pub fn realm_unsaved_text(m: i64) -> String {
    format!(
        "Your progress has not reached the realm for {}. This device is keeping it. Play this character only here until the realm takes it.",
        minutes(m)
    )
}

/// `realmNotSavedText(minutes)`: no save was sent (what the player is doing holds it).
pub fn realm_not_saved_text(m: i64) -> String {
    format!(
        "Your progress has not been saved to the realm for {}. It is saved when what you are doing ends.",
        minutes(m)
    )
}

/// `realmSavedAgainText()`.
pub const REALM_SAVED_AGAIN_TEXT: &str = "Your progress reached the realm again.";

/// The words for what the notice said.
pub fn said_text(s: Said) -> String {
    match s {
        Said::Unsaved(m) => realm_unsaved_text(m),
        Said::NotSent(m) => realm_not_saved_text(m),
        Said::SavedAgain => REALM_SAVED_AGAIN_TEXT.into(),
    }
}
