//! The homes' boot (src/scenes/homesBootHost.js): once the character is loaded and stands in the world, online, the
//! realm is asked once to hold the deeds of its houses and once to sweep the homes the account holds no more; a sweep
//! that sent the character's own things back is said. What is held and what is swept are the world's.

use super::feed::WindowRows;
use super::{ask, WinOut};

pub const SCREEN: &str = "homes";

pub const UNPORTED: &[(&str, &str)] = &[
    ("homesBoot", "src/systems/online/onlineHomes.js:holdRealmDeeds, homesGoneFrom (the deeds held, the homes swept)"),
    ("homesBoot", "src/systems/online/onlineHomes.js:ownBackLines (the things named one by one)"),
];

/// `homesGoneLine`'s count line: `n` of the character's things came back from a home the account holds no more.
pub fn homes_gone_line(n: u64) -> String {
    if n == 1 {
        "One of your things stood in a home your account no longer holds, and came back to your pack.".into()
    } else {
        format!("{n} of your things stood in a home your account no longer holds, and came back to your pack.")
    }
}

#[derive(Default)]
pub struct HomesBoot {
    asked: bool,
}

impl HomesBoot {
    pub fn frame(&mut self, r: &dyn WindowRows) -> WinOut {
        let mut out = WinOut::default();
        if !self.asked && r.online() && r.character_stands() {
            self.asked = true;
            out.intents.push(ask(SCREEN, "holdDeeds", &[]));
            out.intents.push(ask(SCREEN, "sweepGone", &[]));
        }
        for a in r.answers().into_iter().filter(|a| a.screen == SCREEN && a.verb == "sweepGone") {
            let own = a.reply.pointer("/data/own").and_then(|v| v.as_array()).map_or(0, Vec::len);
            if own > 0 {
                out.says.push(homes_gone_line(own as u64));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::feed::Answer;
    use super::*;
    use serde_json::json;

    struct Stood;
    impl WindowRows for Stood {
        fn online(&self) -> bool {
            true
        }
        fn character_stands(&self) -> bool {
            true
        }
        fn answers(&self) -> Vec<Answer> {
            vec![Answer {
                screen: SCREEN.into(),
                verb: "sweepGone".into(),
                args: vec![],
                reply: json!({ "ok": true, "data": { "own": [{}, {}] } }),
            }]
        }
    }

    #[test]
    fn the_boot_asks_once_and_says_what_came_back() {
        let mut h = HomesBoot::default();
        let out = h.frame(&Stood);
        assert_eq!(out.intents.len(), 2);
        assert_eq!(out.says, vec![homes_gone_line(2)]);
        assert!(h.frame(&Stood).intents.is_empty(), "asked once");
        assert!(HomesBoot::default().frame(&super::super::feed::NoRows).intents.is_empty(), "offline: none");
    }
}
