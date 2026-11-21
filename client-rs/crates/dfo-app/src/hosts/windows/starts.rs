//! The world's starts' host (src/scenes/startsHost.js): which starts the page can stand (the Bay's always; a
//! province's where the land past the Bay stands its lairs, and never the open zone to a character born online), the
//! page's answer sent, and the writ's port. Where the story begins, the move into its dungeon and the quest started
//! there are the world's (the server's quest machine): asked here, never done.

use dfo_realm::starts::{start_by_key, Start, BAY_START, STARTS};
use dfo_terrain::tamriel_land::{IMPERIAL_ID, PROVINCE_OF_ID};
use dfo_ui_frame::start_choice::StartOption;

use super::{ask, WinOut};

pub const SCREEN: &str = "starts";

/// The city a commission sends its bearer to, and the region its port lies in.
pub const WRIT_PORT: (&str, &str) = ("Daggerfall", "Daggerfall");

/// `STARTS_TEXT.noSite`: a province's start that found no dungeon to stand in.
pub const NO_SITE_TEXT: &str = "No way to that province could be found. Your story begins in the Iliac Bay.";
/// `STARTS_TEXT.openZone`: the tag on the Imperial Province's start, shut to a character born online.
pub const OPEN_ZONE_TEXT: &str = "the open zone online";

pub const UNPORTED: &[(&str, &str)] = &[
    ("starts", "src/scenes/startsHost.js:begin (the start's dungeon found and the character moved: the world's)"),
    ("starts", "src/scenes/startsHost.js:writ, resumesAt, lairOpen, restored (the quest machine's rows)"),
];

/// The page's start rows, as the host stands them.
#[derive(Clone, Copy, Debug, Default)]
pub struct StartsHost {
    /// The page is online (`params.has('online')`).
    pub online: bool,
    /// The land past the Bay stands its lairs.
    pub past_bay: bool,
}

impl StartsHost {
    fn zone_shut(&self, s: &Start) -> bool {
        self.online && s.province == Some(PROVINCE_OF_ID[IMPERIAL_ID as usize])
    }

    /// `open(start)`: whether the world can stand it.
    pub fn open(&self, s: &Start) -> bool {
        s.key == BAY_START.key || (self.past_bay && s.province.is_some() && !self.zone_shut(s))
    }

    /// `why(start)`: the page's tag on a shut start, None for the page's own word.
    pub fn why(&self, s: &Start) -> Option<String> {
        self.zone_shut(s).then(|| OPEN_ZONE_TEXT.to_string())
    }

    /// The page's rows: each start, its homeland mark for `race`, and why it is shut (the page's own word when the
    /// host names none).
    pub fn options(&self, race: &str) -> Vec<StartOption> {
        STARTS
            .iter()
            .map(|s| StartOption {
                key: s.key.into(),
                homeland: s.homeland.contains(&race),
                lock_note: (!self.open(s))
                    .then(|| self.why(s).unwrap_or_else(|| dfo_ui_frame::start_choice::SHUT.to_string())),
            })
            .collect()
    }

    /// `choose(key)`: the page's answer, sent to the world; anything that names no start is none.
    pub fn choose(&self, key: &str) -> WinOut {
        let mut out = WinOut::default();
        if start_by_key(key).is_some() {
            out.intents.push(ask(SCREEN, "choose", &[key]));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bay_is_always_open_and_the_zone_shut_online() {
        let off = StartsHost { online: false, past_bay: true };
        let on = StartsHost { online: true, past_bay: true };
        let imperial = STARTS.iter().find(|s| s.province == Some("Imperial"));
        assert!(StartsHost::default().open(BAY_START));
        assert!(!StartsHost::default().open(&STARTS[1]), "no lairs past the Bay");
        if let Some(s) = imperial {
            assert!(off.open(s) && !on.open(s));
            assert_eq!(on.why(s).as_deref(), Some(OPEN_ZONE_TEXT));
        }
        assert!(on.options("Breton")[0].homeland && on.options("Breton")[0].lock_note.is_none());
        assert!(on.choose("Nowhere").intents.is_empty());
        assert_eq!(on.choose("IliacBay").intents, vec![ask(SCREEN, "choose", &["IliacBay"])]);
    }
}
