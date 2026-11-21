//! The world's starts' host (src/scenes/startsHost.js): which starts the page can stand (the Bay's always; a
//! province's where the land past the Bay stands its lairs, and never the open zone to a character born online), the
//! page's answer sent, and the writ's port. Where the story begins, the move into its dungeon and the quest started
//! there are the world's (the server's quest machine): asked here, never done.

#[cfg(test)]
use dfo_realm::starts::BAY_START;
use dfo_realm::starts::{start_by_key, Start, STARTS};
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
    (
        "starts",
        "src/scenes/startsHost.js:begin (the waits and the move itself: the world's; the outcome is dfo-rulesk's)",
    ),
];

/// A quest the machine runs, as the start rows read it.
#[derive(Clone, Debug, Default)]
pub struct QuestView {
    pub name: String,
    pub done: bool,
    /// `_opened_`'s trigger.
    pub opened: bool,
    /// `_found_`'s trigger.
    pub found: bool,
    /// `_lair_`'s site: its world pixel and map id.
    pub lair: Option<((f64, f64), u32)>,
}

/// `PROVINCE_QUESTS`: a start with a site's quest.
fn province_quest(name: &str) -> bool {
    STARTS.iter().any(|s| s.site().is_some() && s.quest.eq_ignore_ascii_case(name))
}

fn commission_in(quests: &[QuestView], lair_is: impl Fn(((f64, f64), u32)) -> bool) -> bool {
    quests.iter().any(|q| !q.done && province_quest(&q.name) && q.lair.is_some_and(&lair_is) && !q.found)
}

/// startsHost.js:writ: is (`name`, `region`) the port an opened start's commission sends its bearer to?
pub fn writ(name: &str, region: &str, quests: &[QuestView]) -> bool {
    (name, region) == WRIT_PORT
        && quests.iter().any(|q| !q.done && dfo_realm::starts::carries_writ(&q.name) && q.opened)
}

/// startsHost.js:resumesAt: a load at dungeon pixel `px` lands in a running province start's own dungeon.
pub fn resumes_at(px: (f64, f64), quests: &[QuestView]) -> bool {
    commission_in(quests, |(p, _)| p == px)
}

/// startsHost.js:lairOpen: dungeon `map_id` is a running province start's own, its commission still in it.
pub fn lair_open(map_id: u32, quests: &[QuestView]) -> bool {
    commission_in(quests, |(_, m)| m == map_id)
}

/// startsHost.js:restored: the quests to ask started for a save that holds no story (`game_start` the
/// gameStartQuests(HAND_START_QUEST) names, or questBridge.js:gameStartQuests's own where the caller hands none);
/// empty when the story has begun.
pub fn restored(story_legacy: bool, story_started: usize, quests: &[QuestView], game_start: &[&str]) -> Vec<String> {
    let begun = story_legacy
        || story_started > 0
        || quests.iter().any(|q| {
            dfo_realm::starts::is_start_quest_name(&q.name)
                || q.name.eq_ignore_ascii_case(dfo_realm::starts::MAIN_QUEST_OPENER)
        });
    if begun {
        Vec::new()
    } else if game_start.is_empty() {
        dfo_rulesp::start_quests::game_start_quests(Some(dfo_realm::starts::HAND_START_QUEST)).to_vec()
    } else {
        game_start.iter().map(|s| s.to_string()).collect()
    }
}

/// startsHost.js:begin (the outcome; the waits and the move are the world's): dfo-rulesk's.
pub fn begin(
    chosen: Option<&str>,
    param_start: Option<&str>,
    w: dfo_rulesk::starts_begin::BeginWorld,
) -> dfo_rulesk::starts_begin::Begun {
    dfo_rulesk::starts_begin::begin_outcome(dfo_rulesk::starts_begin::start_now(chosen, param_start), w)
}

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
        dfo_rulesk::starts_begin::zone_shut(s, self.online)
    }

    /// `open(start)`: whether the world can stand it (dfo-rulesk's).
    pub fn open(&self, s: &Start) -> bool {
        dfo_rulesk::starts_begin::start_open(Some(s), self.online, self.past_bay)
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
        assert!(!writ("Daggerfall", "Daggerfall", &[]));
        assert!(!lair_open(3, &[]));
        assert_eq!(restored(false, 0, &[], &["A"]), vec!["A".to_string()]);
        assert!(restored(true, 0, &[], &["A"]).is_empty());
        assert_eq!(restored(false, 0, &[], &[]), vec!["S0000977".to_string(), "_STARTHD".to_string()]);
        assert_eq!(on.choose("IliacBay").intents, vec![ask(SCREEN, "choose", &["IliacBay"])]);
    }
}
