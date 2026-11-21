//! The character's home boot (src/scenes/realmHomeHost.js): while the boot's token waits in the sign-in line, the
//! line's words (with the player's place when the line told it); once let in, nothing more. The boot, the home's
//! session and the realm acts it judges are the online driver's (src/online/), not a window's.

use dfo_rulesk::realm_refusal::realm_refusal_text;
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

    /// A realm refusal said in the Online door's words (src/systems/realmSaves.js `realmRefusalText`).
    pub fn refused(error: &str) -> WinOut {
        WinOut { says: vec![realm_refusal_text(error).into()], ..Default::default() }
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

    #[test]
    fn a_refusal_is_said_in_the_door_s_words() {
        assert_eq!(RealmHome::refused("left").says, vec!["You left the realm.".to_string()]);
        assert_eq!(
            RealmHome::refused("held").says,
            vec!["A trade or purchase is being settled. The save will follow.".to_string()]
        );
        assert_eq!(RealmHome::refused("auth").says, vec![dfo_net::account::account_refusal_text("auth").to_string()]);
    }
}
