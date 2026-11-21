//! The character's home boot (src/scenes/realmHomeHost.js): while the boot's token waits in the sign-in line, the
//! line's words (with the player's place when the line told it); once let in, nothing more. The boot, the home's
//! session and the realm acts it judges are the online driver's (src/online/), not a window's.

use dfo_ui_social::scene_words::home_line_text;

use super::WinOut;

pub const UNPORTED: &[(&str, &str)] = &[
    ("realmHome", "src/scenes/realmHomeHost.js:openRealmBoot, createRealmSession (the boot and the home's session)"),
    // the act channel (dfo_net::realm_session) carries the level-up; these parts of the home's session do not yet
    (
        "realmHome",
        "src/systems/realmHome.js:createHomeSession comeBack, keepUnsent, mintHomeTokenInLine, askKept's retries",
    ),
    ("realmHome", "src/systems/realmHome.js:createHomeSession drain (the home's `ck` checkpoints: realm_saves.rs's)"),
    ("realmHome", "src/systems/realmSaves.js:realmRefusalText (the restored line after a hand-off)"),
];

#[derive(Default)]
pub struct RealmHome {
    /// The line's last word: None out of the line, Some(place) in it (0 with no place told).
    in_line: Option<i64>,
}

impl RealmHome {
    /// The sign-in line's word this frame (`onLine`): the line's text when it changes, nothing once let in.
    pub fn line(&mut self, now: Option<i64>) -> WinOut {
        let mut out = WinOut::default();
        if now != self.in_line {
            out.says.extend(now.map(|n| home_line_text(Some(n))));
            self.in_line = now;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_is_said_when_it_moves() {
        let mut h = RealmHome::default();
        assert_eq!(h.line(Some(3)).says, vec![home_line_text(Some(3))]);
        assert!(h.line(Some(3)).says.is_empty());
        assert_eq!(h.line(Some(0)).says, vec!["Many players are signing in. You are in line.".to_string()]);
        assert!(h.line(None).says.is_empty());
    }
}
