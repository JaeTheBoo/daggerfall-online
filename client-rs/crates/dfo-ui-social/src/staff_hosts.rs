//! What a player sees of the staff hosts (`src/scenes/staffFreezeHost.js`, `src/scenes/staffPullHost.js`): the chat
//! a freeze shuts, and a staff pull's landing. The freeze's law and words are dfo-powers' (`staff::chat`); the freeze
//! screen and the staff side (the follow camera, the flat map, `/tpa`) are staff tooling for dfo-app.

/// `STAFF_TAB`: the chat tab staff talk on (dfo-powers `staff::chat::STAFF_TAB`).
pub const STAFF_TAB: &str = "staff";

/// Where a line typed on a tab goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaffSend {
    /// Not the staff host's: the tab's own chat sends it.
    NotMine,
    /// The Staff tab: to the account service's thread.
    Staff,
    /// Any other tab while a freeze stands: refused, with dfo-powers' `FROZEN_CHAT` line on that tab.
    Refused,
}

/// `claims` and `send`: the Staff tab's lines are always the host's; every other tab's while a freeze stands.
pub fn staff_send(tab: &str, frozen: bool) -> StaffSend {
    match (tab == STAFF_TAB, frozen) {
        (true, _) => StaffSend::Staff,
        (false, true) => StaffSend::Refused,
        (false, false) => StaffSend::NotMine,
    }
}

/// `staffPulledLine`: what the player is told once a staff pull has landed them (the landing itself, a fade and
/// the /tp loader, is dfo-app's).
pub const PULLED_LINE: &str = "A staff member brought you here.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_freeze_shuts_every_tab_but_staff() {
        assert_eq!(staff_send("staff", false), StaffSend::Staff);
        assert_eq!(staff_send("staff", true), StaffSend::Staff);
        assert_eq!(staff_send("local", true), StaffSend::Refused);
        assert_eq!(staff_send("local", false), StaffSend::NotMine);
    }
}
